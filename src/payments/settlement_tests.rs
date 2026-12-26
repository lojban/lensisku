//! Exercise real ledger transactions with synthetic provider data only.
#![allow(clippy::unwrap_used)]
use super::{dto::CreatePaymentRequest, paypal::PayPalOrder, service::*};
use deadpool_postgres::Pool;

async fn fixture() -> (Pool, i32, String) {
    let url = crate::test_db_guard::disposable_database_url("PAYMENTS_TEST_DATABASE_URL");
    let manager = deadpool_postgres::Manager::new(url.parse().unwrap(), tokio_postgres::NoTls);
    let pool = Pool::builder(manager).max_size(2).build().unwrap();
    let name = format!("pay_{}_{}", std::process::id(), rand::random::<u32>());
    let user: i32 = pool
        .get()
        .await
        .unwrap()
        .query_one(
            "INSERT INTO users (username,password,email,created_at,role)
         VALUES ($1,'x',$2,now(),'user') RETURNING userid",
            &[&name, &format!("{name}@example.invalid")],
        )
        .await
        .unwrap()
        .get(0);
    let order = PayPalOrder {
        id: name.clone(),
        links: vec![],
    };
    store_payment_order(
        &pool,
        user,
        &order,
        &CreatePaymentRequest {
            amount_cents: 199,
            currency: "USD".into(),
        },
    )
    .await
    .unwrap();
    (pool, user, name)
}

#[tokio::test]
#[ignore = "requires PAYMENTS_TEST_DATABASE_URL (disposable DB with the lensisku schema)"]
async fn simultaneous_confirmations_credit_one_payment_once() {
    let (pool, user, id) = fixture().await;
    assert_eq!(paypal_payment_owner(&pool, &id).await.unwrap(), Some(user));
    let uid = user.to_string();
    let ids = [id];
    let (first, second) = tokio::join!(
        settle_paypal_capture(&pool, &ids, Some(&uid), "1.99", "USD"),
        settle_paypal_capture(&pool, &ids, None, "1.99", "USD")
    );
    assert!(matches!(
        (first.unwrap(), second.unwrap()),
        (PaymentCredit::Credited, PaymentCredit::AlreadySettled)
            | (PaymentCredit::AlreadySettled, PaymentCredit::Credited)
    ));
    assert_eq!(get_balance(&pool, user).await.unwrap().balance_cents, 199);
    let entries: i64 = pool
        .get()
        .await
        .unwrap()
        .query_one(
            "SELECT count(*) FROM balance_transactions WHERE user_id=$1",
            &[&user],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(entries, 1);
}

#[tokio::test]
#[ignore = "requires PAYMENTS_TEST_DATABASE_URL (disposable DB with the lensisku schema)"]
async fn settlement_requires_matching_order_owner_amount_and_currency() {
    let (pool, user, id) = fixture().await;
    let uid = user.to_string();
    for (order, owner, value, currency) in [
        ("other", uid.as_str(), "1.99", "USD"),
        (&id, "0", "1.99", "USD"),
        (&id, &uid, "2.99", "USD"),
        (&id, &uid, "1.99", "EUR"),
    ] {
        let ids = [order.to_string()];
        assert!(matches!(
            settle_paypal_capture(&pool, &ids, Some(owner), value, currency)
                .await
                .unwrap(),
            PaymentCredit::NotFound
        ));
        assert_eq!(
            fail_paypal_capture(&pool, &ids, Some(owner), value, currency)
                .await
                .unwrap(),
            0
        );
    }
    assert_eq!(get_balance(&pool, user).await.unwrap().balance_cents, 0);
    let ids = [id];
    assert_eq!(
        fail_paypal_capture(&pool, &ids, Some(&uid), "1.99", "USD")
            .await
            .unwrap(),
        1
    );
    assert!(matches!(
        settle_paypal_capture(&pool, &ids, Some(&uid), "1.99", "USD")
            .await
            .unwrap(),
        PaymentCredit::NotFound
    ));
    assert_eq!(get_balance(&pool, user).await.unwrap().balance_cents, 0);
}

//! Grading must finish with a single connection, including when a write fails.
#![allow(clippy::unwrap_used)]

use super::{dto, service};
use deadpool_postgres::Pool;
use tokio::time::{timeout, Duration};

const DEADLINE: Duration = Duration::from_secs(3);

async fn fixture(direction: &str) -> (Pool, i32, i32) {
    let url = crate::test_db_guard::disposable_database_url("FLASHCARDS_TEST_DATABASE_URL");
    let manager = deadpool_postgres::Manager::new(url.parse().unwrap(), tokio_postgres::NoTls);
    let pool = Pool::builder(manager).max_size(1).build().unwrap();
    let c = pool.get().await.unwrap();
    let name = format!("rp_{}_{}", std::process::id(), rand::random::<u32>());
    let user: i32 = c
        .query_one(
            "INSERT INTO users (username,password,email,created_at,role)
         VALUES ($1,'x',$2,now(),'user') RETURNING userid",
            &[&name, &format!("{name}@example.invalid")],
        )
        .await
        .unwrap()
        .get(0);
    let collection: i32 = c
        .query_one(
            "INSERT INTO collections (user_id,name,is_public) VALUES ($1,'fixture',false)
         RETURNING collection_id",
            &[&user],
        )
        .await
        .unwrap()
        .get(0);
    let item: i32 = c.query_one(
        "INSERT INTO collection_items (collection_id,free_content_front,free_content_back,position)
         VALUES ($1,'coi','hi',0) RETURNING item_id", &[&collection]).await.unwrap().get(0);
    let card: i32 = c.query_one(
        "INSERT INTO flashcards (collection_id,item_id,position,direction,use_canonical_comparison)
         VALUES ($1,$2,0,$3::text::flashcard_direction,false) RETURNING id",
        &[&collection,&item,&direction]).await.unwrap().get(0);
    c.execute(
        "INSERT INTO user_flashcard_progress (user_id,flashcard_id,card_side,status,next_review_at)
               VALUES ($1,$2,'direct','new',now()) ON CONFLICT DO NOTHING",
        &[&user, &card],
    )
    .await
    .unwrap();
    if direction == "quiz_direct" {
        c.execute(
            "INSERT INTO flashcard_quiz_options (flashcard_id,correct_answer_text)
             VALUES ($1,'hi')",
            &[&card],
        )
        .await
        .unwrap();
    }
    (pool, user, card)
}

async fn saved(pool: &Pool, user: i32, card: i32) -> (i32, i64, i64) {
    let row = pool.get().await.unwrap().query_one(
        "SELECT review_count::int,
         (SELECT count(*) FROM public.flashcard_review_history WHERE user_id=$1 AND flashcard_id=$2),
         (SELECT count(*) FROM user_quiz_answer_history WHERE user_id=$1 AND flashcard_id=$2)
         FROM user_flashcard_progress WHERE user_id=$1 AND flashcard_id=$2 AND card_side='direct'",
        &[&user,&card]).await.unwrap();
    (row.get(0), row.get(1), row.get(2))
}

#[tokio::test]
#[ignore = "requires FLASHCARDS_TEST_DATABASE_URL (disposable DB with the lensisku schema)"]
async fn direct_answer_commits_with_one_connection() {
    let (pool, user, flashcard_id) = fixture("direct").await;
    let req = dto::DirectAnswerRequest {
        flashcard_id,
        card_side: "direct".into(),
        answer: "hi".into(),
        hint_used: false,
        presented_type: None,
    };
    assert!(
        timeout(DEADLINE, service::check_answer(&pool, user, &req))
            .await
            .unwrap()
            .unwrap()
            .correct
    );
    assert_eq!(saved(&pool, user, flashcard_id).await, (1, 1, 0));
}

#[tokio::test]
#[ignore = "requires FLASHCARDS_TEST_DATABASE_URL (disposable DB with the lensisku schema)"]
async fn fillin_and_wordbank_save_only_on_commit() {
    for direction in ["fillin", "wordbank"] {
        let (pool, user, flashcard_id) = fixture(direction).await;
        let mut req = dto::FillInAnswerRequest {
            flashcard_id,
            card_side: "direct".into(),
            answer: "hi".into(),
            hint_used: false,
            presented_type: None,
            rating: None,
            answer_tokens: (direction == "wordbank").then(|| vec!["hi".into()]),
        };
        let preview = service::review_flashcard_serverside(&pool, user, &req)
            .await
            .unwrap();
        assert_eq!(preview.answer_correct, Some(true));
        assert_eq!(saved(&pool, user, flashcard_id).await, (0, 0, 0));
        req.rating = Some(3);
        timeout(
            DEADLINE,
            service::review_flashcard_serverside(&pool, user, &req),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(saved(&pool, user, flashcard_id).await, (1, 1, 0));
    }
}

fn quiz(flashcard_id: i32, rating: Option<u32>) -> dto::SubmitQuizAnswerDto {
    dto::SubmitQuizAnswerDto {
        flashcard_id,
        card_side: "direct".into(),
        selected_answer_text: "hi".into(),
        presented_options: vec!["hi".into(), "bye".into()],
        rating,
        hint_used: false,
        presented_type: None,
    }
}

#[tokio::test]
#[ignore = "requires FLASHCARDS_TEST_DATABASE_URL (disposable DB with the lensisku schema)"]
async fn quiz_saves_both_histories_only_on_commit() {
    let (pool, user, card) = fixture("quiz_direct").await;
    assert!(
        service::submit_quiz_answer(&pool, user, quiz(card, None))
            .await
            .unwrap()
            .correct
    );
    assert_eq!(saved(&pool, user, card).await, (0, 0, 0));
    let mut wrong = quiz(card, Some(4));
    wrong.selected_answer_text = "bye".into();
    assert!(
        !timeout(DEADLINE, service::submit_quiz_answer(&pool, user, wrong))
            .await
            .unwrap()
            .unwrap()
            .correct
    );
    assert_eq!(saved(&pool, user, card).await, (1, 1, 1));
    let rating: i32 = pool
        .get()
        .await
        .unwrap()
        .query_one(
            "SELECT rating::int FROM flashcard_review_history WHERE user_id=$1 AND flashcard_id=$2",
            &[&user, &card],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(rating, 1);
}

#[tokio::test]
#[ignore = "requires FLASHCARDS_TEST_DATABASE_URL (disposable DB with the lensisku schema)"]
async fn failed_review_rolls_back_quiz_history() {
    let (pool, user, card) = fixture("quiz_direct").await;
    // Reject history writes only in this test's session.
    pool.get().await.unwrap().batch_execute("CREATE TEMP TABLE flashcard_review_history
         (LIKE public.flashcard_review_history INCLUDING ALL, CONSTRAINT reject_review CHECK(false))").await.unwrap();
    let result = timeout(
        DEADLINE,
        service::submit_quiz_answer(&pool, user, quiz(card, Some(3))),
    )
    .await
    .unwrap();
    let constraint = match &result {
        Err(super::FlashcardError::Source(error)) => error
            .downcast_ref::<tokio_postgres::Error>()
            .and_then(tokio_postgres::Error::as_db_error)
            .and_then(|db| db.constraint()),
        _ => None,
    };
    assert_eq!(constraint, Some("reject_review"));
    assert_eq!(saved(&pool, user, card).await, (0, 0, 0));
}

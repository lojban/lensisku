use super::dto::{WaveThreadSummary, WavesThreadsQuery};
use super::service::select_threads;
use crate::error::AppResult;
use std::collections::HashSet;

#[tokio::test]
#[ignore = "requires a disposable PostgreSQL listing test database"]
async fn discussion_thread_pages() -> AppResult<()> {
    let url = crate::test_db_guard::disposable_database_url("LENSISKU_FEED_TEST_DATABASE_URL");
    let (mut connection, driver) = tokio_postgres::connect(&url, tokio_postgres::NoTls).await?;
    tokio::spawn(async move {
        let _ = driver.await;
    });
    let client = connection.transaction().await?;
    client
        .batch_execute(include_str!("../../tests/fixtures/discussion_threads.sql"))
        .await?;
    client
        .batch_execute(include_str!(
            "../../migrations/V185__comment_visibility_policy.sql"
        ))
        .await?;
    client
        .batch_execute(include_str!("../../migrations/V210__activity_browse.sql"))
        .await?;
    for (viewer, expected) in [(None, 1), (Some(7), 1), (Some(42), 2)] {
        let hits = crate::comments::service::search_comment_hits(&client, &[1, 2], viewer).await?;
        assert_eq!(hits.len(), expected);
        let public = hits.iter().find(|c| c.comment_id == 1).unwrap();
        assert_eq!(public.total_reactions, 8);
        assert_eq!(public.is_bookmarked, Some(viewer == Some(42)));
        assert_eq!(public.reactions[0].reacted, viewer == Some(42));
    }
    let query = |source: &str, page, sort: &str, order: &str| WavesThreadsQuery {
        source: Some(source.into()),
        page: Some(page),
        per_page: Some(20),
        sort_by: Some(sort.into()),
        sort_order: Some(order.into()),
    };
    let first = select_threads(&client, query("mail", 1, "time", "desc")).await?;
    assert_eq!(first.total, 125);
    assert_eq!(first.items.len(), 20);
    assert!(
        matches!(&first.items[0], WaveThreadSummary::Mail{cleaned_subject, message_count:2, content_preview:Some(text),..} if cleaned_subject=="topic 1" && text=="latest")
    );
    let deep = select_threads(&client, query("mail", 7, "time", "desc")).await?;
    assert_eq!(deep.items.len(), 5);
    for (source, count) in [
        ("comments", 123),
        ("jbotcan", 1),
        ("freeforums", 1),
        ("wiki", 2),
    ] {
        let result = select_threads(&client, query(source, 1, "time", "desc")).await?;
        assert_eq!(result.total, count);
    }
    for sort in ["time", "replies", "reactions"] {
        for direction in ["asc", "desc"] {
            let mut ids = HashSet::new();
            for page in 1..=14 {
                let result = select_threads(&client, query("all", page, sort, direction)).await?;
                assert_eq!(result.total, 252);
                assert_eq!(
                    result.items.len(),
                    match page {
                        13 => 12,
                        14 => 0,
                        _ => 20,
                    }
                );
                if page == 1 && sort == "reactions" && direction == "desc" {
                    assert!(
                        matches!(&result.items[0],WaveThreadSummary::Comment{thread_id:1,last_comment_reactions:8,import_source:Some(source),simple_content:Some(text),..} if source=="jbotcan" && text=="test reply")
                    );
                }
                for item in result.items {
                    let key = match item {
                        WaveThreadSummary::Comment { thread_id, .. } => {
                            assert_ne!(thread_id, 2);
                            format!("comment {thread_id}")
                        }
                        WaveThreadSummary::Mail {
                            cleaned_subject, ..
                        } => cleaned_subject,
                        WaveThreadSummary::Wiki { summary, .. } => summary.article_url,
                    };
                    assert!(ids.insert(key));
                }
            }
            assert_eq!(ids.len(), 252);
        }
    }
    let beyond = select_threads(&client, query("all", i64::MAX, "time", "desc")).await?;
    assert_eq!(beyond.total, 252);
    assert!(beyond.items.is_empty());
    client.rollback().await?;
    Ok(())
}

#[actix_web::test]
async fn missing_or_blank_search_is_rejected_before_retrieval() {
    use actix_web::{http::StatusCode, test, web, App};
    let manager =
        deadpool_postgres::Manager::new(tokio_postgres::Config::new(), tokio_postgres::NoTls);
    let pool = deadpool_postgres::Pool::builder(manager).build().unwrap();
    pool.close();
    // Constructing the client performs no I/O. Invalid input must never reach Redis.
    let cache = crate::middleware::cache::RedisCache::new(
        "redis://127.0.0.1:0",
        std::time::Duration::from_secs(30),
    )
    .unwrap();
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(cache))
            .configure(super::configure),
    )
    .await;
    for uri in [
        "/waves/search",
        "/waves/search?search=",
        "/waves/search?search=%20%09&collection_id=1",
    ] {
        let response =
            test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}

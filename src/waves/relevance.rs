//! Hybrid ranking across every public discussion source, with document-level RRF.
use crate::error::AppError;
use crate::middleware::cache::{search_key, RedisCache};
use deadpool_postgres::Pool;
use pgvector::Vector;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::dto::{
    SearchCategory, WaveRelevance, WaveSearchHit, WavesSearchQuery, WavesSearchResponse,
};
use crate::comments::service::search_comment_hits;
use crate::utils::embeddings::{embeddings_disabled, get_embedding};

type SearchError = AppError;

#[derive(Deserialize)]
struct RankedHit {
    match_count: i64,
    kind: String,
    source_id: i32,
    source: String,
    title: String,
    edited_at: Option<chrono::DateTime<chrono::Utc>>,
    score: f64,
    lexical_match: bool,
    semantic_match: bool,
    excerpt: String,
}

fn order_clause(sort_by: &str, asc: bool) -> String {
    let direction = if asc { "ASC" } else { "DESC" };
    match sort_by {
        "title" => format!("lower(title) {direction}, document_id ASC"),
        "time" => format!("edited_at {direction} NULLS LAST, score DESC, document_id ASC"),
        "reactions" => format!("reactions {direction}, score DESC, document_id ASC"),
        "replies" => format!("replies {direction}, score DESC, document_id ASC"),
        _ => format!("match_priority {direction}, score {direction}, document_id ASC"),
    }
}

/// The dictionary stats request has no hits. Never cache discussion bodies,
/// mail, reactions or other viewer-specific rows with these counts.
#[derive(Serialize, Deserialize)]
struct CachedCounts {
    source_counts: std::collections::BTreeMap<String, i64>,
    best_source: Option<String>,
}

fn counts_key(query: &WavesSearchQuery, viewer: Option<i32>, semantic: bool) -> Option<String> {
    if !matches!(query.category, Some(SearchCategory::Dictionary)) {
        return None;
    }
    search_key(
        "recent_changes:wave_counts",
        (
            "discussion-threads-v1",
            viewer,
            query.search.trim(),
            semantic,
            query.source.as_deref().unwrap_or("all"),
            query.collection_id,
            query.threads.unwrap_or(false),
            query.from,
            query.before,
        ),
    )
}

pub(super) async fn search(
    pool: &Pool,
    redis: &RedisCache,
    query: &WavesSearchQuery,
    current_user_id: Option<i32>,
) -> Result<WavesSearchResponse, SearchError> {
    let semantic = query.semantic != Some(false) && !embeddings_disabled();
    let key = counts_key(query, current_user_id, semantic);
    if let Some(cached) = redis.search_get::<CachedCounts>(key.as_deref()).await {
        let (page, per_page, _) =
            crate::pagination::page_window(query.page, query.per_page, 20, 100);
        return Ok(WavesSearchResponse {
            source_counts: Some(cached.source_counts),
            best_source: cached.best_source,
            items: Vec::new(),
            total: 0,
            page,
            per_page,
        });
    }
    let embedding = if !semantic {
        None
    } else {
        match get_embedding(query.search.trim()).await {
            Ok(vector) => Some(Vector::from(vector)),
            Err(e) => {
                log::warn!("Discussion query embedding unavailable; using lexical search: {e}");
                None
            }
        }
    };
    let complete = !semantic || embedding.is_some();
    let result = search_with_embedding(pool, query, current_user_id, embedding).await?;
    if let (true, Some(key), Some(counts)) = (complete, key.as_deref(), &result.source_counts) {
        let cached = CachedCounts {
            source_counts: counts.clone(),
            best_source: result.best_source.clone(),
        };
        redis
            .search_put(Some(key), &cached, Some(std::time::Duration::from_secs(30)))
            .await;
    }
    Ok(result)
}

async fn search_with_embedding(
    pool: &Pool,
    query: &WavesSearchQuery,
    current_user_id: Option<i32>,
    embedding: Option<Vector>,
) -> Result<WavesSearchResponse, SearchError> {
    let term = query.search.trim();
    let source = query.source.as_deref().unwrap_or("all");
    let category = query.category.map(|value| match value {
        SearchCategory::Dictionary => "dictionary",
        SearchCategory::Discussions => "discussions",
        SearchCategory::Wiki => "wiki",
        SearchCategory::Mail => "mail",
    });
    let threads = category.is_some() && query.threads.unwrap_or(false);
    let (page, per_page, offset) =
        crate::pagination::page_window(query.page, query.per_page, 20, 100);
    let minimum_similarity = std::env::var("WAVE_SEARCH_MIN_SIMILARITY")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite() && (0.0..=1.0).contains(v))
        .unwrap_or(0.4);
    let order = order_clause(
        query.sort_by.as_deref().unwrap_or("relevance"),
        query.sort_order.as_deref() == Some("asc"),
    );
    let sql = include_str!("relevance.sql")
        .replace("/*CANONICAL*/", include_str!("canonical.sql"))
        .replace("/*ORDER*/", &order);
    let mut client = pool.get().await?;
    let tx = client.transaction().await?;
    // pgvector iterative scans refill filtered ANN lists instead of starving small sources.
    tx.batch_execute(
        "SET LOCAL hnsw.iterative_scan = 'strict_order'; SET LOCAL hnsw.ef_search = 200",
    )
    .await?;
    let row = tx
        .query_one(
            &sql,
            &[
                &term,
                &source,
                &query.collection_id,
                &embedding,
                &minimum_similarity,
                &per_page,
                &offset,
                &current_user_id,
                &category,
                &threads,
                &query.from,
                &query.before,
            ],
        )
        .await?;
    let total: i64 = row.try_get("total")?;
    let counts: Option<tokio_postgres::types::Json<_>> = row.try_get("source_counts")?;
    let best_source = row.try_get("best_source")?;
    let hits: Vec<RankedHit> = serde_json::from_value(row.try_get("hits")?)?;

    let comment_ids: Vec<i32> = hits
        .iter()
        .filter(|h| h.kind == "comment")
        .map(|h| h.source_id)
        .collect();
    let mut comments: HashMap<_, _> = if comment_ids.is_empty() {
        HashMap::new()
    } else {
        search_comment_hits(&tx, &comment_ids, current_user_id)
            .await?
            .into_iter()
            .map(|c| (c.comment_id, c))
            .collect()
    };
    let mail_ids: Vec<i32> = hits
        .iter()
        .filter(|h| h.kind == "mail")
        .map(|h| h.source_id)
        .collect();
    let mut messages: HashMap<i32, crate::mailarchive::Message> = if mail_ids.is_empty() {
        HashMap::new()
    } else {
        tx.query("SELECT m.*, (SELECT count(*) FROM message_spam_votes s WHERE s.message_id = m.id) AS spam_vote_count
                      FROM messages m WHERE m.id = ANY($1)", &[&mail_ids]).await?
            .into_iter().map(|row| { let message = crate::mailarchive::Message::from(row); (message.id, message) }).collect()
    };
    let wiki_ids: Vec<i32> = hits
        .iter()
        .filter(|h| h.kind == "wiki")
        .map(|h| h.source_id)
        .collect();
    let mut wiki_previews: HashMap<i32, (i32, String)> = if wiki_ids.is_empty() {
        HashMap::new()
    } else {
        tx.query(
            "SELECT page_id, namespace, markdown FROM wiki_articles WHERE page_id = ANY($1)",
            &[&wiki_ids],
        )
        .await?
        .iter()
        .map(|r| {
            let markdown: String = r.get("markdown");
            (
                r.get("page_id"),
                (
                    r.get("namespace"),
                    crate::wiki::markdown::rewrite_wiki_links_for_lensisku(&markdown),
                ),
            )
        })
        .collect()
    };
    let native_wiki_ids: Vec<i32> = hits
        .iter()
        .filter(|h| h.kind == "native_wiki")
        .map(|h| h.source_id)
        .collect();
    let mut native_wiki_previews: HashMap<i32, String> = if native_wiki_ids.is_empty() {
        HashMap::new()
    } else {
        tx.query(
            "SELECT definitionid, definition FROM definitions WHERE definitionid = ANY($1)",
            &[&native_wiki_ids],
        )
        .await?
        .iter()
        .map(|r| (r.get("definitionid"), r.get("definition")))
        .collect()
    };
    tx.commit().await?;
    drop(client);
    let mut items = Vec::with_capacity(hits.len());
    for hit in hits {
        let relevance = Some(WaveRelevance {
            match_count: hit.match_count,
            score: hit.score,
            lexical_match: hit.lexical_match,
            semantic_match: hit.semantic_match,
            excerpt: hit.excerpt.clone(),
        });
        match hit.kind.as_str() {
            "comment" => {
                if let Some(comment) = comments.remove(&hit.source_id) {
                    items.push(WaveSearchHit::Comment {
                        comment,
                        import_source: if hit.source == "comments" {
                            None
                        } else {
                            Some(hit.source)
                        },
                        relevance,
                    });
                }
            }
            "mail" => {
                if let Some(message) = messages.remove(&hit.source_id) {
                    items.push(WaveSearchHit::Mail { message, relevance });
                }
            }
            "wiki" | "native_wiki" => {
                // Ranking excerpts can be plain text; previews need the page Markdown.
                let (namespace, markdown) = if hit.kind == "wiki" {
                    wiki_previews.remove(&hit.source_id).unwrap_or_default()
                } else {
                    (
                        0,
                        native_wiki_previews
                            .remove(&hit.source_id)
                            .unwrap_or_default(),
                    )
                };
                items.push(WaveSearchHit::Wiki {
                    article: crate::wiki::dto::WikiSearchHit {
                        page_id: hit.source_id,
                        namespace,
                        article_url: format!("/wiki/{}", urlencoding::encode(&hit.title)),
                        title: hit.title,
                        last_edited: hit.edited_at,
                        content_preview: crate::wiki::service::truncate_preview(&markdown),
                    },
                    relevance,
                });
            }
            _ => {}
        }
    }
    Ok(WavesSearchResponse {
        source_counts: counts.map(|value| value.0),
        best_source,
        items,
        total,
        page,
        per_page,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL with pgvector"]
    async fn category_counts_follow_visible_ranked_results() -> Result<(), SearchError> {
        let url = crate::test_db_guard::disposable_database_url("LENSISKU_FEED_TEST_DATABASE_URL");
        let (mut client, driver) = tokio_postgres::connect(&url, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            let _ = driver.await;
        });
        let tx = client.transaction().await?;
        tx.batch_execute(include_str!("../../tests/fixtures/search_categories.sql"))
            .await?;
        let sql = include_str!("relevance.sql")
            .replace("/*CANONICAL*/", include_str!("canonical.sql"))
            .replace("/*ORDER*/", &order_clause("relevance", false));
        for (category, grouped, semantic, expected) in [
            ("dictionary", false, false, 0_i64),
            ("discussions", false, false, 6),
            ("discussions", true, false, 4),
            ("mail", false, false, 4),
            ("mail", true, false, 3),
            ("wiki", false, true, 2),
        ] {
            let embedding = semantic.then(|| Vector::from(vec![1., 0., 0.]));
            let row = tx
                .query_one(
                    &sql,
                    &[
                        &"blanu",
                        &"all",
                        &None::<i32>,
                        &embedding,
                        &0.4_f64,
                        &1_i64,
                        &0_i64,
                        &None::<i32>,
                        &category,
                        &grouped,
                        &None::<chrono::DateTime<chrono::Utc>>,
                        &None::<chrono::DateTime<chrono::Utc>>,
                    ],
                )
                .await?;
            let counts: serde_json::Value = row.try_get("source_counts")?;
            let hits: Vec<RankedHit> = serde_json::from_value(row.try_get("hits")?)?;
            assert_eq!(hits.len(), usize::from(expected > 0));
            if category == "discussions" {
                assert_eq!(hits[0].kind, "comment");
                assert_eq!(hits[0].match_count, if grouped { 2 } else { 1 });
            }
            assert_eq!(counts["discussions"], if grouped { 4 } else { 6 });
            assert_eq!(counts["mail"], if grouped { 3 } else { 4 });
            assert_eq!(counts["wiki"], if semantic { 2 } else { 1 });
            assert_eq!(row.try_get::<_, i64>("total")?, expected);
            assert_eq!(row.try_get::<_, String>("best_source")?, "wiki");
        }
        tx.rollback().await?;
        Ok(())
    }
}

#[cfg(test)]
mod count_cache_tests {
    use super::*;
    use crate::test_db_guard::{disposable_database_url, disposable_redis_url};

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL with pgvector and Redis"]
    async fn repeated_counts_reuse_ranking_only_for_the_same_viewer(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let config = disposable_database_url("LENSISKU_FEED_TEST_DATABASE_URL").parse()?;
        let pool = Pool::builder(deadpool_postgres::Manager::new(
            config,
            tokio_postgres::NoTls,
        ))
        .max_size(1)
        .build()?;
        let redis = RedisCache::new(
            &disposable_redis_url("SECURITY_TEST_REDIS_URL"),
            std::time::Duration::from_secs(60),
        )?;
        let schema = format!("counts_{}", uuid::Uuid::new_v4().simple());
        let fixture = include_str!("../../tests/fixtures/search_categories.sql")
            .replace("category_test", &schema)
            .replace("SET LOCAL search_path", "SET search_path");
        pool.get().await?.batch_execute(&fixture).await?;
        let mut query: WavesSearchQuery = serde_json::from_value(serde_json::json!({
            "search":"blanu", "category":"dictionary","semantic":false
        }))?;
        let viewer = Some(std::process::id() as i32);
        let key = counts_key(&query, viewer, false);
        assert!(key.is_some());
        assert_ne!(key, counts_key(&query, viewer, true));
        assert_ne!(key, counts_key(&query, None, false));
        query.threads = Some(true);
        assert_ne!(key, counts_key(&query, viewer, false));
        query.threads = Some(false);
        let first = search(&pool, &redis, &query, viewer).await?;
        let counts = first.source_counts.ok_or("missing counts")?;
        assert_eq!(counts.get("mail"), Some(&4));
        pool.get()
            .await?
            .batch_execute("DELETE FROM wave_search_documents WHERE kind='mail'")
            .await?;
        query.page = Some(2);
        let hit = search(&pool, &redis, &query, viewer).await?;
        assert_eq!(hit.page, 2);
        assert_eq!(hit.source_counts, Some(counts));
        assert!(hit.items.is_empty());
        let other = search(&pool, &redis, &query, Some(-1)).await?;
        assert!(!other
            .source_counts
            .ok_or("missing counts")?
            .contains_key("mail"));
        query.category = Some(SearchCategory::Mail);
        assert!(counts_key(&query, viewer, false).is_none());
        pool.get()
            .await?
            .batch_execute(&format!("DROP SCHEMA {schema} CASCADE"))
            .await?;
        Ok(())
    }
}

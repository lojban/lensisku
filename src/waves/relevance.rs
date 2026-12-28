//! Hybrid ranking across every public discussion source, with document-level RRF.
use crate::error::AppError;
use deadpool_postgres::Pool;
use pgvector::Vector;
use serde::Deserialize;
use std::collections::HashMap;

use super::dto::{
    SearchCategory, WaveRelevance, WaveSearchHit, WavesSearchQuery, WavesSearchResponse,
};
use crate::comments::service::search_comment_hits;
use crate::utils::embeddings::{embeddings_disabled, get_embedding};

type SearchError = AppError;

#[derive(Deserialize)]
struct RankedHit {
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

pub(super) async fn search(
    pool: &Pool,
    query: &WavesSearchQuery,
    current_user_id: Option<i32>,
) -> Result<WavesSearchResponse, SearchError> {
    let embedding = if query.semantic == Some(false) || embeddings_disabled() {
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
    search_with_embedding(pool, query, current_user_id, embedding).await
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
    let hits: Vec<RankedHit> = serde_json::from_value(row.get("hits"))?;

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
            ("discussions", false, false, 1),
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
            assert_eq!(counts["discussions"], 1);
            assert_eq!(counts["mail"], if grouped { 3 } else { 4 });
            assert_eq!(counts["wiki"], if semantic { 2 } else { 1 });
            assert_eq!(row.try_get::<_, i64>("total")?, expected);
            assert_eq!(row.try_get::<_, String>("best_source")?, "wiki");
        }
        tx.rollback().await?;
        Ok(())
    }
}

use super::dto::{WaveThreadSummary, WavesThreadsQuery, WavesThreadsResponse};
use crate::comments::models::CommentContent;
use crate::error::{AppError, AppResult};
use crate::wiki::{
    dto::WikiThreadSummary, markdown::rewrite_wiki_links_for_lensisku, service::truncate_preview,
};
use deadpool_postgres::Pool;
use tokio_postgres::Row;

pub async fn list_wave_threads(
    pool: &Pool,
    query: WavesThreadsQuery,
) -> AppResult<WavesThreadsResponse> {
    let client = pool.get().await?;
    select_threads(&**client, query).await
}

pub(super) async fn select_threads(
    client: &impl tokio_postgres::GenericClient,
    query: WavesThreadsQuery,
) -> AppResult<WavesThreadsResponse> {
    let (page, per_page, offset) = crate::pagination::page_window(
        query.page,
        query.per_page,
        20,
        crate::pagination::MAX_PER_PAGE,
    );
    let source = query.source.as_deref().unwrap_or("all");
    let sort = query.sort_by.as_deref().unwrap_or("time");
    let direction = if query
        .sort_order
        .as_deref()
        .is_some_and(|s| s.eq_ignore_ascii_case("asc"))
    {
        "ASC"
    } else {
        "DESC"
    };
    let order =
        format!("p.metric {direction}, p.activity {direction} NULLS LAST, p.kind, p.id, p.subject");
    let sql = include_str!("threads.sql")
        .replace("/*CANONICAL*/", include_str!("canonical.sql"))
        .replace("/*ORDER*/", &order);
    let rows = client
        .query(&sql, &[&source, &sort, &per_page, &offset])
        .await?;
    let mut total = 0;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        total = row.try_get("total")?;
        if let Some(kind) = row.try_get::<_, Option<&str>>("kind")? {
            items.push(summary(&row, kind)?);
        }
    }
    Ok(WavesThreadsResponse {
        items,
        total,
        page,
        per_page,
    })
}

fn summary(row: &Row, kind: &str) -> AppResult<WaveThreadSummary> {
    let activity: Option<chrono::DateTime<chrono::Utc>> = row.try_get("activity")?;
    let last_activity_time = activity.map(|dt| dt.timestamp()).unwrap_or_default();
    let last_comment_reactions = row.try_get("reactions")?;
    Ok(match kind {
        "comment" => {
            let content = row
                .try_get::<_, Option<serde_json::Value>>("last_comment_content")?
                .and_then(|value| serde_json::from_value::<Vec<CommentContent>>(value).ok())
                .unwrap_or_default();
            WaveThreadSummary::Comment {
                thread_id: row.try_get("id")?,
                comment_id: row.try_get("last_comment_id")?,
                import_source: row.try_get("import_source")?,
                first_comment_subject: row.try_get("first_comment_subject")?,
                first_comment_content: row.try_get("first_comment_content")?,
                username: row.try_get("username")?,
                last_comment_username: row.try_get("last_username")?,
                last_activity_time: row.try_get("last_comment_time")?,
                total_replies: row.try_get("replies")?,
                simple_content: (!content.is_empty()).then(|| {
                    content
                        .iter()
                        .filter(|part| part.r#type == "text")
                        .map(|part| part.data.as_str())
                        .collect()
                }),
                valsi_id: row.try_get("valsiid")?,
                definition_id: row.try_get("definitionid")?,
                valsi_word: row.try_get("word")?,
                definition: row.try_get("definition")?,
                last_comment_reactions,
                last_comment_parent_id: row.try_get("parentid")?,
                comment_num: row.try_get("commentnum")?,
            }
        }
        "mail" => WaveThreadSummary::Mail {
            cleaned_subject: row.try_get("subject")?,
            subject: row.try_get("mail_subject")?,
            from_address: row.try_get("from_address")?,
            last_activity_time,
            message_count: row.try_get("replies")?,
            content_preview: row.try_get("preview")?,
            last_comment_reactions,
        },
        "wiki" | "native_wiki" => {
            let title: String = row.try_get("title")?;
            let preview = if kind == "wiki" {
                rewrite_wiki_links_for_lensisku(row.try_get("markdown")?)
            } else {
                row.try_get("native_text")?
            };
            WaveThreadSummary::Wiki {
                summary: WikiThreadSummary {
                    page_id: row.try_get("id")?,
                    namespace: row
                        .try_get::<_, Option<i32>>("namespace")?
                        .unwrap_or_default(),
                    article_url: format!("/wiki/{}", urlencoding::encode(&title)),
                    title,
                    last_edited: activity,
                    content_preview: truncate_preview(&preview),
                },
                last_activity_time,
                last_comment_reactions,
            }
        }
        _ => return Err(AppError::Internal("unexpected thread kind".into())),
    })
}

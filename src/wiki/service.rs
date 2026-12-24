//! Read paths over `wiki_articles`. Used by `/waves/search`, `/waves/threads`,
//! and `GET /wiki/{title}`.
use crate::error::AppError;

use deadpool_postgres::Pool;

use super::dto::WikiArticleDetail;
use super::markdown::rewrite_wiki_links_for_lensisku;

const PREVIEW_LEN: usize = 400;

pub(crate) fn truncate_preview(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.chars().count() <= PREVIEW_LEN {
        return Some(trimmed.to_string());
    }
    let mut out = String::new();
    for (i, c) in trimmed.chars().enumerate() {
        if i >= PREVIEW_LEN {
            break;
        }
        out.push(c);
    }
    out.push('…');
    Some(out)
}

/// Fetch a single article by `title` (URL-decoded) for the detail page.
pub async fn get_article_by_title(
    pool: &Pool,
    title: &str,
) -> Result<Option<WikiArticleDetail>, AppError> {
    let client = pool.get().await.map_err(box_err)?;
    let normalized = title.replace('_', " ");
    let row = client
        .query_opt(
            "SELECT w.page_id, w.namespace, w.title, w.markdown, w.last_edited, w.is_redirect,
                    d.definitionid AS definition_id, d.valsiid, u.username AS editor_username,
                    (SELECT COUNT(c.commentid) FROM threads t
                     JOIN comments c ON c.threadid = t.threadid
                     WHERE t.valsiid = d.valsiid AND t.definitionid = d.definitionid) AS comment_count
             FROM wiki_articles w
             LEFT JOIN definitions d
               ON d.metadata->>'mw_page_id' = w.page_id::text
             LEFT JOIN valsi v ON v.valsiid = d.valsiid AND v.typeid = 16
             LEFT JOIN definition_versions dv ON dv.mw_revid = w.revision_id
             LEFT JOIN users u ON u.userid = dv.user_id
             WHERE w.title = $1 OR w.title = $2
             ORDER BY (CASE WHEN w.title = $1 THEN 0 ELSE 1 END)
             LIMIT 1",
            &[&title, &normalized],
        )
        .await
        .map_err(box_err)?;
    Ok(row.map(|r| {
        let title: String = r.get("title");
        let target = title.replace(' ', "_");
        let source_url = format!(
            "https://mw.lojban.org/papri/{}",
            urlencoding::encode(&target)
        );
        let markdown: String = r.get("markdown");
        let editor: Option<String> = r.try_get("editor_username").ok().flatten();
        let editor = editor.filter(|n| n != "officialdata");
        let author_url = editor
            .as_deref()
            .and_then(crate::wiki::author_url_for_username);
        WikiArticleDetail {
            page_id: r.get("page_id"),
            namespace: r.get("namespace"),
            title,
            markdown: rewrite_wiki_links_for_lensisku(&markdown),
            last_edited: r.try_get("last_edited").ok().flatten(),
            is_redirect: r.try_get("is_redirect").unwrap_or(false),
            source_url,
            username: editor,
            author_url,
            comment_count: r.get("comment_count"),
            definition_id: r.try_get("definition_id").ok().flatten(),
            valsiid: r.try_get("valsiid").ok().flatten(),
        }
    }))
}

fn box_err<E: std::fmt::Display>(e: E) -> AppError {
    AppError::Internal(e.to_string())
}

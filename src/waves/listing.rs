//! Activity lists current entities once. News and change history have separate semantics.
use super::dto::{ListingItem, ListingQuery, ListingResponse, ListingSort, ListingSource};
use crate::error::AppResult;
use deadpool_postgres::Pool;

const PREVIEW_LENGTH: i32 = 2048;

fn preview(kind: &str, mut text: String) -> String {
    // PostgreSQL counts Unicode characters. Prefer a complete paragraph or line
    // over cutting through a link, formula or markup in the next block.
    if text.chars().count() > PREVIEW_LENGTH as usize {
        text.pop();
        let boundary = text
            .rfind("\n\n")
            .or_else(|| text.rfind('\n'))
            .or_else(|| text.rfind(char::is_whitespace));
        if let Some(end) = boundary.filter(|&end| end >= text.len() / 2) {
            text.truncate(end);
        }
        text.push('…');
    }
    if kind == "wiki" {
        crate::wiki::markdown::rewrite_wiki_links_for_lensisku(&text)
    } else {
        text
    }
}

fn ordering(sort: ListingSort, prefix: &str) -> String {
    let key = match sort {
        ListingSort::Newest => format!("{prefix}at_time DESC NULLS LAST"),
        ListingSort::Oldest => format!("{prefix}at_time ASC NULLS LAST"),
        ListingSort::Title => format!("lower({prefix}title) ASC"),
        ListingSort::Reverse => format!("lower({prefix}title) DESC"),
    };
    format!("{key}, {prefix}kind, {prefix}id DESC")
}

fn pattern(search: &str) -> Option<String> {
    let term = search.trim();
    (!term.is_empty()).then(|| {
        crate::search_helpers::like_contains_pattern(&crate::search_helpers::escape_like(term))
    })
}

pub(super) async fn list(
    pool: &Pool,
    query: ListingQuery,
    viewer: Option<i32>,
) -> AppResult<ListingResponse> {
    let client = pool.get().await?;
    select(&client, query, viewer).await
}

async fn select(
    client: &tokio_postgres::Client,
    query: ListingQuery,
    viewer: Option<i32>,
) -> AppResult<ListingResponse> {
    let source = match query.source {
        ListingSource::All => "all",
        ListingSource::Comments => "comments",
        ListingSource::Jbotcan => "jbotcan",
        ListingSource::Freeforums => "freeforums",
        ListingSource::Mail => "mail",
        ListingSource::Wiki => "wiki",
        ListingSource::Definitions => "definitions",
    };
    let threads = matches!(query.source, ListingSource::Mail) && query.threads;
    let (page, per_page, offset) =
        crate::pagination::page_window(query.page, query.per_page, 20, 100);
    let search = query.search.as_deref().and_then(pattern);
    let sql = include_str!("listing.sql")
        .replace("/*CANONICAL*/", include_str!("canonical.sql"))
        .replace("/*ORDER*/", &ordering(query.sort, ""))
        .replace("/*PAGE_ORDER*/", &ordering(query.sort, "p."));
    let rows = client
        .query(
            &sql,
            &[
                &source,
                &search,
                &query.from,
                &query.before,
                &viewer,
                &threads,
                &per_page,
                &offset,
                &matches!(query.sort, ListingSort::Title | ListingSort::Reverse),
                &(PREVIEW_LENGTH + 1),
            ],
        )
        .await?;
    let mut total = 0;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        total = row.try_get("total")?;
        // The outer join supplies the total even when the page is empty.
        let Some(id) = row.try_get("id")? else {
            continue;
        };
        let kind: String = row.try_get("kind")?;
        items.push(ListingItem {
            id,
            excerpt: preview(&kind, row.try_get("excerpt")?),
            kind,
            source: row.try_get("source")?,
            title: row.try_get("title")?,
            at_time: row.try_get("at_time")?,
            subject: row.try_get("subject")?,
            match_count: row.try_get("match_count")?,
            thread_id: row.try_get("threadid")?,
            parent_id: row.try_get("parentid")?,
            langid: row.try_get("langid")?,
            tag: row.try_get("tag")?,
        });
    }
    Ok(ListingResponse {
        version: 1,
        items,
        total,
        page,
        per_page,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn search_is_literal_and_blank_browses() {
        assert_eq!(pattern("  "), None);
        assert_eq!(pattern(r" 50%_a\b ").as_deref(), Some(r"%50\%\_a\\b%"));
    }

    #[test]
    fn previews_keep_whole_blocks_and_unicode() {
        let block = "漢".repeat(1500);
        let sample = format!("{block}\n\n{}", "x".repeat(547));
        assert_eq!(preview("comment", sample), format!("{block}…"));
        let exact = "漢".repeat(PREVIEW_LENGTH as usize);
        assert_eq!(preview("definition", exact.clone()), exact);
        assert_eq!(preview("mail", format!("{exact}字")), format!("{exact}…"));
    }

    #[tokio::test]
    #[ignore = "requires a disposable PostgreSQL listing test database"]
    async fn all_pages_and_matching_threads() -> AppResult<()> {
        let url = crate::test_db_guard::disposable_database_url("LENSISKU_FEED_TEST_DATABASE_URL");
        let (client, connection) = tokio_postgres::connect(&url, tokio_postgres::NoTls).await?;
        tokio::spawn(async move {
            let _ = connection.await;
        });
        client.batch_execute("BEGIN").await?;
        client
            .batch_execute(include_str!("../../tests/fixtures/activity_listing.sql"))
            .await?;
        client
            .batch_execute(include_str!(
                "../../migrations/V185__comment_visibility_policy.sql"
            ))
            .await?;
        client
            .batch_execute(include_str!("../../migrations/V210__activity_browse.sql"))
            .await?;
        let previews = select(&client, ListingQuery::default(), None).await?;
        let excerpt = |title: &str| {
            previews
                .items
                .iter()
                .find(|item| item.title == title)
                .unwrap()
                .excerpt
                .as_str()
        };
        assert_eq!(excerpt("Page"), "**Page** [Link](/wiki/Next)");
        assert_eq!(excerpt("Root"), "**Text**<br>{coi}");
        assert_eq!(excerpt("topic 125"), "<b>Mail</b>");
        assert!(excerpt("blanu").ends_with("$x_{1}$ {blanu}"));
        for sort in [
            ListingSort::Newest,
            ListingSort::Oldest,
            ListingSort::Title,
            ListingSort::Reverse,
        ] {
            let mut ids = HashSet::new();
            for page in 1..=8 {
                let result = select(
                    &client,
                    ListingQuery {
                        page: Some(page),
                        sort,
                        ..Default::default()
                    },
                    None,
                )
                .await?;
                assert_eq!(result.total, 131);
                for item in result.items {
                    assert!(ids.insert((item.kind, item.id)));
                }
            }
            assert_eq!(ids.len(), 131);
        }
        let mail = || ListingQuery {
            source: ListingSource::Mail,
            threads: true,
            ..Default::default()
        };
        let deep = select(
            &client,
            ListingQuery {
                page: Some(7),
                ..mail()
            },
            None,
        )
        .await?;
        assert_eq!(deep.total, 123);
        assert_eq!(deep.items.len(), 3);
        let matches = select(
            &client,
            ListingQuery {
                search: Some("needle".into()),
                ..mail()
            },
            None,
        )
        .await?;
        assert_eq!(matches.total, 1);
        assert_eq!(matches.items[0].id, 2);
        assert_eq!(matches.items[0].match_count, 2);
        let dated = select(
            &client,
            ListingQuery {
                from: Some("2020-01-03T00:00:00Z".parse().unwrap()),
                before: Some("2020-01-04T00:00:00Z".parse().unwrap()),
                ..mail()
            },
            None,
        )
        .await?;
        assert_eq!(dated.items[0].id, 2);
        assert_eq!(dated.items[0].match_count, 1);
        let comments = || ListingQuery {
            source: ListingSource::Comments,
            ..Default::default()
        };
        assert_eq!(select(&client, comments(), None).await?.total, 0);
        assert_eq!(select(&client, comments(), Some(42)).await?.total, 1);
        let first = select(
            &client,
            ListingQuery {
                sort: ListingSort::Title,
                ..Default::default()
            },
            None,
        )
        .await?;
        assert_eq!(first.items[0].title, "");
        assert!(first.items.iter().any(|item| item.title == "blanu"));
        for (viewer, expected) in [(None, 131), (Some(7), 131), (Some(42), 132)] {
            let policy = client
                .query_one(
                    "SELECT can_read_comment(2, $1), can_read_comment(3, $1), can_read_comment(99, $1)",
                    &[&viewer],
                )
                .await?;
            assert_eq!(policy.get::<_, bool>(0), viewer == Some(42));
            assert!(policy.get::<_, bool>(1));
            assert!(!policy.get::<_, bool>(2));
            let result = select(&client, ListingQuery::default(), viewer).await?;
            assert_eq!(result.total, expected);
            assert_eq!(
                result.items.iter().any(|item| item.title == "Hidden"),
                viewer == Some(42)
            );
            assert!(result.items.iter().any(|item| item.title == "Forum"));
        }
        client.batch_execute("ROLLBACK").await?;
        Ok(())
    }
}

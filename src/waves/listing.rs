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
    let mut response = select(&client, query, viewer).await?;
    drop(client);
    attach_edit_diffs(pool, &mut response.items).await?;
    Ok(response)
}

async fn select(
    client: &tokio_postgres::Client,
    query: ListingQuery,
    viewer: Option<i32>,
) -> AppResult<ListingResponse> {
    let source = match query.source {
        ListingSource::Discussions => "discussions",
        ListingSource::All => "all",
        ListingSource::Comments => "comments",
        ListingSource::Jbotcan => "jbotcan",
        ListingSource::Freeforums => "freeforums",
        ListingSource::Mail => "mail",
        ListingSource::Wiki => "wiki",
        ListingSource::Definitions => "definitions",
    };
    let threads = query.threads
        && !matches!(
            query.source,
            ListingSource::Definitions | ListingSource::Wiki
        );
    let (page, per_page, offset) =
        crate::pagination::page_window(query.page, query.per_page, 20, 100);
    let limit = if query.counts_only { 0 } else { per_page };
    let search = query.search.as_deref().and_then(pattern);
    // Only wiki-capable scopes need the mirror subquery. Planning it for the
    // whole archive can trigger expensive JIT compilation even when unused.
    let canonical = match query.source {
        ListingSource::All | ListingSource::Wiki => include_str!("canonical.sql"),
        _ => "TRUE",
    };
    let sql = include_str!("listing.sql")
        .replace("/*CANONICAL*/", canonical)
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
                &limit,
                &offset,
                &matches!(query.sort, ListingSort::Title | ListingSort::Reverse),
                &(PREVIEW_LENGTH + 1),
            ],
        )
        .await?;
    let mut source_counts = None;
    let mut total = 0;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        total = row.try_get("total")?;
        if matches!(query.source, ListingSource::All) && source_counts.is_none() {
            source_counts = Some(std::collections::BTreeMap::from([
                ("discussions".into(), row.try_get("discussions")?),
                ("wiki".into(), row.try_get("wiki")?),
                ("mail".into(), row.try_get("mail")?),
            ]));
        }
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
            diff: None,
        });
    }
    Ok(ListingResponse {
        source_counts,
        version: 1,
        items,
        total,
        page,
        per_page,
    })
}

/// Attach the diff of the latest version against the previous one for definition
/// and native wiki rows whose latest version edited an existing entry.
async fn attach_edit_diffs(pool: &Pool, items: &mut [ListingItem]) -> AppResult<()> {
    let ids: Vec<i32> = items
        .iter()
        .filter(|item| item.kind == "definition" || item.kind == "native_wiki")
        .map(|item| item.id)
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    let mut client = pool.get().await?;
    let transaction = client.transaction().await?;
    let rows = transaction
        .query(
            "SELECT latest.definition_id, latest.version_id, previous.version_id AS prev_version_id
             FROM unnest($1::integer[]) AS ids(definition_id)
             JOIN LATERAL (
                 SELECT dv.definition_id, dv.version_id, dv.created_at
                 FROM definition_versions dv
                 WHERE dv.definition_id = ids.definition_id
                 ORDER BY dv.created_at DESC, dv.version_id DESC
                 LIMIT 1
             ) latest ON true
             JOIN LATERAL (
                 SELECT prev_dv.version_id
                 FROM definition_versions prev_dv
                 WHERE prev_dv.definition_id = latest.definition_id
                   AND prev_dv.created_at < latest.created_at
                 ORDER BY prev_dv.created_at DESC
                 LIMIT 1
             ) previous ON true",
            &[&ids],
        )
        .await?;
    let mut diffs = std::collections::HashMap::new();
    for row in rows {
        let definition_id: i32 = row.get("definition_id");
        let version_id: i32 = row.get("version_id");
        let prev_version_id: i32 = row.get("prev_version_id");
        match crate::versions::service::get_diff(&transaction, prev_version_id, version_id).await {
            Ok(diff) if !diff.changes.is_empty() => {
                diffs.insert(definition_id, diff);
            }
            Ok(_) => {}
            Err(e) => log::error!("Failed to get diff for version {version_id}: {e}"),
        }
    }
    transaction.commit().await?;
    for item in items.iter_mut() {
        if item.kind == "definition" || item.kind == "native_wiki" {
            item.diff = diffs.remove(&item.id);
        }
    }
    Ok(())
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
        for (source, threads, expected) in [
            (ListingSource::Discussions, false, 128),
            (ListingSource::Discussions, true, 125),
            (ListingSource::Jbotcan, false, 2),
            (ListingSource::Jbotcan, true, 1),
            (ListingSource::Freeforums, true, 1),
        ] {
            let result = select(
                &client,
                ListingQuery {
                    source,
                    threads,
                    ..Default::default()
                },
                None,
            )
            .await?;
            assert_eq!(result.total, expected);
            if threads && matches!(source, ListingSource::Jbotcan | ListingSource::Discussions) {
                let item = result.items.iter().find(|i| i.source == "jbotcan").unwrap();
                assert_eq!((item.thread_id, item.id, item.match_count), (Some(1), 4, 2));
            }
        }
        let reply_only = select(
            &client,
            ListingQuery {
                source: ListingSource::Discussions,
                threads: true,
                search: Some("Reply".into()),
                ..Default::default()
            },
            None,
        )
        .await?;
        assert_eq!(reply_only.total, 1);
        assert_eq!(reply_only.items[0].match_count, 1);
        let private = select(
            &client,
            ListingQuery {
                source: ListingSource::Discussions,
                threads: true,
                search: Some("Hidden".into()),
                ..Default::default()
            },
            None,
        )
        .await?;
        assert_eq!(private.total, 0);
        let grouped = select(
            &client,
            ListingQuery {
                threads: true,
                counts_only: true,
                ..Default::default()
            },
            None,
        )
        .await?;
        assert_eq!(grouped.source_counts.unwrap()["discussions"], 125);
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
            let counts = result.source_counts.as_ref().unwrap();
            assert_eq!(counts["discussions"], expected - 3);
            assert_eq!(counts["wiki"], 2);
            assert_eq!(counts["mail"], 125);
            let totals = select(
                &client,
                ListingQuery {
                    counts_only: true,
                    ..Default::default()
                },
                viewer,
            )
            .await?;
            assert!(totals.items.is_empty());
            assert_eq!(totals.total, expected);
            assert_eq!(totals.source_counts, result.source_counts);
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

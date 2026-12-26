//! Stable ID ranges avoid offset drift when a headword is added or removed.
use super::seo::entry_path;
use crate::error::{AppError, AppResult};
use crate::middleware::cache::RedisCache;
use crate::utils::seo::{LOCALES, SITE_ORIGIN};
use deadpool_postgres::Pool;
use std::time::Duration;

const WIDTH: i32 = 4000;
const TTL: Duration = Duration::from_secs(86400);
const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>"#;
const NS: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";
// Match the dictionary resolver. Slashes and literal underscores cannot round-trip
// through the router's path segment and underscore-to-space conversion.
const ENTRIES: &str = "FROM valsi v JOIN languages l ON l.langid = v.source_langid
    WHERE v.typeid <> 16 AND v.valsiid >= 0
    AND octet_length(v.word) BETWEEN 1 AND 500 AND octet_length(l.tag) BETWEEN 1 AND 128
    AND v.word NOT IN ('.', '..') AND l.tag NOT IN ('.', '..')
    AND v.word !~ '[/_]' AND l.tag NOT LIKE '%/%'
    AND EXISTS (SELECT 1 FROM definitions d WHERE d.valsiid = v.valsiid)";

fn bounds(part: i32) -> Option<(i32, i32)> {
    let first = part.checked_mul(WIDTH)?;
    (first >= 0).then(|| (first, first.saturating_add(WIDTH - 1)))
}

fn index_xml(parts: Vec<i32>) -> AppResult<String> {
    if parts.len() > 50_000 {
        return Err(AppError::Internal("sitemap index capacity exceeded".into()));
    }
    let mut xml = format!(r#"{XML}<sitemapindex xmlns="{NS}">"#);
    for part in parts {
        xml.push_str(&format!(
            "<sitemap><loc>{SITE_ORIGIN}/sitemap-{part}.xml</loc></sitemap>"
        ));
    }
    xml.push_str("</sitemapindex>");
    Ok(xml)
}

pub(super) async fn index(pool: &Pool, cache: &RedisCache) -> AppResult<String> {
    cache
        .get_or_set(
            "sitemap:v2:index",
            || async {
                let sql = format!(
                    "SELECT DISTINCT v.valsiid / $1 AS part {ENTRIES} ORDER BY part LIMIT 50001"
                );
                let rows = pool.get().await?.query(&sql, &[&WIDTH]).await?;
                tokio::task::spawn_blocking(move || {
                    let parts = rows
                        .iter()
                        .map(|row| row.try_get("part"))
                        .collect::<Result<Vec<i32>, _>>()?;
                    index_xml(parts)
                })
                .await?
            },
            Some(TTL),
        )
        .await
}

fn urls(entries: impl Iterator<Item = (String, String)>) -> String {
    let mut xml = format!(r#"{XML}<urlset xmlns="{NS}">"#);
    for (tag, word) in entries {
        for locale in LOCALES {
            let path = entry_path(locale, Some(&tag), &word);
            xml.push_str(&format!("<url><loc>{SITE_ORIGIN}{path}</loc></url>"));
        }
    }
    xml.push_str("</urlset>");
    xml
}

pub(super) async fn part(pool: &Pool, cache: &RedisCache, part: i32) -> AppResult<Option<String>> {
    let Some((first, last)) = bounds(part) else {
        return Ok(None);
    };
    let key = format!("sitemap:v2:part:{part}");
    if let Ok(Some(xml)) = cache.get::<String>(&key).await {
        return Ok(Some(xml));
    }
    let sql = format!(
        "SELECT l.tag, v.word {ENTRIES} AND v.valsiid BETWEEN $1 AND $2 ORDER BY v.valsiid"
    );
    let rows = pool.get().await?.query(&sql, &[&first, &last]).await?;
    if rows.is_empty() {
        return Ok(None);
    }
    let xml = tokio::task::spawn_blocking(move || -> AppResult<String> {
        let entries = rows
            .iter()
            .map(|row| Ok((row.try_get("tag")?, row.try_get("word")?)))
            .collect::<AppResult<Vec<(String, String)>>>()?;
        Ok(urls(entries.into_iter()))
    })
    .await??;
    cache.set(&key, &xml, Some(TTL)).await?;
    Ok(Some(xml))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_do_not_overlap_or_overflow() {
        assert_eq!(bounds(0), Some((0, WIDTH - 1)));
        assert_eq!(bounds(1), Some((WIDTH, 2 * WIDTH - 1)));
        assert_eq!(bounds(-1), None);
        assert_eq!(bounds(i32::MAX), None);
        assert_eq!(bounds(i32::MAX / WIDTH).unwrap().1, i32::MAX);
    }

    #[test]
    fn canonical_locations_encode_both_segments_and_cover_every_locale() {
        let xml = urls(std::iter::once(("art-guaspi".into(), "a & b?".into())));
        assert_eq!(xml.matches("<url>").count(), LOCALES.len());
        for locale in LOCALES {
            assert!(xml.contains(&format!(
                "<loc>{SITE_ORIGIN}/{locale}/valsi/art-guaspi/a_%26_b%3F</loc>"
            )));
        }
        let index = index_xml(vec![0, 3]).unwrap();
        assert_eq!(index.matches("<sitemap>").count(), 2);
        assert!(index.contains(&format!("<loc>{SITE_ORIGIN}/sitemap-3.xml</loc>")));
        assert!(index_xml(vec![0; 50_001]).is_err());
    }
}

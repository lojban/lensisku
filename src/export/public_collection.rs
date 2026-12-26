use super::{
    models::{ExportFormat, SearchExportQuery},
    service::{export_search_results, ExportError},
};
use crate::middleware::cache::RedisCache;
use deadpool_postgres::Pool;
use std::time::Duration;
use tokio::{sync::Mutex, time::timeout};

const REVISION: &str = include_str!("collection_revision.sql");
const CACHE_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_CACHED_BYTES: usize = 32 * 1024 * 1024;
// Bound concurrent guest renders and coalesce identical misses without a growing lock map.
static RENDERS: [Mutex<()>; 4] = [const { Mutex::const_new(()) }; 4];

async fn revision(pool: &Pool, id: i32) -> Result<String, ExportError> {
    let row = pool
        .get()
        .await?
        .query_opt(REVISION, &[&id])
        .await?
        .ok_or(ExportError::AccessDenied)?;
    Ok(row.try_get(0)?)
}

fn query(id: i32, format: ExportFormat) -> SearchExportQuery {
    SearchExportQuery {
        format: Some(format.to_string()),
        collection_ids: Some(id.to_string()),
        collection_only: Some(true),
        full_collection: Some(format == ExportFormat::Json),
        ..Default::default()
    }
}

// A single hash holds all formats. Compare and evict atomically across
// workers so an edit cannot leave another format available under the new version.
const CACHE: &str = r#"
    if redis.call('HGET', KEYS[1], 'revision') ~= ARGV[1] then
        redis.call('UNLINK', KEYS[1])
    end
    if ARGV[3] then
        redis.call('HSET', KEYS[1], 'revision', ARGV[1], ARGV[2], ARGV[3])
        redis.call('EXPIRE', KEYS[1], 3600)
        return nil
    end
    return redis.call('HGET', KEYS[1], ARGV[2])
"#;

async fn cached(
    cache: &RedisCache,
    key: &str,
    version: &str,
    format: ExportFormat,
    write: Option<&[u8]>,
) -> Option<Vec<u8>> {
    let operation = async {
        let mut conn = cache.client.get_multiplexed_async_connection().await?;
        let mut cmd = redis::cmd("EVAL");
        cmd.arg(CACHE)
            .arg(1)
            .arg(key)
            .arg(version)
            .arg(format.to_string());
        if let Some(bytes) = write {
            cmd.arg(bytes);
        }
        cmd.query_async::<Option<Vec<u8>>>(&mut conn).await
    };
    timeout(CACHE_TIMEOUT, operation).await.ok()?.ok()?
}

pub async fn download(
    pool: &Pool,
    cache: &RedisCache,
    id: i32,
    format: ExportFormat,
) -> Result<Vec<u8>, ExportError> {
    let lock = RENDERS
        .get(id.unsigned_abs() as usize % RENDERS.len())
        .ok_or(ExportError::AccessDenied)?;
    let _guard = timeout(Duration::from_secs(60), lock.lock())
        .await
        .map_err(|_| ExportError::Busy)?;
    let key = format!("collection-export:v3:{id}");
    let version = match revision(pool, id).await {
        Err(ExportError::AccessDenied) => {
            let _ = cached(cache, &key, "", format, None).await;
            return Err(ExportError::AccessDenied);
        }
        result => result?,
    };
    if let Some(bytes) = cached(cache, &key, &version, format, None).await {
        return Ok(bytes);
    }

    let (bytes, _, _) = export_search_results(pool, &query(id, format), None).await?;
    // A render can span several queries. Never publish across a visibility or content change.
    if revision(pool, id).await? != version {
        return Err(ExportError::Busy);
    }
    if bytes.len() <= MAX_CACHED_BYTES {
        let _ = cached(cache, &key, &version, format, Some(&bytes)).await;
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_downloads_are_collection_only() {
        for format in [
            ExportFormat::Pdf,
            ExportFormat::Json,
            ExportFormat::Xml,
            ExportFormat::LaTeX,
            ExportFormat::Tsv,
        ] {
            let q = query(22, format);
            assert_eq!(q.collection_ids.as_deref(), Some("22"));
            assert_eq!(q.collection_only, Some(true));
            assert_eq!(q.full_collection, Some(format == ExportFormat::Json));
            assert_ne!(q.include_popular_collections, Some(true));
        }
    }

    #[actix_web::test]
    #[ignore = "requires disposable PostgreSQL and local Redis (EXPORT_TEST_REDIS_URL or EXPORT_TEST_REDIS_SOCKET)"]
    async fn guest_downloads_follow_content_and_visibility() {
        use actix_web::{test, web, App};
        use redis::AsyncCommands;
        let url = crate::test_db_guard::disposable_database_url("EXPORT_TEST_DATABASE_URL");
        let manager = deadpool_postgres::Manager::new(url.parse().unwrap(), tokio_postgres::NoTls);
        let pool = Pool::builder(manager).max_size(1).build().unwrap();
        pool.get()
            .await
            .unwrap()
            .batch_execute(include_str!("collection_test.sql"))
            .await
            .unwrap();
        let redis_url = if std::env::var_os("EXPORT_TEST_REDIS_URL").is_some() {
            crate::test_db_guard::disposable_redis_url("EXPORT_TEST_REDIS_URL")
        } else {
            let socket = std::env::var("EXPORT_TEST_REDIS_SOCKET").unwrap();
            assert!(socket.ends_with("/export_test.sock") && socket.starts_with('/'));
            format!("redis+unix://{socket}")
        };
        let cache = RedisCache::new(&redis_url, Duration::from_secs(60)).unwrap();
        let mut redis = cache
            .client
            .get_multiplexed_async_connection()
            .await
            .unwrap();
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(cache))
                .configure(crate::export::configure),
        )
        .await;
        let request = |fmt: &str| {
            test::TestRequest::get()
                .uri(&format!("/export/collections/22/{fmt}"))
                .to_request()
        };
        let key = "collection-export:v3:22";
        for fmt in ["json", "latex", "tsv", "xml"] {
            let response = test::call_service(&app, request(fmt)).await;
            assert_eq!(response.status(), 200, "{fmt}");
            let body = test::read_body(response).await;
            assert_eq!(redis.hget::<_, _, Vec<u8>>(key, fmt).await.unwrap(), body);
            if fmt == "json" {
                let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(json["items"][0]["definition"], "first");
                assert!(json["format_version"].is_number());
                // Full backups use course order for level and item references.
                assert_eq!(json["items"][1]["word"], "Zvati");
                assert_eq!(json["items"][2]["word"], "abcu");
            } else {
                // PDF is rendered from this same LaTeX source.
                let text = if fmt == "tsv" {
                    use std::io::Read;
                    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&body)).unwrap();
                    let mut text = String::new();
                    archive
                        .by_name("collection-items.tsv")
                        .unwrap()
                        .read_to_string(&mut text)
                        .unwrap();
                    text
                } else {
                    String::from_utf8(body.to_vec()).unwrap()
                };
                let offsets = ["abcu", "bacru", "Zvati"].map(|word| text.find(word).unwrap());
                assert!(offsets.is_sorted(), "{fmt} headwords must be alphabetical");
            }
        }
        // Optional where the same XeLaTeX packages/fonts as production are installed.
        if std::env::var_os("EXPORT_TEST_PDF").is_some() {
            let pdf = test::call_and_read_body(&app, request("pdf")).await;
            assert!(pdf.starts_with(b"%PDF-"));
            assert_eq!(redis.hget::<_, _, Vec<u8>>(key, "pdf").await.unwrap(), pdf);
        }
        redis
            .hset::<_, _, _, ()>(key, "pdf", b"cached")
            .await
            .unwrap();
        assert_eq!(
            test::call_and_read_body(&app, request("pdf")).await,
            "cached"
        );
        for (sql, expected) in [
            ("UPDATE definitions SET definition='second'", "second"),
            ("UPDATE collections SET name='renamed'", "renamed"),
            ("UPDATE collection_items SET notes='edited'", "edited"),
        ] {
            pool.get().await.unwrap().execute(sql, &[]).await.unwrap();
            let body = test::call_and_read_body(&app, request("json")).await;
            assert!(!redis.hexists::<_, _, bool>(key, "pdf").await.unwrap());
            assert!(std::str::from_utf8(&body).unwrap().contains(expected));
        }
        pool.get()
            .await
            .unwrap()
            .execute("UPDATE collections SET is_public=false", &[])
            .await
            .unwrap();
        assert_eq!(
            test::call_service(&app, request("json")).await.status(),
            404
        );
        assert!(!redis.exists::<_, bool>(key).await.unwrap());
        assert_eq!(
            test::call_service(&app, request("invalid")).await.status(),
            400
        );
    }
}

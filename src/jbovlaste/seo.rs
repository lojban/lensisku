use super::{EntryLookup, ValsiDefinitionsQuery};
use crate::error::AppError;
use actix_web::{get, web, HttpResponse, Responder};
use deadpool_postgres::Pool;

use crate::utils::seo::{self, LOCALES};

fn is_reserved_valsi_path(word: &str) -> bool {
    word.eq_ignore_ascii_case("add")
}

fn entry_description(
    word: &str,
    type_name: &str,
    definition: Option<&str>,
    locale: &str,
) -> String {
    if let Some(def) = definition.filter(|s| !s.trim().is_empty()) {
        let preview = seo::plain_preview(def, 120);
        if !preview.is_empty() {
            return seo::compact(&format!("{word} ({type_name}): {preview}"), 155);
        }
    }
    seo::compact(
        &format!("{word} ({type_name}) — {}", seo::site_title(locale)),
        155,
    )
}

async fn fetch_valsi_seo(
    pool: &Pool,
    entry: &EntryLookup,
    locale: &str,
) -> Result<Option<(String, String, i32)>, AppError> {
    let client = pool.get().await?;
    let row = client
        .query_opt(
            &format!(
                "SELECT v.word, v.source_langid, vt.descriptor AS type_name,
                    (SELECT LEFT(d.definition, 800)
                     FROM definitions d
                     WHERE d.valsiid = v.valsiid
                     ORDER BY d.definitionid
                     LIMIT 1) AS body
             FROM valsi v
             JOIN valsitypes vt ON v.typeid = vt.typeid
             WHERE {}",
                super::service::ENTRY_FILTER
            ),
            &[&entry.id, &entry.word, &entry.source, &entry.highlight],
        )
        .await?;

    Ok(row.map(|row| {
        let word: String = row.get("word");
        let type_name: String = row.get("type_name");
        let body: Option<String> = row.get("body");
        (
            word.clone(),
            entry_description(&word, &type_name, body.as_deref(), locale),
            row.get("source_langid"),
        )
    }))
}

#[get("/{locale}/valsi/{word}")]
pub async fn valsi_page(
    pool: web::Data<Pool>,
    path: web::Path<(String, String)>,
    query: web::Query<ValsiDefinitionsQuery>,
) -> impl Responder {
    let (locale, word_raw) = path.into_inner();
    let word_raw = word_raw.trim_end_matches('/').to_string();
    if !LOCALES.contains(&locale.as_str())
        || word_raw.is_empty()
        || word_raw.len() > 500
        || is_reserved_valsi_path(&word_raw)
    {
        return HttpResponse::NotFound().finish();
    }

    match fetch_valsi_seo(&pool, &query.lookup(&word_raw), &locale).await {
        Ok(Some((word, description, source))) => {
            let slug = word.replace(' ', "_");
            let encoded = urlencoding::encode(&slug);
            let mut canonical_path = format!("/{locale}/valsi/{encoded}");
            if source != 1 {
                canonical_path.push_str(&format!("?source_langid={source}"));
            }
            seo::html_response(&locale, &word, &description, &canonical_path).await
        }
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::{is_reserved_valsi_path, valsi_page};
    use actix_web::{http::StatusCode, test as actix_test, web, App, HttpResponse};

    #[test]
    fn reserves_add_path() {
        assert!(is_reserved_valsi_path("add"));
        assert!(!is_reserved_valsi_path("broda"));
    }

    #[actix_web::test]
    async fn jbovlaste_api_paths_are_not_captured_by_seo_routes() {
        let app = actix_test::init_service(
            App::new()
                .service(web::scope("jbovlaste").route(
                    "/valsi/{word}",
                    web::get().to(|| async { HttpResponse::Ok().finish() }),
                ))
                .service(valsi_page),
        )
        .await;
        let request = actix_test::TestRequest::get()
            .uri("/jbovlaste/valsi/broda")
            .to_request();
        let response = actix_test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::OK);
    }
}

use super::{EntrySourcesQuery, ValsiDefinitionsQuery};
use actix_web::{get, web, HttpResponse, Responder};
use deadpool_postgres::Pool;

use crate::utils::seo::{self, LOCALES};

fn is_reserved_valsi_path(word: &str) -> bool {
    word.eq_ignore_ascii_case("add")
}

pub(super) fn entry_path(locale: &str, tag: Option<&str>, word: &str) -> String {
    let slug = word.replace(' ', "_");
    let encoded = urlencoding::encode(&slug);
    match tag {
        Some(tag) => format!("/{locale}/valsi/{}/{encoded}", urlencoding::encode(tag)),
        None => format!("/{locale}/valsi/{encoded}"),
    }
}

async fn render_entry(
    pool: &Pool,
    locale: &str,
    word: String,
    tag: Option<String>,
    query: &ValsiDefinitionsQuery,
) -> HttpResponse {
    if !LOCALES.contains(&locale)
        || word.is_empty()
        || word.len() > 500
        || (tag.is_none() && is_reserved_valsi_path(&word))
    {
        return HttpResponse::NotFound().finish();
    }
    let request = EntrySourcesQuery {
        word,
        source_tag: tag,
        source_langid: query.source_langid,
        highlight_definition_id: query.highlight_definition_id,
    };
    let entries = match super::service::resolve_entry(pool, &request, true).await {
        Ok(Some(entries)) => entries,
        Ok(None) => return HttpResponse::NotFound().finish(),
        Err(e) => return HttpResponse::from_error(e),
    };
    let (path, title, description) = match entries
        .sources
        .iter()
        .find(|s| Some(s.valsiid) == entries.selected_id)
    {
        Some(source) => {
            let title = format!("{} — {}", entries.word, source.name);
            let description =
                seo::plain_preview(source.preview.as_deref().unwrap_or_default(), 155);
            (
                entry_path(locale, Some(&source.tag), &entries.word),
                title,
                description,
            )
        }
        None => (
            entry_path(locale, None, &entries.word),
            entries.word,
            entries
                .sources
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        ),
    };
    seo::html_response(locale, &title, &description, &path).await
}

#[get("/{locale}/valsi/{tag}/{word}")]
pub async fn tagged_valsi_page(
    pool: web::Data<Pool>,
    path: web::Path<(String, String, String)>,
    query: web::Query<ValsiDefinitionsQuery>,
) -> impl Responder {
    let (locale, tag, word) = path.into_inner();
    render_entry(&pool, &locale, word, Some(tag), &query).await
}

#[get("/{locale}/valsi/{word}")]
pub async fn valsi_page(
    pool: web::Data<Pool>,
    path: web::Path<(String, String)>,
    query: web::Query<ValsiDefinitionsQuery>,
) -> impl Responder {
    let (locale, word) = path.into_inner();
    render_entry(&pool, &locale, word, None, &query).await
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

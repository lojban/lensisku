use super::models::CachedExport;
use super::service;
use actix_web::http::header;
use actix_web::{get, web, HttpResponse, Responder};
use deadpool_postgres::Pool;

use crate::{
    auth::Claims,
    export::models::{ExportFormat, ExportOptions, SearchExportQuery},
};

#[utoipa::path(
    get,
    path = "/export/cached",
    tag = "export",
    responses(
        (status = 200, description = "List of cached exports", body = Vec<CachedExport>),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "List all cached dictionary exports"
)]
#[get("/cached")]
pub async fn list_cached_exports(pool: web::Data<Pool>) -> impl Responder {
    match service::list_cached_exports(&pool).await {
        Ok(exports) => HttpResponse::Ok().json(exports),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[utoipa::path(
    get,
    path = "/export/cached/{language_tag}/{format}",
    tag = "export",
    params(
        ("language_tag" = String, Path, description = "Language tag"),
        ("format" = String, Path, description = "Export format (pdf, latex, xml, json, tsv)"),
        ("source_lang" = Option<String>, Query, description = "Source language tag (defaults to Lojban / jbo)"),
        ("positive_scores_only" = Option<bool>, Query, description = "Only include positive-scored entries (defaults to true)")
    ),
    responses(
        (status = 200, description = "Cached export file"),
        (status = 404, description = "Export not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Download a cached dictionary export"
)]
#[get("/cached/{language_tag}/{format}")]
pub async fn download_cached_export(
    pool: web::Data<Pool>,
    path: web::Path<(String, String)>,
    query: web::Query<ExportOptions>,
) -> impl Responder {
    let (language_tag, format) = path.into_inner();
    let source_language_tag = query
        .source_lang
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("jbo");
    let positive_scores_only = query.positive_scores_only.unwrap_or(true);

    match service::get_cached_export(
        &pool,
        &language_tag,
        source_language_tag,
        &format,
        positive_scores_only,
    )
    .await
    {
        Ok((content, content_type, filename)) => HttpResponse::Ok()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .content_type(content_type)
            .append_header((
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", filename),
            ))
            .body(content),
        Err(service::ExportError::NotFound(_)) => HttpResponse::NotFound().finish(),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[utoipa::path(
    get,
    path = "/export/dictionary/{lang}",
    tag = "export",
    params(
        ("lang" = String, Path, description = "Language tag"),
        ("format" = Option<String>, Query, description = "Export format (pdf, latex, xml, json, tsv)"),
        ("background" = Option<bool>, Query, description = "Poll for full dictionary exports on a cache miss"),
        ("positive_scores_only" = Option<bool>, Query, description = "When true (default), export one best positive-scored definition per word. When false, export every definition including zero/negative scores."),
        ("collection_id" = Option<i32>, Query, description = "Export only definitions from specific collection"),
        ("source_lang" = Option<String>, Query, description = "Language tag of the source/word language (defaults to Lojban)")
    ),
    responses(
        (status = 200, description = "Dictionary exported successfully"),
        (status = 202, description = "Retry the same request after Retry-After seconds"),
        (status = 503, description = "Background dictionary export failed"),
        (status = 400, description = "Invalid parameters"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Export dictionary for specified language"
)]
#[get("/dictionary/{lang}")]
pub async fn export_dictionary(
    pool: web::Data<Pool>,
    lang: web::Path<String>,
    query: web::Query<ExportOptions>,
    claims: Option<Claims>,
) -> impl Responder {
    let format = match query.format.as_deref().unwrap_or("pdf") {
        "pdf" => ExportFormat::Pdf,
        "latex" | "tex" => ExportFormat::LaTeX,
        "xml" => ExportFormat::Xml,
        "json" => ExportFormat::Json,
        "tsv" => ExportFormat::Tsv,
        _ => {
            return HttpResponse::BadRequest()
                .body("Invalid format. Supported formats: pdf, latex, xml, json, tsv");
        }
    };

    match service::export_with_access_check(&pool, &lang, format, &query, claims.map(|c| c.sub))
        .await
    {
        Ok(None) => HttpResponse::Accepted()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .insert_header((header::RETRY_AFTER, "5"))
            .finish(),
        Err(service::ExportError::Busy) => HttpResponse::ServiceUnavailable().finish(),
        Ok(Some((content, content_type, filename))) => HttpResponse::Ok()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .content_type(content_type)
            .append_header((
                "Content-Disposition",
                format!("attachment; filename=\"{}\"", filename),
            ))
            .body(content),
        Err(service::ExportError::AccessDenied) => HttpResponse::Forbidden().finish(),
        Err(e @ (service::ExportError::InvalidLanguage | service::ExportError::BadRequest(_))) => {
            HttpResponse::BadRequest().body(e.to_string())
        }
        Err(e @ service::ExportError::NotFound(_)) => HttpResponse::NotFound().body(e.to_string()),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[utoipa::path(
    get,
    path = "/export/search",
    tag = "export",
    params(
        ("format" = Option<String>, Query, description = "Export format (pdf, latex, xml, json, tsv)"),
        ("search" = Option<String>, Query, description = "Search term"),
        ("languages" = Option<String>, Query, description = "Comma-separated definition language ids"),
        ("selmaho" = Option<String>, Query, description = "Filter by selma'o"),
        ("word_type" = Option<String>, Query, description = "Comma-separated valsi type ids"),
        ("username" = Option<String>, Query, description = "Comma-separated author usernames to include"),
        ("exclude_usernames" = Option<String>, Query, description = "Comma-separated author usernames to exclude"),
        ("source_langid" = Option<i32>, Query, description = "Source language id of the valsi (default Lojban)"),
        ("search_in_phrases" = Option<bool>, Query, description = "When false, exclude phrase (type 15) entries"),
        ("semantic" = Option<bool>, Query, description = "Use semantic ranking when search text is present"),
        ("collection_ids" = Option<String>, Query, description = "Comma-separated public collection ids; unioned with include-authors unless collection_only is set. Without authors, only collection matches are exported (no unscoped dictionary fallback)"),
        ("include_popular_collections" = Option<bool>, Query, description = "Also include the top 100 public collections by cards learnt in the last 3 months"),
        ("collection_only" = Option<bool>, Query, description = "When true with collection_ids, export only filtered collection items (authors filter items; no dictionary union)"),
        ("full_collection" = Option<bool>, Query, description = "When true with format=json and exactly one collection_id, export full collection backup (metadata, all items with images, levels). Same access as get collection.")
    ),
    responses(
        (status = 200, description = "Filtered search exported successfully"),
        (status = 400, description = "Invalid parameters, empty result, or too many rows"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Export dictionary and/or collection search results"
)]
#[get("/search")]
pub async fn export_search(
    pool: web::Data<Pool>,
    query: web::Query<SearchExportQuery>,
    claims: Option<Claims>,
) -> impl Responder {
    match ExportFormat::from_query(query.format.as_deref()) {
        Ok(_) => {}
        Err(msg) => return HttpResponse::BadRequest().body(msg),
    }

    match service::export_search_results(&pool, &query, claims.map(|c| c.sub)).await {
        Ok((content, content_type, filename)) => HttpResponse::Ok()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .content_type(content_type)
            .append_header((
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", filename),
            ))
            .body(content),
        Err(e @ service::ExportError::BadRequest(_)) => {
            HttpResponse::BadRequest().body(e.to_string())
        }
        Err(service::ExportError::AccessDenied) => HttpResponse::Forbidden().finish(),
        Err(e @ service::ExportError::NotFound(_)) => HttpResponse::NotFound().body(e.to_string()),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[utoipa::path(
    get,
    path = "/export/collections/{id}/{format}",
    tag = "export",
    params(("id" = i32, Path, description = "Public collection ID"),
        ("format" = String, Path, description = "pdf, json (full backup), latex, xml or tsv (zip)")),
    responses((status = 200, description = "Collection download"),
        (status = 400, description = "Invalid or empty export"),
        (status = 404, description = "No public collection"),
        (status = 503, description = "Retry later"))
)]
#[get("/collections/{id}/{format}")]
pub async fn download_public_collection(
    pool: web::Data<Pool>,
    cache: web::Data<crate::middleware::cache::RedisCache>,
    path: web::Path<(i32, String)>,
) -> impl Responder {
    let (id, name) = path.into_inner();
    let Ok(format) = ExportFormat::from_query(Some(&name)) else {
        return HttpResponse::BadRequest().finish();
    };
    if id <= 0 {
        return HttpResponse::BadRequest().finish();
    }
    match super::public_collection::download(&pool, &cache, id, format).await {
        Ok(bytes) => HttpResponse::Ok()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .content_type(format.content_type())
            .insert_header((
                header::CONTENT_DISPOSITION,
                format!(
                    "attachment; filename=\"collection-{id}.{}\"",
                    format.file_extension()
                ),
            ))
            .body(bytes),
        Err(service::ExportError::AccessDenied | service::ExportError::NotFound(_)) => {
            HttpResponse::NotFound().finish()
        }
        Err(service::ExportError::BadRequest(_)) => HttpResponse::BadRequest().finish(),
        Err(service::ExportError::Busy) => HttpResponse::ServiceUnavailable().finish(),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

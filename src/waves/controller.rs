use actix_web::{get, web, HttpResponse};
use deadpool_postgres::Pool;

use crate::auth::Claims;

use super::dto::{WavesSearchQuery, WavesThreadsQuery};
use super::service;

#[utoipa::path(
    get,
    path = "/waves/search",
    tag = "waves",
    params(
        ("search" = String, Query, description = "Required nonblank search term"),
        ("from" = Option<String>, Query, description = "Inclusive start timestamp"),
        ("before" = Option<String>, Query, description = "Exclusive end timestamp"),
        ("category" = Option<String>, Query, description = "Return source counts and select discussions (including mail), mail only or wiki. Dictionary requests counts only."),
        ("threads" = Option<bool>, Query, description = "Group comments by thread and mail by subject when category is provided"),
        ("semantic" = Option<bool>, Query, description = "Include semantic candidates (default true)"),
        ("collection_id" = Option<i32>, Query, description = "Restrict results to comments in a collection"),
        ("page" = Option<i64>, Query, description = "Page number"),
        ("per_page" = Option<i64>, Query, description = "Items per page"),
        ("sort_by" = Option<String>, Query, description = "relevance (default for searches), title, time, reactions, replies"),
        ("sort_order" = Option<String>, Query, description = "Sort order: asc, desc"),
        ("source" = Option<String>, Query, description = "Filter: all, jbotcan, freeforums, comments, mail, wiki")
    ),
    responses(
        (status = 400, description = "Missing or blank search term"),
        (status = 200, description = "Hybrid search results (comments, mail, wiki)", body = crate::waves::dto::WavesSearchResponse),
        (status = 500, description = "Internal server error")
    ),
    summary = "Search discussions and wiki by relevance",
    description = "Hybrid lexical and semantic search across discussion comments, imported forums, mail archive, mirrored wiki, and native wiki. Matches both whole documents and paragraphs, fuses ranks and returns each document once. Falls back to lexical search when embeddings are unavailable. Use query `source` to restrict to jbotcan, freeforums, site comments, mail, or wiki."
)]
#[get("/search")]
pub async fn search_waves(
    pool: web::Data<Pool>,
    redis: web::Data<crate::middleware::cache::RedisCache>,
    query: web::Query<WavesSearchQuery>,
    claims: Option<Claims>,
) -> crate::error::AppResult<HttpResponse> {
    if query.search.trim().is_empty() {
        return Ok(HttpResponse::BadRequest().finish());
    }
    let results = super::relevance::search(&pool, &redis, &query, claims.map(|c| c.sub)).await?;
    Ok(HttpResponse::Ok()
        .insert_header(("Cache-Control", "private, no-store"))
        .json(results))
}

#[utoipa::path(
    get,
    path = "/waves/threads",
    tag = "waves",
    params(
        ("page" = Option<i64>, Query, description = "Page number"),
        ("per_page" = Option<i64>, Query, description = "Items per page"),
        ("sort_by" = Option<String>, Query, description = "Sort field"),
        ("sort_order" = Option<String>, Query, description = "Sort order: asc, desc"),
        ("source" = Option<String>, Query, description = "Filter: all, jbotcan, freeforums, comments, mail, wiki")
    ),
    responses(
        (status = 200, description = "Combined thread list (comments, mail and wiki)", body = crate::waves::dto::WavesThreadsResponse),
        (status = 500, description = "Internal server error")
    ),
    summary = "List waves threads",
    description = "Unified list of recent threads from discussion comments, mail archive and wiki (replaces the former GET /comments/threads). Use query `source` to filter: all, jbotcan, freeforums, comments, mail, wiki."
)]
#[get("/threads")]
pub async fn list_wave_threads(
    pool: web::Data<Pool>,
    query: web::Query<WavesThreadsQuery>,
) -> crate::error::AppResult<HttpResponse> {
    let results = service::list_wave_threads(&pool, query.into_inner()).await?;
    Ok(HttpResponse::Ok().json(results))
}

#[utoipa::path(
    get, path = "/waves/listing", tag = "waves",
    params(crate::waves::dto::ListingQuery),
    responses((status = 200, description = "Paged activity entities", body = crate::waves::dto::ListingResponse)),
    summary = "Browse posts, articles, definitions and archived mail"
)]
#[get("/listing")]
pub async fn activity_listing(
    pool: web::Data<Pool>,
    query: web::Query<super::dto::ListingQuery>,
    claims: Option<Claims>,
) -> crate::error::AppResult<HttpResponse> {
    if query
        .search
        .as_ref()
        .is_some_and(|s| s.chars().count() > 256)
    {
        return Ok(HttpResponse::BadRequest().finish());
    }
    let result = super::listing::list(&pool, query.into_inner(), claims.map(|c| c.sub)).await?;
    Ok(HttpResponse::Ok()
        .insert_header(("Cache-Control", "private, no-store"))
        .json(result))
}

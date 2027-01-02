use actix_web::http::header::{ContentDisposition, ContentType, DispositionType, CACHE_CONTROL};
use actix_web::{delete, get, post, put, web, HttpResponse, Responder};
use actix_web_grants::protect;
use chrono::Utc;
use deadpool_postgres::Pool;
use serde_json::json;

use super::dto::{ClientIdGroup, EntrySources, EntrySourcesQuery};
use super::{BulkImportRequest, SearchDefinitionsQuery, SemanticGraphQuery, UserVoteResponse};
use crate::auth::Claims;
use crate::middleware::image::ImageJson;
// Removed unused Permission import
use crate::jbovlaste::broadcast::Broadcaster;
use crate::jbovlaste::dto::{ListDefinitionsQuery, NonLojbanDefinitionsQuery};
use crate::jbovlaste::service::validate_image;
use crate::jbovlaste::{
    service, AddDefinitionRequest, AddValsiResponse, BulkImportParams, BulkVoteRequest,
    BulkVoteResponse, DefinitionDetail, DefinitionListResponse, DefinitionTranslation,
    ExportPairsQuery, GetImageDefinitionQuery, ImageUploadRequest, LinkDefinitionsRequest,
    RafsiOverlapHit, RafsiOverlapQuery, RafsiOverlapResponse, RecentChangesQuery,
    RecentChangesResponse, RenameDefinitionRequest, RenameDefinitionResponse, RenameWikiRequest,
    RenameWikiResponse, SearchDefinitionsParams, SemanticGraphParams, SemanticGraphResponse,
    UpdateDefinitionRequest, UpdateDefinitionResponse, ValsiDefinitionsQuery, ValsiDetail,
    ValsiTypeListResponse, VoteRequest, VoteResponse, WikiByDefinitionResponse,
};
use crate::middleware::cache::{
    generate_semantic_graph_cache_key, generate_semantic_graph_preview_cache_key, search_key,
    RedisCache,
};
use crate::middleware::cloudflare_cache::CloudflareCachePurger;
use camxes_rs::camxes::peg::grammar::Peg;
use std::collections::HashMap;
use std::sync::Arc;

use crate::jbovlaste::models::DefinitionResponse;
use crate::jbovlaste::service::DictionarySearchMode;

fn definition_list_from_response(
    response: DefinitionResponse,
    page: i64,
    per_page: i64,
) -> DefinitionListResponse {
    DefinitionListResponse {
        definitions: response.definitions,
        total: response.total,
        page,
        per_page,
        decomposition: response.decomposition,
        filtered_collection_items: response.filtered_collection_items,
        filtered_definitions: response.filtered_definitions,
    }
}

fn parse_search_languages(languages: &Option<String>) -> Option<Vec<i32>> {
    languages.as_ref().and_then(|langs| {
        let parsed: Result<Vec<i32>, _> = langs
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::parse::<i32>)
            .collect();
        parsed.ok()
    })
}

fn wants_filtered_and_global_groups(query: &SearchDefinitionsQuery) -> bool {
    if query.include_global_group != Some(true) {
        return false;
    }
    let has_authors = super::dto::parse_username_list(&query.username).is_some();
    let has_collections = query
        .collection_ids
        .as_deref()
        .map(|s| crate::collections::dto::parse_positive_id_list(s, 50))
        .is_some_and(|ids| !ids.is_empty());
    has_authors || has_collections || query.include_popular_collections == Some(true)
}

async fn collection_ids_for_filtered_search(
    pool: &Pool,
    redis: &RedisCache,
    query: &SearchDefinitionsQuery,
) -> Vec<i32> {
    let mut ids = query
        .collection_ids
        .as_deref()
        .map(|s| crate::collections::dto::parse_positive_id_list(s, 50))
        .unwrap_or_default();
    if query.include_popular_collections == Some(true) {
        match crate::collections::service::popular_learnt_collection_ids(pool, redis).await {
            Ok(popular) => {
                ids = crate::collections::service::merge_collection_ids(ids, popular);
            }
            Err(e) => log::warn!("Failed to load popular learnt collections: {e}"),
        }
    }
    ids
}

/// Dictionary searches only include public collection cards. Recheck the
/// returned cards on hits so a deletion or privacy change takes effect immediately.
async fn cached_dictionary(
    pool: &Pool,
    redis: &RedisCache,
    key: Option<&str>,
) -> Option<DefinitionResponse> {
    let response: DefinitionResponse = redis.search_get(key).await?;
    if !response.filtered_collection_items.is_empty() {
        let ids: Vec<_> = response
            .filtered_collection_items
            .iter()
            .map(|hit| hit.item_id)
            .collect();
        let collections: Vec<_> = response
            .filtered_collection_items
            .iter()
            .map(|hit| hit.collection_id)
            .collect();
        let visible: bool = pool.get().await.ok()?.query_one(
            "SELECT NOT EXISTS (
               SELECT FROM unnest($1::int[], $2::int[]) AS hit(item_id, collection_id)
               WHERE NOT EXISTS (
                 SELECT FROM collection_items i JOIN collections c USING (collection_id)
                 WHERE i.item_id = hit.item_id AND i.collection_id = hit.collection_id AND c.is_public
               )
             )", &[&ids, &collections]
        ).await.ok()?.try_get(0).ok()?;
        if !visible {
            return None;
        }
    }
    Some(response)
}

async fn dictionary_cache_key(
    pool: &Pool,
    redis: &RedisCache,
    query: &SearchDefinitionsQuery,
    namespace: &str,
) -> (Option<String>, Option<Vec<i32>>) {
    let ids = if wants_filtered_and_global_groups(query) {
        Some(collection_ids_for_filtered_search(pool, redis, query).await)
    } else {
        None
    };
    let key = search_key(namespace, (query, &ids));
    (key, ids)
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/semantic-search",
    params(
        ("query" = SearchDefinitionsQuery, Query, description = "Semantic search parameters")
    ),
    responses(
        (status = 200, description = "List of definitions sorted by semantic similarity", body = DefinitionListResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Semantic search definitions",
    description = "Search for definitions using semantic similarity. Returns paginated results sorted by cosine distance. \
                  With `include_global_group=true` and authors/collections filters, returns a filtered priority group \
                  plus an unscoped global `definitions` group (deduped)."
)]
#[get("/semantic-search")]
pub async fn semantic_search(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    query: web::Query<SearchDefinitionsQuery>,
    parsers: web::Data<Arc<HashMap<i32, Peg>>>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query
        .per_page
        .unwrap_or(20)
        .clamp(1, crate::pagination::MAX_PER_PAGE as _);

    let languages = parse_search_languages(&query.languages);

    if crate::utils::embeddings::embeddings_disabled() {
        return HttpResponse::ServiceUnavailable().json(json!({
            "error": "Semantic search is disabled (DISABLE_EMBEDDINGS is set). Use text search instead."
        }));
    }

    let processed_text = query.search.as_deref().unwrap_or("").trim().to_string();
    let definition_id = query.definition_id;

    if definition_id.is_none() && processed_text.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "error": "Provide either search text or definition_id for semantic search."
        }));
    }

    let (key, groups) = dictionary_cache_key(&pool, &redis_cache, &query, "semantic_search").await;
    if let Some(response) = cached_dictionary(&pool, &redis_cache, key.as_deref()).await {
        return HttpResponse::Ok().json(definition_list_from_response(response, page, per_page));
    }
    let ttl = groups.is_some().then(|| std::time::Duration::from_secs(60));

    // Prefer stored embedding when definition_id is set; otherwise embed the search text.
    let (embedding, search_term, exclude_definition_id) = if let Some(def_id) = definition_id {
        match service::embedding_for_definition(&pool, def_id).await {
            Ok(Some(emb)) => (emb, String::new(), Some(def_id)),
            Ok(None) => {
                return HttpResponse::NotFound().json(json!({
                    "error": format!(
                        "Definition {} not found or has no embedding yet.",
                        def_id
                    )
                }));
            }
            Err(e) => {
                return HttpResponse::InternalServerError().json(json!({
                    "error": format!("Failed to load definition embedding: {}", e.detail())
                }));
            }
        }
    } else {
        match crate::utils::embeddings::get_embedding(&processed_text).await {
            Ok(emb) => (emb, processed_text, None),
            Err(e) => {
                return HttpResponse::InternalServerError().json(json!({
                    "error": format!("Failed to generate embedding: {}", e)
                }));
            }
        }
    };

    let params = SearchDefinitionsParams {
        page,
        per_page,
        search_term: search_term.clone(),
        include_comments: false,
        sort_by: "similarity".to_string(),
        sort_order: "asc".to_string(),
        languages: languages.clone(),
        selmaho: query.selmaho.clone(),
        usernames: super::dto::parse_username_list(&query.username),
        exclude_usernames: super::dto::parse_username_list(&query.exclude_usernames),
        word_type: super::dto::parse_word_type_list(&query.word_type),
        source_langid: query.source_langid,
        search_in_phrases: query.search_in_phrases,
        include_total_count: true,
        exclude_definition_id,
    };

    let result = if let Some(collection_ids) = groups {
        service::search_with_filtered_and_global_groups(
            &pool,
            params,
            collection_ids,
            DictionarySearchMode::Semantic { embedding },
            Some(&parsers),
            query.expand_collection_item,
        )
        .await
    } else {
        service::semantic_search(&pool, params, embedding, Some(&parsers)).await
    };

    match result {
        Ok(response) => {
            redis_cache.search_put(key.as_deref(), &response, ttl).await;
            HttpResponse::Ok().json(definition_list_from_response(response, page, per_page))
        }
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/semantic-graph",
    params(
        ("query" = SemanticGraphQuery, Query, description = "Anchor search text, filters, and graph limits")
    ),
    responses(
        (status = 200, description = "Nodes and pairwise similarity edges", body = SemanticGraphResponse),
        (status = 400, description = "Missing or invalid parameters"),
        (status = 503, description = "Embeddings disabled"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Semantic similarity graph",
    description = "With `preview=true` and no `focus`, returns a stratified sample (top definitions per word type by vote) and k-NN edges without a query embedding. With `focus` set to a valsi, returns up to N definitions closest to that word's stored embedding (viewport zoom neighborhood). Otherwise returns up to N definitions closest to the query embedding (with filters), plus k-NN edges. Does not expose raw vectors."
)]
#[get("/semantic-graph")]
pub async fn semantic_graph(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    query: web::Query<SemanticGraphQuery>,
) -> impl Responder {
    let languages = query.languages.as_ref().and_then(|langs| {
        let parsed: Result<Vec<i32>, _> = langs
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::parse::<i32>)
            .collect();
        parsed.ok()
    });

    let is_preview = query.preview == Some(true);
    let focus_word = query
        .focus
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    // Focus neighborhood and search-anchored graphs need embeddings; stratified preview does not.
    if (focus_word.is_some() || !is_preview) && crate::utils::embeddings::embeddings_disabled() {
        return HttpResponse::ServiceUnavailable().json(json!({
            "error": "Semantic graph is disabled (DISABLE_EMBEDDINGS is set)."
        }));
    }

    let processed_text = query.search.as_deref().unwrap_or("").trim().to_string();
    if focus_word.is_none() && !is_preview && processed_text.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "error": "Query parameter `search` is required unless `preview=true` or `focus` is set."
        }));
    }

    let limit = query
        .limit
        .unwrap_or(80)
        .clamp(1, service::SEMANTIC_GRAPH_MAX_LIMIT);
    let k_neighbors = query.k_neighbors.unwrap_or(6).clamp(1, 30) as usize;
    let min_similarity = query.min_similarity.unwrap_or(0.15_f32);
    let min_vote = query.min_vote.unwrap_or(1);

    let params = SemanticGraphParams {
        search_term: processed_text.clone(),
        languages: languages.clone(),
        selmaho: query.selmaho.clone(),
        usernames: super::dto::parse_username_list(&query.username),
        exclude_usernames: super::dto::parse_username_list(&query.exclude_usernames),
        word_type: super::dto::parse_word_type_list(&query.word_type),
        source_langid: query.source_langid,
        search_in_phrases: query.search_in_phrases,
        min_vote,
        limit,
        k_neighbors,
        min_similarity,
    };

    // Zoom LOD: neighborhood of the valsi currently under the viewport center.
    if let Some(focus) = focus_word {
        let prefer = languages.as_deref();
        let embedding = match service::semantic_graph_valsi_embedding(
            pool.get_ref(),
            &focus,
            prefer,
        )
        .await
        {
            Ok(Some(emb)) => emb,
            Ok(None) => {
                return HttpResponse::BadRequest().json(json!({
                    "error": format!(
                        "No definition embedding found for focus valsi `{focus}`. Pick another node near the viewport center."
                    )
                }));
            }
            Err(e) => {
                return HttpResponse::InternalServerError().json(json!({
                    "error": format!("Failed to resolve focus embedding: {}", e.detail())
                }));
            }
        };

        let mut params_focus = params;
        // Rank the focused valsi first in the result set (exact-match boost in SQL).
        params_focus.search_term = focus;

        let cache_key = generate_semantic_graph_cache_key(&query);
        let pool_fetch = pool.clone();
        let embedding_fetch = embedding.clone();
        return match redis_cache
            .get_or_set(
                &cache_key,
                || async move {
                    service::semantic_graph(&pool_fetch, params_focus, embedding_fetch).await
                },
                None,
            )
            .await
        {
            Ok(response) => HttpResponse::Ok().json(response),
            Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
        };
    }

    if is_preview {
        let cache_key = generate_semantic_graph_preview_cache_key(&query);
        let pool_fetch = pool.clone();
        let params_fetch = params.clone();
        return match redis_cache
            .get_or_set(
                &cache_key,
                || async move { service::semantic_graph_preview(&pool_fetch, params_fetch).await },
                None,
            )
            .await
        {
            Ok(response) => HttpResponse::Ok().json(response),
            Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
        };
    }

    let cache_key = generate_semantic_graph_cache_key(&query);

    let anchor_from_english_valsi = query.semantic == Some(false);
    let embedding = if anchor_from_english_valsi {
        match service::semantic_graph_anchor_embedding_english_valsi(
            pool.get_ref(),
            &processed_text,
        )
        .await
        {
            Ok(Some(emb)) => emb,
            Ok(None) => {
                return HttpResponse::BadRequest().json(json!({
                    "error": "No English definition embedding found for that valsi. Check the spelling, or turn on \"By meaning\" to anchor on query text instead."
                }));
            }
            Err(e) => {
                return HttpResponse::InternalServerError().json(json!({
                    "error": format!("Failed to resolve valsi embedding: {}", e.detail())
                }));
            }
        }
    } else {
        match crate::utils::embeddings::get_embedding(&processed_text).await {
            Ok(emb) => emb,
            Err(e) => {
                return HttpResponse::InternalServerError().json(json!({
                    "error": format!("Failed to generate embedding: {}", e)
                }));
            }
        }
    };

    let pool_fetch = pool.clone();
    let params_fetch = params.clone();
    let embedding_fetch = embedding.clone();

    match redis_cache
        .get_or_set(
            &cache_key,
            || async move {
                service::semantic_graph(&pool_fetch, params_fetch, embedding_fetch).await
            },
            None,
        )
        .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/definitions/list",
    params(
        ("query" = ListDefinitionsQuery, Query, description = "Listing and filtering parameters")
    ),
    responses(
        (status = 200, description = "List of definitions", body = DefinitionListResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "List all definitions",
    description = "Retrieves a paginated list of all definitions with filtering and sorting options."
)]
#[get("/definitions/list")]
pub async fn list_definitions(
    pool: web::Data<Pool>,
    query: web::Query<ListDefinitionsQuery>,
    claims: Option<Claims>,
) -> impl Responder {
    match service::list_definitions(&pool, &query, claims.map(|c| c.sub)).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/non-lojban-definitions",
    params(
        ("page" = Option<i64>, Query, description = "Page number"),
        ("per_page" = Option<i64>, Query, description = "Items per page"),
        ("search" = Option<String>, Query, description = "Search term for word or definition"),
        ("sort_by" = Option<String>, Query, description = "Sort field (word, time, score)"),
        ("sort_order" = Option<String>, Query, description = "Sort order (asc/desc)"),
        ("languages" = Option<String>, Query, description = "Comma-separated list of definition language IDs"),
        ("username" = Option<String>, Query, description = "Comma-separated definition author usernames; when set, only those authors are included"),
        ("exclude_usernames" = Option<String>, Query, description = "Comma-separated usernames whose definitions should be excluded"),
        ("source_langid" = Option<i32>, Query, description = "Filter by valsi source language ID")
    ),
    responses(
        (status = 200, description = "List of non-Lojban definitions", body = DefinitionListResponse),
        (status = 500, description = "Internal server error")
    ),
    summary = "List non-Lojban definitions",
    description = "Retrieves definitions whose associated valsi are not Lojban (source_langid != 1). Supports pagination and filtering by source language ID."
)]
#[get("/non-lojban-definitions")]
pub async fn list_non_lojban_definitions(
    pool: web::Data<Pool>,
    query: web::Query<NonLojbanDefinitionsQuery>,
) -> impl Responder {
    match service::list_non_lojban_definitions(&pool, query.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/definitions",
    params(
        ("query" = SearchDefinitionsQuery, Query, description = "Search and pagination parameters")
    ),
    responses(
        (status = 200, description = "List of definitions", body = DefinitionListResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Search definitions",
    description = "Search for definitions across the dictionary with filtering and sorting options. \
                  Returns paginated results including definition details, scores, and optional comment counts. \
                  With `include_global_group=true` and authors/collections filters, returns a filtered priority group \
                  plus an unscoped global `definitions` group (deduped)."
)]
#[get("/definitions")]
pub async fn search_definitions(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    query: web::Query<SearchDefinitionsQuery>,
    claims: Option<Claims>,
    parsers: web::Data<Arc<HashMap<i32, Peg>>>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query
        .per_page
        .unwrap_or(20)
        .clamp(1, crate::pagination::MAX_PER_PAGE as _);
    let search_term = query.search.as_deref().unwrap_or("").trim();
    let include_comments = query.include_comments.unwrap_or(false);

    // Use fast search if explicitly requested via 'fast' parameter, or for non-logged-in users
    let use_fast_search = query.fast.unwrap_or(false) || claims.is_none();
    let (key, groups) = dictionary_cache_key(
        &pool,
        &redis_cache,
        &query,
        if use_fast_search {
            "fast_search"
        } else {
            "search"
        },
    )
    .await;
    if let Some(response) = cached_dictionary(&pool, &redis_cache, key.as_deref()).await {
        return HttpResponse::Ok().json(definition_list_from_response(response, page, per_page));
    }
    let ttl = groups.is_some().then(|| std::time::Duration::from_secs(60));

    let (sort_by, sort_order) = match (query.sort_by.as_deref(), query.sort_order.as_deref()) {
        (Some(sort), Some(order)) => (sort.to_string(), order.to_string()),
        (Some(sort), None) => (sort.to_string(), "asc".to_string()),
        _ => ("word".to_string(), "asc".to_string()),
    };

    let languages = parse_search_languages(&query.languages);

    let params = SearchDefinitionsParams {
        page,
        per_page,
        search_term: search_term.to_string(),
        include_comments,
        sort_by,
        sort_order,
        languages,
        selmaho: query.selmaho.clone(),
        usernames: super::dto::parse_username_list(&query.username),
        exclude_usernames: super::dto::parse_username_list(&query.exclude_usernames),
        word_type: super::dto::parse_word_type_list(&query.word_type),
        source_langid: query.source_langid,
        search_in_phrases: query.search_in_phrases,
        include_total_count: true,
        exclude_definition_id: None,
    };

    let mode = if use_fast_search {
        DictionarySearchMode::Fast
    } else {
        DictionarySearchMode::Keyword
    };

    let result = if let Some(collection_ids) = groups {
        service::search_with_filtered_and_global_groups(
            &pool,
            params,
            collection_ids,
            mode,
            Some(&parsers),
            query.expand_collection_item,
        )
        .await
    } else if use_fast_search {
        service::fast_search_definitions(&pool, params, Some(&parsers)).await
    } else {
        service::search_definitions(&pool, params, Some(&parsers)).await
    };

    match result {
        Ok(response) => {
            redis_cache.search_put(key.as_deref(), &response, ttl).await;
            HttpResponse::Ok().json(definition_list_from_response(response, page, per_page))
        }
        Err(e) => match &e {
            crate::error::AppError::BadRequest(message) => {
                HttpResponse::BadRequest().json(json!({"error": message}))
            }
            _ => HttpResponse::InternalServerError().body(format!("Error: {}", e)),
        },
    }
}

#[utoipa::path(
    get, tag = "jbovlaste", path = "/jbovlaste/entry-sources",
    params(EntrySourcesQuery),
    responses((status = 200, body = EntrySources, description = "Available source languages and selected entry"),
              (status = 404, description = "No matching entry"))
)]
#[get("/entry-sources")]
pub async fn entry_sources(
    pool: web::Data<Pool>,
    query: web::Query<EntrySourcesQuery>,
) -> impl Responder {
    match service::resolve_entry(&pool, &query, false).await {
        Ok(Some(entries)) => HttpResponse::Ok().json(entries),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => HttpResponse::from_error(e),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/valsi/{id_or_word}",
    summary = "Get valsi details",
    description = "Retrieves detailed information about a specific valsi entry, including its definitions, \
                  etymologies, and metadata. Returns a 404 if the valsi is not found.",
    params(
        ("id_or_word" = String, Path, description = "Valsi ID or word"),
        ("source_langid" = Option<i32>, Query, description = "Source language. Unscoped spellings default to Lojban."),
        ("highlight_definition_id" = Option<i32>, Query, description = "Definition identifying the entry for this spelling."),
    ),
    responses(
        (status = 200, description = "Valsi details", body = ValsiDetail),
        (status = 404, description = "Valsi not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
#[get("/valsi/{id_or_word}")]
pub async fn get_entry_details(
    pool: web::Data<Pool>,
    id_or_word: web::Path<String>,
    query: web::Query<ValsiDefinitionsQuery>,
    parsers: web::Data<Arc<HashMap<i32, Peg>>>,
) -> impl Responder {
    match service::get_entry_details(&pool, &query.lookup(&id_or_word), Some(&parsers)).await {
        Ok(valsi_detail) => HttpResponse::Ok().json(json!({
            "valsi": valsi_detail
        })),
        Err(e) => HttpResponse::from_error(e),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/valsi/{id_or_word}/sound",
    params(
        ("id_or_word" = String, Path, description = "Valsi ID or word"),
        ("source_langid" = Option<i32>, Query, description = "Source language. Unscoped spellings default to Lojban."),
        ("highlight_definition_id" = Option<i32>, Query, description = "Definition identifying the entry for this spelling."),
    ),
    responses(
        (status = 200, description = "Sound data", content_type = "audio/*"),
        (status = 404, description = "Valsi or sound not found"),
        (status = 500, description = "Internal server error")
    ),
    summary = "Get valsi sound",
    description = "Returns the audio for a valsi if stored in the database. No auth required."
)]
#[get("/valsi/{id_or_word}/sound")]
pub async fn get_valsi_sound(
    pool: web::Data<Pool>,
    id_or_word: web::Path<String>,
    query: web::Query<ValsiDefinitionsQuery>,
    parsers: web::Data<Arc<HashMap<i32, Peg>>>,
) -> impl Responder {
    let valsi_detail =
        match service::get_entry_details(&pool, &query.lookup(&id_or_word), Some(&parsers)).await {
            Ok(d) => d,
            Err(_) => return HttpResponse::NotFound().finish(),
        };
    match service::get_valsi_sound(&pool, valsi_detail.valsiid).await {
        Ok(Some((sound_data, mime_type))) => {
            let cd = ContentDisposition {
                disposition: DispositionType::Inline,
                parameters: vec![],
            };
            HttpResponse::Ok()
                .content_type(mime_type)
                .insert_header(cd)
                .body(sound_data)
        }
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/valsi/{id_or_word}/definitions",
    params(
        ("id_or_word" = String, Path, description = "Valsi ID or word"),
        ("source_langid" = Option<i32>, Query, description = "Source language. Unscoped spellings default to Lojban."),
        ("highlight_definition_id" = Option<i32>, Query, description = "Definition identifying the entry for this spelling."),
        ("langid" = Option<i32>, Query, description = "Preferred language ID"),
        ("username" = Option<String>, Query, description = "Preferred username")
    ),
    responses(
        (status = 200, description = "List of definitions", body = Vec<DefinitionDetail>),
        (status = 404, description = "Valsi not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Get definitions for valsi",
    description = "Retrieve all definitions for a specific dictionary entry, ordered by preferred \
                  language and username if specified. Each definition includes full details, scores, \
                  and keyword mappings."
)]
#[get("/valsi/{id_or_word}/definitions")]
pub async fn get_definitions_by_entry(
    pool: web::Data<Pool>,
    id_or_word: web::Path<String>,
    query: web::Query<ValsiDefinitionsQuery>,
    claims: Option<Claims>,
) -> impl Responder {
    let is_authenticated = claims.is_some();
    match service::get_definitions_by_entry(
        &pool,
        &query.lookup(&id_or_word),
        claims.map(|c| c.sub),
        query.langid,
        query.username.clone(),
    )
    .await
    {
        Ok(definitions) => {
            if definitions.is_empty() {
                let mut response = HttpResponse::NotFound();
                if is_authenticated {
                    response.insert_header((CACHE_CONTROL, "private, no-store, max-age=0"));
                }
                response.body("Valsi not found")
            } else {
                let mut response = HttpResponse::Ok();
                if is_authenticated {
                    response.insert_header((CACHE_CONTROL, "private, no-store, max-age=0"));
                }
                response.json(definitions)
            }
        }
        Err(e) => {
            let mut response = HttpResponse::InternalServerError();
            if is_authenticated {
                response.insert_header((CACHE_CONTROL, "private, no-store, max-age=0"));
            }
            response.body(format!("Database error: {}", e.detail()))
        }
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/valsi/{word}/wiki",
    params(
        ("word" = String, Path, description = "Valsi word"),
    ),
    responses(
        (status = 200, description = "Native wiki definition", body = DefinitionDetail),
        (status = 404, description = "Wiki page not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Get native wiki page for valsi",
    description = "Returns the native wiki definition for a valsi of type 'wiki' if it exists."
)]
#[get("/valsi/{word}/wiki")]
pub async fn get_wiki_by_word(
    pool: web::Data<Pool>,
    word: web::Path<String>,
    claims: Option<Claims>,
) -> impl Responder {
    let word = word.into_inner();
    match service::get_wiki_by_word(&pool, &word, claims.map(|c| c.sub)).await {
        Ok(Some(definition)) => HttpResponse::Ok().json(definition),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            HttpResponse::InternalServerError().body(format!("Database error: {}", e.detail()))
        }
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/valsi/wiki/by-definition/{id}",
    tag = "jbovlaste",
    params(
        ("id" = i32, Path, description = "Definition ID of the wiki page")
    ),
    responses(
        (status = 200, description = "Current wiki title for definition id", body = WikiByDefinitionResponse),
        (status = 404, description = "Wiki page not found"),
        (status = 500, description = "Internal server error")
    ),
    summary = "Resolve native wiki page by definition id",
    description = "Stable bookmark lookup: returns the current title (and redirect flags) for a wiki definition id."
)]
#[get("/valsi/wiki/by-definition/{id}")]
pub async fn get_wiki_by_definition_id(
    pool: web::Data<Pool>,
    id: web::Path<i32>,
) -> impl Responder {
    match service::get_wiki_by_definition_id(&pool, id.into_inner()).await {
        Ok(Some(page)) => HttpResponse::Ok().json(page),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            HttpResponse::InternalServerError().body(format!("Database error: {}", e.detail()))
        }
    }
}

#[utoipa::path(
    post,
    path = "/jbovlaste/valsi/{id}/wiki/rename",
    tag = "jbovlaste",
    params(
        ("id" = i32, Path, description = "Definition ID of the wiki page to rename")
    ),
    request_body = RenameWikiRequest,
    responses(
        (status = 200, description = "Wiki page renamed", body = RenameWikiResponse),
        (status = 400, description = "Invalid request or title collision"),
        (status = 403, description = "Insufficient permissions"),
        (status = 404, description = "Wiki page not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Rename native wiki page",
    description = "Renames a typeid-16 wiki valsi and leaves a soft-redirect stub at the old title."
)]
#[post("/valsi/{id}/wiki/rename")]
#[protect(any("edit_definition"))]
pub async fn rename_wiki_page(
    pool: web::Data<Pool>,
    claims: Claims,
    redis_cache: web::Data<RedisCache>,
    id: web::Path<i32>,
    request: web::Json<RenameWikiRequest>,
) -> impl Responder {
    let definition_id = id.into_inner();
    match service::rename_wiki_page(&pool, &claims, definition_id, &request, &redis_cache).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            let msg = e.detail();
            if msg.contains("not found") {
                HttpResponse::NotFound().json(RenameWikiResponse {
                    success: false,
                    old_word: String::new(),
                    new_word: request.new_word.clone(),
                    definition_id,
                    redirect_stub_definition_id: None,
                    error: Some(msg),
                })
            } else if msg.contains("permission") {
                HttpResponse::Forbidden().json(RenameWikiResponse {
                    success: false,
                    old_word: String::new(),
                    new_word: request.new_word.clone(),
                    definition_id,
                    redirect_stub_definition_id: None,
                    error: Some(msg),
                })
            } else {
                HttpResponse::BadRequest().json(RenameWikiResponse {
                    success: false,
                    old_word: String::new(),
                    new_word: request.new_word.clone(),
                    definition_id,
                    redirect_stub_definition_id: None,
                    error: Some(msg),
                })
            }
        }
    }
}

#[utoipa::path(
    post,
    path = "/jbovlaste/valsi/{id}/rename",
    tag = "jbovlaste",
    params(
        ("id" = i32, Path, description = "Definition ID whose headword should be reattached")
    ),
    request_body = RenameDefinitionRequest,
    responses(
        (status = 200, description = "Definition reattached to another valsi", body = RenameDefinitionResponse),
        (status = 400, description = "Invalid request"),
        (status = 403, description = "Only the author may change the word"),
        (status = 404, description = "Definition not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Reattach definition to another valsi",
    description = "Author-only: get-or-create a valsi for the new word and move this definition (and definition-scoped dependents) onto it. Does not UPDATE valsi.word. Wiki pages are rejected."
)]
#[post("/valsi/{id}/rename")]
#[protect(any("edit_definition"))]
pub async fn rename_definition_valsi(
    pool: web::Data<Pool>,
    claims: Claims,
    parsers: web::Data<Arc<HashMap<i32, Peg>>>,
    redis_cache: web::Data<RedisCache>,
    id: web::Path<i32>,
    request: web::Json<RenameDefinitionRequest>,
) -> impl Responder {
    let definition_id = id.into_inner();
    match service::rename_definition_valsi(
        &pool,
        &claims,
        parsers.get_ref().clone(),
        definition_id,
        &request,
        &redis_cache,
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            let msg = e.detail();
            let body = RenameDefinitionResponse {
                success: false,
                old_word: String::new(),
                new_word: request.new_word.clone(),
                definition_id,
                old_valsiid: 0,
                new_valsiid: 0,
                old_valsi_deleted: false,
                error: Some(msg.clone()),
            };
            if msg.contains("not found") {
                HttpResponse::NotFound().json(body)
            } else if msg.contains("author")
                || msg.to_lowercase().contains("wiki")
                || msg.contains("permission")
            {
                HttpResponse::Forbidden().json(body)
            } else {
                HttpResponse::BadRequest().json(body)
            }
        }
    }
}

#[utoipa::path(
    post,
    tag = "jbovlaste",
    path = "/jbovlaste/valsi",
    summary = "Add new definition",
    description = "Creates a new definition. The word type is automatically \
                  determined based on Lojban morphology rules. Includes validation of the word structure.",
    request_body = AddDefinitionRequest,
    responses(
        (status = 200, description = "Valsi added successfully", body = AddValsiResponse),
        (status = 400, description = "Invalid request"),
        (status = 403, description = "Insufficient permissions"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
#[post("/valsi")]
#[protect(any("create_definition"))]
pub async fn add_definition(
    pool: web::Data<Pool>,
    claims: Claims,
    parsers: web::Data<Arc<HashMap<i32, Peg>>>,
    redis_cache: web::Data<RedisCache>,
    request: ImageJson<AddDefinitionRequest>,
) -> impl Responder {
    if let Some(image) = &request.image {
        if let Err(e) = validate_image(image) {
            return HttpResponse::BadRequest().json(AddValsiResponse {
                success: false,
                word_type: String::new(),
                definition_id: 0,
                error: Some(e),
                warning: None,
            });
        }
    }
    // Pass the parser map to the service
    match service::add_definition(
        &pool,
        &claims,
        parsers.get_ref().clone(),
        &request,
        &redis_cache,
        true,
    )
    .await
    {
        Ok((word_type, definition_id, warning)) => HttpResponse::Ok().json(AddValsiResponse {
            success: true,
            word_type,
            definition_id,
            error: None,
            warning,
        }),
        Err(e) => {
            let msg = error_chain(&e);
            log::error!("Failed to add definition: {}", msg);
            if msg.contains(service::PLACE_SPAN_REQUIRED_ERROR)
                || msg.contains("Invalid LaTeX/MathJax")
            {
                HttpResponse::BadRequest().json(AddValsiResponse {
                    success: false,
                    word_type: String::new(),
                    definition_id: 0,
                    error: Some(msg),
                    warning: None,
                })
            } else if msg.contains("Conflict:") {
                HttpResponse::Conflict().json(AddValsiResponse {
                    success: false,
                    word_type: String::new(),
                    definition_id: 0,
                    error: Some(msg),
                    warning: None,
                })
            } else {
                HttpResponse::InternalServerError().json(AddValsiResponse {
                    success: false,
                    word_type: String::new(),
                    definition_id: 0,
                    error: Some(msg),
                    warning: None,
                })
            }
        }
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/definition/{id}",
    summary = "Get definition details",
    params(("id" = i32, Path, description = "Definition ID in any source language")),
    responses(
        (status = 200, description = "Definition details", body = DefinitionDetail),
        (status = 404, description = "Definition not found"),
        (status = 500, description = "Internal server error")
    )
)]
#[get("/definition/{id}")]
pub async fn get_definition(
    pool: web::Data<Pool>,
    id: web::Path<i32>,
    claims: Option<Claims>,
) -> impl Responder {
    let definition_id = id.into_inner();

    match service::get_definition(&pool, definition_id, claims.map(|c| c.sub)).await {
        Ok(Some(definition)) => HttpResponse::Ok().json(definition),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            HttpResponse::InternalServerError().body(format!("Database error: {}", e.detail()))
        }
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/rafsi_overlap",
    summary = "Check rafsi overlap with another valsi",
    description = "Returns a soft warning hit when another valsi already uses one of the given rafsi. \
                  Same-valsi reuse (including other definitions of the same word) is not reported.",
    params(
        ("rafsi" = String, Query, description = "Space-separated rafsi to check"),
        ("word" = Option<String>, Query, description = "Current entry word; same-valsi overlaps ignored"),
        ("valsi_id" = Option<i32>, Query, description = "Current valsi id when known")
    ),
    responses(
        (status = 200, description = "Overlap check result", body = RafsiOverlapResponse),
        (status = 500, description = "Internal server error")
    )
)]
#[get("/rafsi_overlap")]
pub async fn check_rafsi_overlap(
    pool: web::Data<Pool>,
    query: web::Query<RafsiOverlapQuery>,
) -> impl Responder {
    match service::check_rafsi_overlap(&pool, &query.rafsi, query.word.as_deref(), query.valsi_id)
        .await
    {
        Ok(Some((word, word_type, rafsi_source))) => {
            HttpResponse::Ok().json(RafsiOverlapResponse {
                overlap: Some(RafsiOverlapHit {
                    word,
                    word_type,
                    rafsi_source,
                }),
            })
        }
        Ok(None) => HttpResponse::Ok().json(RafsiOverlapResponse { overlap: None }),
        Err(e) => {
            HttpResponse::InternalServerError().body(format!("Database error: {}", e.detail()))
        }
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/definition_image/{definition_id}/image",
    tag = "jbovlaste",
    params(
        ("definition_id" = i32, Path, description = "Definition ID"),
        ("image_id" = Option<i32>, Query, description = "Optional image ID")
    ),
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "Image data", content_type = "image/*"),
        (status = 404, description = "Image not found"),
        (status = 500, description = "Internal server error")
    )
)]
#[get("/definition_image/{definition_id}/image")]
pub async fn get_definition_image(
    pool: web::Data<Pool>,
    definition_id: web::Path<i32>,
    query: web::Query<GetImageDefinitionQuery>,
) -> impl Responder {
    match service::get_definition_image(&pool, definition_id.into_inner(), query.into_inner()).await
    {
        Ok(Some((image_data, mime_type))) => {
            let cd = ContentDisposition {
                disposition: DispositionType::Inline,
                parameters: vec![], // Add parameters if needed
            };

            HttpResponse::Ok()
                .content_type(mime_type)
                .insert_header(cd)
                .body(image_data)
        }
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[utoipa::path(
    put,
    tag = "jbovlaste",
    path = "/jbovlaste/valsi/{id}",
    summary = "Update definition",
    description = "Updates an existing definition with new content. Includes validation of any MathJax/LaTeX \
                  content and maintains version history of the changes.",
    params(
        ("id" = i32, Path, description = "Definition ID")
    ),
    request_body = UpdateDefinitionRequest,
    responses(
        (status = 200, description = "Definition updated successfully", body = UpdateDefinitionResponse),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
#[put("/valsi/{id}")]
#[protect(any("edit_definition"))]
pub async fn update_definition(
    pool: web::Data<Pool>,
    cloudflare_cache: web::Data<CloudflareCachePurger>,
    claims: Claims,
    redis_cache: web::Data<RedisCache>,
    req: ImageJson<UpdateDefinitionRequest>,
    id: web::Path<i32>,
) -> impl Responder {
    let definition_id = id.into_inner();
    let cache_target = service::definition_cache_target(&pool, definition_id).await;

    if let Some(image) = &req.image {
        if let Err(e) = validate_image(image) {
            return HttpResponse::BadRequest().json(UpdateDefinitionResponse {
                success: false,
                error: Some(e),
                warning: None,
            });
        }
    }

    match service::update_definition(&pool, definition_id, claims.sub, &req, &redis_cache).await {
        Ok(warning) => {
            cloudflare_cache
                .purge_definition(
                    definition_id,
                    cache_target.as_ref().map(|(id, _)| *id),
                    cache_target.as_ref().map(|(_, word)| word.as_str()),
                )
                .await;
            HttpResponse::Ok().json(UpdateDefinitionResponse {
                success: true,
                error: None,
                warning,
            })
        }
        Err(e) => {
            let msg = e.detail();
            if msg.contains("Conflict:") {
                HttpResponse::Conflict().json(UpdateDefinitionResponse {
                    success: false,
                    error: Some(msg),
                    warning: None,
                })
            } else if msg.contains("don't have permission") {
                HttpResponse::Forbidden().json(UpdateDefinitionResponse {
                    success: false,
                    error: Some(msg),
                    warning: None,
                })
            } else if msg.contains("Invalid target language")
                || msg.contains(service::PLACE_SPAN_REQUIRED_ERROR)
                || msg.contains("Invalid LaTeX/MathJax")
            {
                HttpResponse::BadRequest().json(UpdateDefinitionResponse {
                    success: false,
                    error: Some(msg),
                    warning: None,
                })
            } else {
                HttpResponse::InternalServerError().json(UpdateDefinitionResponse {
                    success: false,
                    error: Some(format!("Failed to update definition: {}", msg)),
                    warning: None,
                })
            }
        }
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/vote/{definition_id}",
    tag = "jbovlaste",
    params(
        ("definition_id" = i32, Path, description = "Definition ID")
    ),
    responses(
        (status = 200, description = "User's current vote", body = UserVoteResponse),
        (status = 401, description = "Not authenticated"),
        (status = 404, description = "Definition not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Get user's vote",
    description = "Retrieve the current user's vote (upvote/downvote) for a specific definition. \
                  Returns null if the user hasn't voted."

)]
#[get("/vote/{definition_id}")]
pub async fn get_vote(
    pool: web::Data<Pool>,
    definition_id: web::Path<i32>,
    claims: Claims,
) -> impl Responder {
    match service::get_user_vote(&pool, claims.sub, definition_id.into_inner()).await {
        Ok(vote) => HttpResponse::Ok().json(json!({
            "vote": vote,
        })),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to get vote: {}", e.detail())
        })),
    }
}

#[utoipa::path(
    post,
    tag = "jbovlaste",
    path = "/jbovlaste/vote",
    summary = "Vote on definition",
    description = "Records a user's vote (upvote or downvote) for a specific definition. Each user can only \
                  have one active vote per definition, and voting affects the definition's overall score.",
    request_body = VoteRequest,
    responses(
        (status = 200, description = "Vote recorded successfully", body = VoteResponse),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
#[post("/vote")]
#[protect("vote_definition")]
pub async fn update_vote(
    pool: web::Data<Pool>,
    claims: Claims,
    redis_cache: web::Data<RedisCache>,
    req: web::Json<VoteRequest>,
) -> impl Responder {
    match service::update_vote(
        &pool,
        &redis_cache,
        claims.sub,
        req.definition_id,
        req.downvote.unwrap_or(false),
    )
    .await
    {
        Ok((success, message, word, score)) => HttpResponse::Ok().json(VoteResponse {
            success,
            message,
            word,
            score,
        }),
        Err(e) => {
            // Determine error type and return appropriate response
            match e.detail() {
                e if e.contains("Invalid definition ID") => {
                    HttpResponse::BadRequest().json(VoteResponse {
                        success: false,
                        message: format!("Invalid definition ID: {}", e),
                        word: None,
                        score: None,
                    })
                }
                _ => HttpResponse::InternalServerError().json(VoteResponse {
                    success: false,
                    message: format!("Server error: {}", e.detail()),
                    word: None,
                    score: None,
                }),
            }
        }
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/changes",
    tag = "jbovlaste",
    summary = "Get recent changes to the dictionary",
    description = "Retrieves a list of recent changes to the dictionary, including modifications to definitions, \
                  comments, valsi entries, mirrored mw.lojban.org wiki articles, and newly created free waves. Uses cursor-based pagination (no time window). \
                  Excludes automated changes made by the system account.",
    params(
        ("limit" = Option<i64>, Query, description = "Page size (default 20)"),
        ("types" = Option<String>, Query, description = "Comma-separated types: comment,definition,valsi,message,wiki,free_wave; news selects wiki and free_wave"),
        ("after" = Option<String>, Query, description = "Opaque cursor for next page"),
        ("view" = Option<String>, Query, description = "feed enables the unified community feed"),
        ("source" = Option<String>, Query, description = "Feed sources: all, native, imported"),
        ("home" = Option<bool>, Query, description = "When true, exclude new valsi (entry) changes. Used by the home page.")
    ),
    responses(
        (status = 200, description = "Recent changes retrieved successfully", body = RecentChangesResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
#[get("/changes")]
pub async fn get_recent_changes(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    query: web::Query<RecentChangesQuery>,
    claims: Option<Claims>,
) -> impl Responder {
    let limit = query.limit;
    let types = query.types.clone();
    let after = query.after.clone();
    let home = query.home.unwrap_or(false);
    let feed = query.view.as_deref() == Some("feed");
    let source = query.source.as_deref().unwrap_or("all");
    if feed && !matches!(source, "all" | "native" | "imported") {
        return HttpResponse::BadRequest().json(json!({"error": "Invalid feed source"}));
    }
    if feed
        && after
            .as_deref()
            .is_some_and(|cursor| !service::is_valid_feed_cursor(cursor))
    {
        return HttpResponse::BadRequest().json(json!({"error": "Invalid feed cursor"}));
    }
    let user_id = claims.map(|c| c.sub);

    match service::get_recent_changes(
        &pool,
        &redis_cache,
        service::GetRecentChangesParams {
            limit,
            types,
            after,
            home,
            feed,
            source: source.to_owned(),
            user_id,
        },
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            let detail = error_chain(&e);
            log::error!("Error retrieving recent changes: {}", detail);
            HttpResponse::InternalServerError().json(json!({
                "error": "Error retrieving changes",
                "detail": detail
            }))
        }
    }
}

/// Build a full error description from an error and its source chain (for debugging).
fn error_chain(e: &(dyn std::error::Error + 'static)) -> String {
    let mut s = e.to_string();
    let mut source = e.source();
    while let Some(err) = source {
        s.push_str(" | ");
        s.push_str(&err.to_string());
        source = err.source();
    }
    s
}

#[utoipa::path(
    post,
    path = "/jbovlaste/bulk-import/cancel/{job_id}",
    tag = "jbovlaste",
    params(
        ("job_id" = String, Path, description = "Import Job ID")
    ),
    responses(
        (status = 200, description = "Import cancelled successfully"),
        (status = 404, description = "Job not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = ["ADMIN"])
    ),
    summary = "Cancel bulk import",
    description = "Cancels an ongoing bulk import operation using the client ID"
)]
#[post("/bulk-import/cancel/{client_id}")]
#[protect("bulk_import")]
pub async fn cancel_bulk_import(
    broadcaster: web::Data<Broadcaster>,
    client_id: web::Path<String>,
) -> impl Responder {
    match broadcaster.cancel_import(&client_id.into_inner()).await {
        Ok(_) => HttpResponse::Ok().json(json!({
            "success": true,
            "message": "Import cancellation requested for client ID"
        })),
        Err(e) => HttpResponse::BadRequest().json(json!({
            "success": false,
            "error": e
        })),
    }
}

#[utoipa::path(
    post,
    path = "/jbovlaste/votes",
    tag = "jbovlaste",
    request_body = BulkVoteRequest,
    responses(
        (status = 200, description = "User votes retrieved", body = BulkVoteResponse),
        (status = 401, description = "Not authenticated"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Get bulk user votes",
    description = "Retrieve the current user's votes for multiple definitions in one request"
)]
#[post("/votes")]
pub async fn get_bulk_votes(
    pool: web::Data<Pool>,
    claims: Claims,
    req: web::Json<BulkVoteRequest>,
) -> impl Responder {
    match service::get_bulk_user_votes(&pool, claims.sub, &req.definition_ids).await {
        Ok(votes) => HttpResponse::Ok().json(BulkVoteResponse { votes }),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to get votes: {}", e.detail())
        })),
    }
}

#[utoipa::path(
    post,
    path = "/jbovlaste/bulk-import/delete/{client_id}",
    tag = "jbovlaste",
    params(
        ("client_id" = String, Path, description = "Client ID from bulk import metadata")
    ),
    responses(
        (status = 200, description = "Bulk delete results", body = serde_json::Value, example = json!({
            "deleted": [1, 2, 3],
            "skipped": [4, 5]
        })),
        (status = 403, description = "Forbidden"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = ["ADMIN"])
    ),
    summary = "Delete bulk imported definitions",
    description = "Delete all definitions from a bulk import by client ID. Skips definitions with comments."
)]
#[post("/bulk-import/delete/{client_id}")]
#[protect("bulk_import")]
pub async fn delete_bulk_definitions(
    pool: web::Data<Pool>,
    client_id: web::Path<String>,
) -> impl Responder {
    match service::delete_bulk_definitions(&pool, &client_id.into_inner()).await {
        Ok((deleted, skipped)) => HttpResponse::Ok().json(json!({
            "deleted": deleted,
            "skipped": skipped
        })),
        Err(_) => import_server_error(),
    }
}

fn import_server_error() -> HttpResponse {
    let id = crate::error::new_error_id();
    log::error!("Bulk import request failed, incident {id}");
    crate::error::internal_error_response(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR, &id)
}

#[utoipa::path(
    get,
    path = "/jbovlaste/bulk-import/active",
    tag = "jbovlaste",
    responses(
        (status = 200, description = "List of active import jobs", body = Vec<String>),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = ["ADMIN"])
    ),
    summary = "List active imports",
    description = "Returns Client IDs of all active bulk import operations"
)]
#[get("/bulk-import/active")]
#[protect("bulk_import")]
pub async fn list_active_imports(broadcaster: web::Data<Broadcaster>) -> impl Responder {
    let client_ids = broadcaster.list_active_imports().await;
    HttpResponse::Ok().json(client_ids)
}

#[utoipa::path(
    post,
    path = "/jbovlaste/bulk-import",
    tag = "jbovlaste",
    request_body = BulkImportRequest,
    responses(
        (status = 200, description = "SSE stream of import progress", content_type = "text/event-stream"),
        (status = 400, description = "Invalid CSV format"),
        (status = 403, description = "Admin access required"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = ["ADMIN"])
    ),
    summary = "Bulk import gismu definitions with progress updates",
    description = "Admin endpoint for bulk importing gismu definitions from CSV with real-time progress updates via SSE. CSV format: gismu,definition,notes,glosswords"
)]
#[post("/bulk-import")]
#[protect("bulk_import")]
pub async fn bulk_import_definitions(
    pool: web::Data<Pool>,
    claims: Claims,
    parsers: web::Data<Arc<HashMap<i32, Peg>>>,
    redis_cache: web::Data<RedisCache>,
    broadcaster: web::Data<Broadcaster>,
    request: web::Json<BulkImportRequest>,
) -> impl Responder {
    let (client_id, sse, cancel_rx) = broadcaster.new_client().await;
    let first = json!({"type":"client_id","client_id":client_id});
    if broadcaster
        .broadcast(&client_id, &first.to_string())
        .await
        .is_err()
    {
        broadcaster.remove_client(&client_id).await;
        return sse;
    }

    // Spawn the import task
    actix_web::rt::spawn(async move {
        let params = BulkImportParams {
            csv_data: &request.csv,
            lang_id: request.lang_id,
            client_id: client_id.clone(),
            import_time: Utc::now(),
        };

        let result = service::bulk_import_definitions(
            &pool,
            &claims,
            parsers.get_ref().clone(), // Pass parser map
            params,
            &broadcaster, // Pass broadcaster reference
            &redis_cache,
            cancel_rx,
        )
        .await;

        let event = import_result_event(&client_id, result);
        let _ = broadcaster.broadcast(&client_id, &event.to_string()).await;
        broadcaster.remove_client(&client_id).await;
    });
    sse
}

// SSE has already sent a 200 response, so the HTTP error sanitizer cannot
// handle errors reported here. Only expose counts and stable error codes.
fn import_result_event(
    client_id: &str,
    result: Result<service::ImportOutcome, crate::error::AppError>,
) -> serde_json::Value {
    match result {
        Ok(service::ImportOutcome::Cancelled) => {
            json!({"type":"error","success":false,"error":"cancelled"})
        }
        Ok(service::ImportOutcome::Finished {
            success_count,
            error_count,
        }) => json!({
            "type":"complete", "success":error_count==0, "client_id":client_id,
            "success_count":success_count,"error_count":error_count,
            "total_processed":success_count.saturating_add(error_count),
            "message": crate::utils::locales::lookup("en","import_finished").unwrap_or_default()
                .replace("{success_count}",&success_count.to_string())
                .replace("{error_count}",&error_count.to_string())
        }),
        Err(error) => json!({"type":"error","success":false,"error":error.code()}),
    }
}

#[cfg(test)]
mod import_event_tests {
    use super::*;
    #[test]
    fn errors_do_not_echo_internal_details() {
        let event = import_result_event(
            "fixture",
            Err(crate::error::AppError::Internal("fixture detail".into())),
        );
        assert_eq!(
            event,
            json!({"type":"error","success":false,"error":"internal_error"})
        );
    }
    #[test]
    fn cancellation_is_distinct_from_a_partial_import() {
        let event = import_result_event("fixture", Ok(service::ImportOutcome::Cancelled));
        assert_eq!(event["error"], "cancelled");
        assert_eq!(event["success"], false);
    }
    #[test]
    fn partial_import_keeps_both_counts() {
        let event = import_result_event(
            "fixture",
            Ok(service::ImportOutcome::Finished {
                success_count: 3,
                error_count: 1,
            }),
        );
        assert_eq!(event["total_processed"], 4);
        assert_eq!(event["success"], false);
        assert_eq!(event["client_id"], "fixture");
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/types",
    tag = "jbovlaste",
    responses(
        (status = 200, description = "List of valsi types", body = ValsiTypeListResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "List valsi types",
    description = "Get all valid valsi (word) types in the dictionary. Types include gismu, \
                  cmavo, lujvo, etc. Used for categorizing and filtering words."
)]
#[get("/types")]
pub async fn list_valsi_types(pool: web::Data<Pool>) -> impl Responder {
    match service::list_valsi_types(&pool).await {
        Ok(types) => HttpResponse::Ok().json(ValsiTypeListResponse { types }),
        Err(e) => {
            HttpResponse::InternalServerError().body(format!("Database error: {}", e.detail()))
        }
    }
}

#[utoipa::path(
    post,
    path = "/jbovlaste/definition_image/{id}/image",
    tag = "jbovlaste",
    params(
        ("id" = i32, Path, description = "Definition ID")
    ),
    request_body(content = ImageUploadRequest, description = "Image data and metadata", content_type = "application/json"),
    responses(
        (status = 200, description = "Image uploaded successfully"),
        (status = 400, description = "Invalid image data or format"),
        (status = 403, description = "Not authorized to add images"),
        (status = 404, description = "Definition not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = ["USER"])
    ),
    summary = "Upload definition image",
    description = "Adds a new image to a definition. Images are automatically compressed and converted to WebP format."
)]
#[post("/definition_image/{id}/image")]
#[protect("edit_definition")]
pub async fn upload_definition_image(
    pool: web::Data<Pool>,
    id: web::Path<i32>,
    claims: Claims,
    req: ImageJson<ImageUploadRequest>,
) -> impl Responder {
    if let Err(e) = validate_image(&req.image) {
        return HttpResponse::BadRequest().json(json!({
            "success": false,
            "error": e
        }));
    }

    match service::add_definition_image(
        &pool,
        id.into_inner(),
        claims.sub,
        &req.image,
        req.description.as_deref(),
    )
    .await
    {
        Ok(image_id) => HttpResponse::Ok().json(json!({
            "success": true,
            "image_id": image_id
        })),
        Err(e) => {
            if e.detail().contains("not authorized") {
                HttpResponse::Forbidden().json(json!({
                    "success": false,
                    "error": e.detail()
                }))
            } else {
                HttpResponse::InternalServerError().json(json!({
                    "success": false,
                    "error": format!("Failed to upload image: {}", e.detail())
                }))
            }
        }
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/sitemap.xml",
    tag = "jbovlaste",
    responses(
        (status = 200, description = "XML sitemap", content_type = "application/xml"),
        (status = 500, description = "Internal server error")
    ),
    summary = "Get XML sitemap",
    description = "Returns a sitemap index of localized dictionary entry files cached for up to 24 hours."
)]
#[get("/sitemap.xml")]
pub async fn get_sitemap(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
) -> impl Responder {
    match super::sitemap::index(&pool, &redis_cache).await {
        Ok(xml) => HttpResponse::Ok()
            .content_type(ContentType::xml())
            .body(xml),
        Err(e) => HttpResponse::from_error(e),
    }
}

#[get("/sitemap-{part:[0-9]+}.xml")]
pub async fn get_sitemap_part(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    part: web::Path<i32>,
) -> impl Responder {
    match super::sitemap::part(&pool, &redis_cache, part.into_inner()).await {
        Ok(Some(xml)) => HttpResponse::Ok()
            .content_type(ContentType::xml())
            .body(xml),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => HttpResponse::from_error(e),
    }
}

#[utoipa::path(
    delete,
    path = "/jbovlaste/definition/{id}",
    tag = "jbovlaste",
    params(
        ("id" = i32, Path, description = "Definition ID")
    ),
    responses(
        (status = 200, description = "Definition deleted successfully"),
        (status = 400, description = "Definition has comments and cannot be deleted"),
        (status = 404, description = "Definition not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = ["ADMIN"])
    ),
    summary = "Delete definition",
    description = "Deletes a definition if it has no comments. Only administrators can delete definitions."
)]
#[delete("/definition/{id}")]
pub async fn delete_definition(
    pool: web::Data<Pool>,
    cloudflare_cache: web::Data<CloudflareCachePurger>,
    id: web::Path<i32>,
    claims: Claims,
) -> impl Responder {
    let definition_id = id.into_inner();
    let cache_target = service::definition_cache_target(&pool, definition_id).await;
    match service::delete_definition(&pool, definition_id, claims.sub).await {
        Ok(result) => {
            if !result.definition_deleted {
                if result.has_remaining_definitions {
                    HttpResponse::BadRequest().json(json!({
                        "success": false,
                        "message": "Definition has comments and cannot be deleted"
                    }))
                } else {
                    HttpResponse::NotFound().json(json!({
                        "success": false,
                        "message": "Definition not found"
                    }))
                }
            } else {
                cloudflare_cache
                    .purge_definition(
                        definition_id,
                        cache_target.as_ref().map(|(id, _)| *id),
                        cache_target.as_ref().map(|(_, word)| word.as_str()),
                    )
                    .await;
                HttpResponse::Ok().json(json!({
                    "success": true,
                    "message": "Definition deleted successfully",
                    "valsi_deleted": result.valsi_deleted,
                    "has_remaining_definitions": result.has_remaining_definitions
                }))
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "success": false,
            "message": format!("Failed to delete definition: {}", e.detail())
        })),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/bulk-import/clients",
    responses(
        (status = 200, description = "List of client IDs and their definition counts", body = Vec<ClientIdGroup>),
        (status = 403, description = "Insufficient permissions"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = ["bulk_import"])
    ),
    summary = "List bulk import client groups",
    description = "Retrieves a list of unique client_ids found in definition metadata where bulk_import is true, along with the count of definitions for each client_id."
)]
#[get("/bulk-import/clients")]
#[protect(any("bulk_import"))]
pub async fn list_bulk_import_clients_handler(
    pool: web::Data<Pool>,
    _claims: Claims, // Claims needed for protect macro, but not used directly here
) -> impl Responder {
    match service::list_bulk_import_client_groups(&pool).await {
        Ok(groups) => HttpResponse::Ok().json(groups),
        Err(_) => import_server_error(),
    }
}

#[utoipa::path(
    get,
    tag = "jbovlaste",
    path = "/jbovlaste/bulk-import/clients/{client_id}/definitions",
    params(
        ("client_id" = String, Path, description = "Client ID from bulk import metadata"),
        ("page" = Option<i64>, Query, description = "Page number for pagination", example = 1),
        ("per_page" = Option<i64>, Query, description = "Number of definitions per page", example = 20)
    ),
    responses(
        (status = 200, description = "Paginated list of definitions for the client ID", body = DefinitionListResponse),
        (status = 403, description = "Insufficient permissions"),
        (status = 404, description = "Client ID not found or no definitions associated"), // Assuming service might return empty list for not found
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = ["bulk_import"])
    ),
    summary = "List definitions for a specific bulk import client ID",
    description = "Retrieves a paginated list of definitions associated with a specific client_id from the definition metadata."
)]
#[get("/bulk-import/clients/{client_id}/definitions")]
#[protect(any("bulk_import"))]
pub async fn list_client_definitions_handler(
    pool: web::Data<Pool>,
    path: web::Path<String>,
    query: web::Query<ListDefinitionsQuery>,
    claims: Claims, // Needed for user_id and permission check
) -> impl Responder {
    let client_id = path.into_inner();
    let (page, per_page, offset) = crate::pagination::page_window(
        query.page,
        query.per_page,
        20,
        crate::pagination::MAX_PER_PAGE,
    );
    let user_id = claims.sub; // Get user ID from claims

    match service::list_definitions_by_client_id(
        &pool,
        &client_id,
        page,
        per_page,
        offset,
        Some(user_id),
    )
    .await
    {
        Ok(response) => {
            // Consider if an empty list should be 404 or 200 OK with empty data
            // Current service implementation likely returns Ok with empty list, so 200 is appropriate.
            HttpResponse::Ok().json(response)
        }
        Err(_) => import_server_error(),
    }
}

#[utoipa::path(
    post,
    path = "/jbovlaste/definitions/link",
    tag = "jbovlaste",
    request_body = LinkDefinitionsRequest,
    responses(
        (status = 200, description = "Definitions linked successfully"),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Link two definitions",
    description = "Creates a bidirectional link between two definitions, indicating they are translations of each other."
)]
#[post("/definitions/link")]
#[protect("edit_definition")]
pub async fn link_definitions_handler(
    pool: web::Data<Pool>,
    claims: Claims,
    req: web::Json<LinkDefinitionsRequest>,
) -> impl Responder {
    match service::link_definitions(&pool, req.definition_id, req.translation_id, claims.sub).await
    {
        Ok(link_id) => HttpResponse::Ok().json(json!({ "success": true, "link_id": link_id })),
        Err(e) => {
            let msg = e.detail();
            // Return 400 for known validation errors
            if msg.contains("Linking is only allowed for phrases")
                || msg.contains("Cannot link a definition to itself")
                || msg.contains("One or both definitions do not exist")
            {
                HttpResponse::BadRequest().json(json!({
                    "success": false,
                    "error": msg
                }))
            } else {
                HttpResponse::InternalServerError().json(json!({
                    "success": false,
                    "error": msg
                }))
            }
        }
    }
}

#[utoipa::path(
    delete,
    path = "/jbovlaste/definitions/link/{definition_id}/{translation_id}",
    tag = "jbovlaste",
    params(
        ("definition_id" = i32, Path, description = "Definition ID"),
        ("translation_id" = i32, Path, description = "Translation ID")
    ),
    responses(
        (status = 200, description = "Link removed successfully"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Unlink definitions",
    description = "Removes the bidirectional link between two definitions."
)]
#[delete("/definitions/link/{definition_id}/{translation_id}")]
#[protect("edit_definition")]
pub async fn unlink_definitions_handler(
    pool: web::Data<Pool>,
    claims: Claims,
    path: web::Path<(i32, i32)>,
) -> impl Responder {
    let (definition_id, translation_id) = path.into_inner();
    match service::unlink_definitions(&pool, definition_id, translation_id, claims.sub).await {
        Ok(_) => HttpResponse::Ok().json(json!({ "success": true })),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "success": false,
            "error": e.detail()
        })),
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/definitions/{id}/translations",
    tag = "jbovlaste",
    params(
        ("id" = i32, Path, description = "Definition ID")
    ),
    responses(
        (status = 200, description = "List of translations", body = Vec<DefinitionTranslation>),
        (status = 500, description = "Internal server error")
    ),
    summary = "Get definition translations",
    description = "Retrieves all definitions linked as translations to the specified definition."
)]
#[get("/definitions/{id}/translations")]
pub async fn get_translations_handler(pool: web::Data<Pool>, id: web::Path<i32>) -> impl Responder {
    match service::get_definition_translations(&pool, id.into_inner()).await {
        Ok(translations) => HttpResponse::Ok().json(translations),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/definitions/export-pairs",
    tag = "jbovlaste",
    params(
        ("from_lang" = i32, Query, description = "Source language ID"),
        ("to_lang" = i32, Query, description = "Target language ID")
    ),
    responses(
        (status = 200, description = "TSV export", content_type = "text/tab-separated-values"),
        (status = 500, description = "Internal server error")
    ),
    summary = "Export linked pairs",
    description = "Exports all linked definition pairs between two languages as a TSV file."
)]
#[get("/definitions/export-pairs")]
pub async fn export_pairs_handler(
    pool: web::Data<Pool>,
    query: web::Query<ExportPairsQuery>,
) -> impl Responder {
    match service::export_linked_pairs(&pool, query.from_lang, query.to_lang).await {
        Ok(tsv_content) => {
            let cd = ContentDisposition {
                disposition: DispositionType::Attachment,
                parameters: vec![actix_web::http::header::DispositionParam::Filename(
                    format!("pairs_{}_{}.tsv", query.from_lang, query.to_lang),
                )],
            };

            HttpResponse::Ok()
                .content_type("text/tab-separated-values")
                .insert_header(cd)
                .body(tsv_content)
        }
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[utoipa::path(
    get,
    path = "/jbovlaste/definition-links/{id}",
    tag = "jbovlaste",
    params(
        ("id" = i32, Path, description = "Link ID")
    ),
    responses(
        (status = 200, description = "Definition link details"),
        (status = 404, description = "Link not found"),
        (status = 500, description = "Internal server error")
    ),
    summary = "Get definition link details",
    description = "Retrieves details about a specific definition link, including its definitions and valsi words."
)]
#[get("/definition-links/{id}")]
pub async fn get_definition_link_handler(
    pool: web::Data<Pool>,
    id: web::Path<i32>,
) -> impl Responder {
    match service::get_definition_link(&pool, id.into_inner()).await {
        Ok(Some(link)) => HttpResponse::Ok().json(link),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e.detail())),
    }
}

#[cfg(test)]
mod search_cache_tests {
    use super::*;
    use crate::test_db_guard::{disposable_database_url, disposable_redis_url};

    #[actix_web::test]
    #[ignore = "requires disposable PostgreSQL and Redis"]
    async fn repeated_grouped_page_skips_dictionary_queries(
    ) -> Result<(), Box<dyn std::error::Error>> {
        use actix_web::{test, App};
        let config = disposable_database_url("COLLECTIONS_TEST_DATABASE_URL").parse()?;
        let pool = Pool::builder(deadpool_postgres::Manager::new(
            config,
            tokio_postgres::NoTls,
        ))
        .build()?;
        let redis = RedisCache::new(
            &disposable_redis_url("SECURITY_TEST_REDIS_URL"),
            std::time::Duration::from_secs(60),
        )?;
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(redis))
                .app_data(web::Data::new(Arc::new(HashMap::<i32, Peg>::new())))
                .service(search_definitions),
        )
        .await;
        let uri = format!(
            "/definitions?search={}&languages=2,1&include_global_group=true&collection_ids=42",
            uuid::Uuid::new_v4().simple()
        );
        let request = || test::TestRequest::get().uri(&uri).to_request();
        let first = test::call_service(&app, request()).await;
        assert!(
            first.status().is_success(),
            "cold lookup: {}",
            first.status()
        );
        let expected = test::read_body(first).await;
        // No collection hits to recheck. The same page must be served from Redis.
        pool.close();
        let second = test::call_service(&app, request()).await;
        assert!(
            second.status().is_success(),
            "warm lookup: {}",
            second.status()
        );
        assert_eq!(test::read_body(second).await, expected);
        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL and Redis"]
    async fn grouped_hits_require_live_public_cards() -> Result<(), Box<dyn std::error::Error>> {
        let config = disposable_database_url("COLLECTIONS_TEST_DATABASE_URL").parse()?;
        let pool = Pool::builder(deadpool_postgres::Manager::new(
            config,
            tokio_postgres::NoTls,
        ))
        .max_size(1)
        .build()?;
        pool.get()
            .await?
            .batch_execute(
                "
            CREATE TEMP TABLE collections(collection_id int, is_public boolean);
            CREATE TEMP TABLE collection_items(collection_id int, item_id int);
            INSERT INTO collections VALUES(42, true);
            INSERT INTO collection_items VALUES(42, 17);",
            )
            .await?;
        let redis = RedisCache::new(
            &disposable_redis_url("SECURITY_TEST_REDIS_URL"),
            std::time::Duration::from_secs(60),
        )?;
        let mut query: SearchDefinitionsQuery = serde_json::from_value(json!({
            "search":"coi","collection_ids":"42","include_global_group":true,"languages":"2,1"
        }))?;
        let (key, groups) = dictionary_cache_key(&pool, &redis, &query, "search").await;
        assert_eq!(groups, Some(vec![42]));
        assert!(key.is_some());
        let mut response = DefinitionResponse::plain(vec![], vec![], 199);
        response.filtered_collection_items.push(serde_json::from_value(json!({
            "item_id":17,"collection_id":42,"has_front_image":false,"has_back_image":false,"has_sound":false
        }))?);
        redis.search_put(key.as_deref(), &response, None).await;
        let hit = cached_dictionary(&pool, &redis, key.as_deref())
            .await
            .ok_or("cache miss")?;
        assert_eq!(hit.total, 199);
        assert_eq!(hit.filtered_collection_items.len(), 1);
        assert_ne!(
            key,
            dictionary_cache_key(&pool, &redis, &query, "fast_search")
                .await
                .0
        );
        query.expand_collection_item = Some(17);
        assert_ne!(
            key,
            dictionary_cache_key(&pool, &redis, &query, "search")
                .await
                .0
        );
        pool.get()
            .await?
            .execute("UPDATE collections SET is_public=false", &[])
            .await?;
        assert!(cached_dictionary(&pool, &redis, key.as_deref())
            .await
            .is_none());
        Ok(())
    }
}

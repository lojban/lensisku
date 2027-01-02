use std::collections::HashMap;

use actix_multipart::Multipart;
use actix_web::{
    delete, get,
    http::header::{ContentDisposition, DispositionType},
    post, put, web, HttpResponse, Responder,
};
use deadpool_postgres::Pool;
use futures::TryStreamExt;
use serde_json::json;

use super::{dto::*, service};
use crate::auth::Claims;
use crate::middleware::cache::RedisCache;
use crate::middleware::image::ImageJson;
use crate::middleware::limiter::KokoroTtsLimiter;
use crate::users::dto::{ProfileImageRequest, ProfileImageResponse};
use crate::utils::MAX_ITEM_IMAGE_BYTES;
use crate::AppError;

const KOKORO_TTS_MAX_TEXT_CHARS: usize = 2000;
const KOKORO_TTS_SPEED_MIN: f32 = 0.5;
const KOKORO_TTS_SPEED_MAX: f32 = 2.0;

#[utoipa::path(
    post,
    path = "/collections",
    tag = "collections",
    request_body = CreateCollectionRequest,
    responses(
        (status = 200, description = "Collection created successfully", body = CollectionResponse),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Create new collection",
    description = "Creates a new collection for the authenticated user. A collection can contain multiple \
                  dictionary definitions and serves as a way to organize related terms. Collections can be \
                  either public or private, and users can add notes to individual items."
)]
#[post("")]
pub async fn create_collection(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    req: web::Json<CreateCollectionRequest>,
) -> impl Responder {
    match service::create_collection(&pool, &redis_cache, claims.sub, &req).await {
        Ok(collection) => HttpResponse::Ok().json(collection),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to create collection: {}", e)
        })),
    }
}

#[utoipa::path(
    get,
    path = "/collections",
    tag = "collections",
    responses(
        (status = 200, description = "List of user collections", body = CollectionListResponse),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "List user collections",
    description = "Retrieves all collections owned by the authenticated user. Includes basic collection \
                  information such as name, description, and item count, as well as creation and last \
                  update timestamps."
)]
#[get("")]
pub async fn list_collections(
    pool: web::Data<Pool>,
    claims: Claims,
    query: web::Query<ListCollectionsQuery>,
) -> impl Responder {
    match service::list_collections(&pool, claims.sub, &query).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to list collections: {}", e)
        })),
    }
}

#[utoipa::path(
    post,
    path = "/collections/membership",
    tag = "collections",
    request_body = CollectionMembershipRequest,
    responses(
        (status = 200, description = "Collection ids that already contain a matching item", body = CollectionMembershipResponse),
        (status = 400, description = "Missing definition_id and item_id"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Which of my collections already include this definition or item",
    description = "For a dictionary definition, matches `collection_items.definition_id`. \
                  For a collection item (`item_id`), matches valsi + definition text + source \
                  language + target language so a forked copy counts as already included."
)]
#[post("/membership")]
pub async fn collections_membership(
    pool: web::Data<Pool>,
    claims: Claims,
    req: web::Json<CollectionMembershipRequest>,
) -> impl Responder {
    match service::collections_containing_item(&pool, claims.sub, &req).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(AppError::BadRequest(msg)) => HttpResponse::BadRequest().json(json!({ "error": msg })),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to check collection membership: {}", e)
        })),
    }
}

#[utoipa::path(
    post,
    path = "/collections/membership/batch",
    tag = "collections",
    request_body = CollectionMembershipBatchRequest,
    responses(
        (status = 200, description = "Membership lists parallel to the request items", body = CollectionMembershipBatchResponse),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Batch: which of my collections already include these definitions or items",
    description = "Same matching rules as POST /collections/membership, for many search-result \
                  cards in one request. Results are in the same order as `items` (capped server-side)."
)]
#[post("/membership/batch")]
pub async fn collections_membership_batch(
    pool: web::Data<Pool>,
    claims: Claims,
    req: web::Json<CollectionMembershipBatchRequest>,
) -> impl Responder {
    match service::collections_containing_items_batch(&pool, claims.sub, &req).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(AppError::BadRequest(msg)) => HttpResponse::BadRequest().json(json!({ "error": msg })),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to check collection membership: {}", e)
        })),
    }
}

#[utoipa::path(
    get,
    path = "/collections/public",
    tag = "collections",
    responses(
        (status = 200, description = "List of public collections", body = CollectionListResponse),
        (status = 500, description = "Internal server error")
    ),
    summary = "List public collections",
    description = "Retrieves all public collections from all users. This endpoint is useful for discovering \
                  shared collections and studying materials created by others in the community. Results are \
                  ordered by last update time."
)]
#[get("/public")]
pub async fn list_public_collections(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    query: web::Query<ListCollectionsQuery>,
    claims: Option<Claims>,
) -> impl Responder {
    match service::list_public_collections(
        &pool,
        &redis_cache,
        &query,
        claims.as_ref().map(|c| c.sub),
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to list public collections: {}", e)
        })),
    }
}

#[utoipa::path(
    get,
    path = "/collections/users-and-collections",
    tag = "collections",
    params(
        ("search" = Option<String>, Query, description = "Substring match on collection name/description/owner or username"),
        ("per_kind" = Option<i64>, Query, description = "Max collections and max users when searching (default 20, max 40). Ignored for the empty popular default (always top 10 each).")
    ),
    responses(
        (status = 200, description = "Public collections then authors for the combined filter picker", body = CollectionUserPickerResponse),
        (status = 500, description = "Internal server error")
    ),
    summary = "List public collections and authors for search filters",
    description = "With no search, returns top popular public collections (flashcard activity) \
                  and authors who most recently added definitions (Redis-cached). \
                  With a search string, returns matching public collections then users/authors. \
                  Used by the Home and Fast Search Authors, collections filter. \
                  Per-collection item search on a collection you own is a separate endpoint."
)]
#[get("/users-and-collections")]
pub async fn list_users_and_collections(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    query: web::Query<CollectionUserPickerQuery>,
) -> impl Responder {
    match service::list_users_and_collections(
        &pool,
        &redis_cache,
        query.search.clone(),
        query.per_kind.unwrap_or(20),
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to list collections and users: {}", e)
        })),
    }
}

#[utoipa::path(
    get,
    path = "/collections/{id}/flashcards",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    responses(
        (status = 200, description = "List of flashcards (public, no auth). For collections with no levels."),
        (status = 403, description = "Access denied (private collection)"),
        (status = 500, description = "Internal server error")
    ),
    summary = "List collection flashcards (public)",
    description = "Returns all flashcards in a public collection. Used by anonymous users when the collection has no levels. No authentication required."
)]
#[get("/{id}/flashcards")]
pub async fn get_collection_flashcards(
    pool: web::Data<Pool>,
    id: web::Path<i32>,
) -> impl Responder {
    match crate::flashcards::list_flashcards_public(&pool, id.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(crate::flashcards::FlashcardError::AccessDenied(_)) => {
            HttpResponse::Forbidden().finish()
        }
        Err(e @ crate::flashcards::FlashcardError::NotFound(_)) => {
            HttpResponse::NotFound().json(json!({ "error": e.to_string() }))
        }
        Err(e) => {
            let msg = e.to_string();
            HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to list flashcards: {}", msg)
            }))
        }
    }
}

#[utoipa::path(
    get,
    path = "/collections/{id}/image",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    responses(
        (status = 200, description = "Collection cover image", content_type = "image/*"),
        (status = 404, description = "Collection or image not found"),
        (status = 403, description = "Access denied (private collection)"),
        (status = 500, description = "Internal server error")
    ),
    summary = "Get collection cover image",
    description = "Returns the collection logo image. Public collections are readable without auth; private collections require the owner."
)]
#[get("/{id}/image")]
pub async fn get_collection_image(
    pool: web::Data<Pool>,
    claims: Option<Claims>,
    id: web::Path<i32>,
) -> impl Responder {
    let collection_id = id.into_inner();
    let uid = claims.map(|c| c.sub);
    match service::get_collection_image_bytes(&pool, collection_id, uid).await {
        Ok(Some((image_data, mime_type))) => {
            let cd = ContentDisposition {
                disposition: DispositionType::Inline,
                parameters: vec![],
            };
            HttpResponse::Ok()
                .content_type(mime_type)
                .insert_header(("X-Content-Type-Options", "nosniff"))
                .insert_header((
                    "Content-Security-Policy",
                    "sandbox; default-src 'none'; style-src 'unsafe-inline'",
                ))
                .insert_header(cd)
                .body(image_data)
        }
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => match e {
            AppError::NotFound(_) => HttpResponse::NotFound().finish(),
            AppError::Unauthorized(_) => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to get collection image: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    get,
    path = "/collections/{id}",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    responses(
        (status = 200, description = "Collection details with items", body = CollectionResponse),
        (status = 404, description = "Collection not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Get collection details",
    description = "Retrieves detailed information about a specific collection, including all its items. \
                  Public collections are accessible to anyone, while private collections are only accessible \
                  to their owners. Items include the original definition along with any user-added notes."
)]
#[get("/{id}")]
pub async fn get_collection(
    pool: web::Data<Pool>,
    claims: Option<Claims>,
    id: web::Path<i32>,
) -> impl Responder {
    match service::get_collection(&pool, id.into_inner(), claims.map(|c| c.sub)).await {
        Ok(collection) => HttpResponse::Ok().json(collection),
        Err(e) => match e.to_string().as_str() {
            "Collection not found" => HttpResponse::NotFound().finish(),
            "Access denied" => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to get collection: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    put,
    path = "/collections/{id}",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    request_body = UpdateCollectionRequest,
    responses(
        (status = 200, description = "Collection updated successfully", body = CollectionResponse),
        (status = 404, description = "Collection not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Update collection",
    description = "Updates the metadata of an existing collection. Only the collection owner can modify \
                  the collection. Allows changing the name, description, and public/private status. \
                  The items within the collection must be modified through separate endpoints."
)]
#[put("/{id}")]
pub async fn update_collection(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    req: web::Json<UpdateCollectionRequest>,
) -> impl Responder {
    match service::update_collection(&pool, &redis_cache, id.into_inner(), claims.sub, &req).await {
        Ok(collection) => HttpResponse::Ok().json(collection),
        Err(e) => match e.to_string().as_str() {
            "Collection not found" => HttpResponse::NotFound().finish(),
            "Access denied" => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to update collection: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    delete,
    path = "/collections/{id}",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    responses(
        (status = 200, description = "Collection deleted successfully"),
        (status = 404, description = "Collection not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Delete collection",
    description = "Permanently deletes a collection and all its items. This action can only be performed \
                  by the collection owner and cannot be undone. All associated items and notes will also \
                  be removed."
)]
#[delete("/{id}")]
pub async fn delete_collection(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
) -> impl Responder {
    match service::delete_collection(&pool, &redis_cache, id.into_inner(), claims.sub).await {
        Ok(_) => HttpResponse::Ok().json(json!({
            "success": true,
            "message": "Collection deleted successfully"
        })),
        Err(e) => match e.to_string().as_str() {
            "Collection not found" => HttpResponse::NotFound().finish(),
            "Access denied" => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to delete collection: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    post,
    path = "/collections/{id}/image",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    request_body = ProfileImageRequest,
    responses(
        (status = 200, description = "Image updated", body = ProfileImageResponse),
        (status = 400, description = "Invalid image"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Upload collection cover image",
    description = "Uploads or replaces the collection logo. Owner only. Raster types (JPEG, PNG, WebP) are compressed to WebP; SVG is stored as UTF-8 after validation (no scripts). Max 5MB decoded."
)]
#[post("/{id}/image")]
pub async fn post_collection_image(
    pool: web::Data<Pool>,
    redis: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    req: ImageJson<ProfileImageRequest>,
) -> impl Responder {
    match service::upsert_collection_image(&pool, &redis, id.into_inner(), claims.sub, &req).await {
        Ok(()) => HttpResponse::Ok().json(ProfileImageResponse {
            success: true,
            message: "Collection image updated successfully".to_string(),
        }),
        Err(AppError::BadRequest(msg)) => HttpResponse::BadRequest().json(ProfileImageResponse {
            success: false,
            message: msg,
        }),
        Err(AppError::Auth(_)) => HttpResponse::Forbidden().json(ProfileImageResponse {
            success: false,
            message: "Access denied".to_string(),
        }),
        Err(e) => HttpResponse::InternalServerError().json(ProfileImageResponse {
            success: false,
            message: e.to_string(),
        }),
    }
}

#[utoipa::path(
    delete,
    path = "/collections/{id}/image",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    responses(
        (status = 200, description = "Image removed", body = ProfileImageResponse),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Remove collection cover image",
    description = "Deletes the collection logo. Owner only."
)]
#[delete("/{id}/image")]
pub async fn delete_collection_image(
    pool: web::Data<Pool>,
    redis: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
) -> impl Responder {
    match service::remove_collection_image(&pool, &redis, id.into_inner(), claims.sub).await {
        Ok(()) => HttpResponse::Ok().json(ProfileImageResponse {
            success: true,
            message: "Collection image removed successfully".to_string(),
        }),
        Err(AppError::Auth(_)) => HttpResponse::Forbidden().json(ProfileImageResponse {
            success: false,
            message: "Access denied".to_string(),
        }),
        Err(e) => HttpResponse::InternalServerError().json(ProfileImageResponse {
            success: false,
            message: e.to_string(),
        }),
    }
}

#[utoipa::path(
    post,
    path = "/collections/{id}/items",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    request_body = AddItemRequest,
    responses(
        (status = 200, description = "Item added successfully", body = CollectionItemResponse),
        (status = 404, description = "Collection not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Add item to collection",
    description = "Adds a new dictionary definition to a collection. Each item consists of a reference to \
                  a dictionary definition and optional user notes. Items can be added to both public and \
                  private collections, but only by the collection owner."
)]
#[post("/{id}/items")]
pub async fn upsert_item(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    req: ImageJson<AddItemRequest, 30>,
) -> impl Responder {
    match service::upsert_item(&pool, &redis_cache, id.into_inner(), claims.sub, &req).await {
        Ok(item_response) => HttpResponse::Ok().json(item_response),
        Err(e) => {
            log::error!("Failed to upsert item: {:?}", e);
            match e.to_string().as_str() {
                "Collection not found" => HttpResponse::NotFound().finish(),
                "Access denied" => HttpResponse::Forbidden().finish(),
                "Definition not found" => HttpResponse::BadRequest().json(json!({
                    "error": "Definition not found"
                })),
                _ => HttpResponse::InternalServerError().json(json!({
                    "error": format!("Failed to add item: {}", e)
                })),
            }
        }
    }
}

const MULTIPART_MANIFEST_MAX_BYTES: usize = 512 * 1024;

#[utoipa::path(
    post,
    path = "/collections/{id}/items/media-bulk",
    tag = "collections",
    params(("id" = i32, Path, description = "Collection ID")),
    responses(
        (status = 200, description = "Import finished", body = MediaBulkImportResponse),
        (status = 400, description = "Invalid multipart or manifest"),
        (status = 403, description = "Forbidden"),
        (status = 500, description = "Server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Bulk attach item images (multipart)",
    description = "multipart/form-data with field `manifest` (JSON array) and file parts whose filenames match each manifest entry basename."
)]
#[post("/{id}/items/media-bulk")]
pub async fn post_collection_media_bulk_multipart(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    mut multipart: Multipart,
) -> impl Responder {
    let collection_id = id.into_inner();
    let mut manifest_str: Option<String> = None;
    let mut files: HashMap<String, Vec<u8>> = HashMap::new();

    loop {
        let mut field = match multipart.try_next().await {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(e) => {
                return HttpResponse::BadRequest()
                    .json(json!({ "error": format!("multipart read error: {}", e) }));
            }
        };

        if field.name() == Some("manifest") {
            let bytes = match field.bytes(MULTIPART_MANIFEST_MAX_BYTES).await {
                Err(_) => {
                    return HttpResponse::BadRequest().json(json!({
                        "error": format!(
                            "manifest field exceeds {} KiB",
                            MULTIPART_MANIFEST_MAX_BYTES / 1024
                        )
                    }));
                }
                Ok(Err(e)) => {
                    return HttpResponse::BadRequest()
                        .json(json!({ "error": format!("manifest field: {}", e) }));
                }
                Ok(Ok(b)) => b,
            };
            manifest_str = Some(String::from_utf8_lossy(&bytes).into_owned());
            continue;
        }

        let fname = field
            .content_disposition()
            .and_then(ContentDisposition::get_filename)
            .map(std::string::ToString::to_string);
        let fname = match fname {
            Some(f) => f,
            None => continue,
        };
        let key = match service::media_bulk_safe_basename(&fname) {
            Some(k) => k,
            None => {
                return HttpResponse::BadRequest().json(json!({
                    "error": format!("invalid multipart filename {:?}", fname)
                }));
            }
        };
        let bytes = match field.bytes(MAX_ITEM_IMAGE_BYTES).await {
            Err(_) => {
                return HttpResponse::BadRequest().json(json!({
                    "error": format!("file {:?} exceeds image size limit", fname)
                }));
            }
            Ok(Err(e)) => {
                return HttpResponse::BadRequest()
                    .json(json!({ "error": format!("file {:?}: {}", fname, e) }));
            }
            Ok(Ok(b)) => b,
        };
        files.insert(key, bytes.to_vec());
    }

    let Some(ms) = manifest_str else {
        return HttpResponse::BadRequest().json(json!({
            "error": "missing multipart field \"manifest\" (JSON array)"
        }));
    };

    let manifest = match service::parse_media_bulk_manifest_str(&ms) {
        Ok(m) => m,
        Err(e) => {
            return HttpResponse::BadRequest().json(json!({ "error": e.to_string() }));
        }
    };

    match service::bulk_import_collection_item_media(
        &pool,
        &redis_cache,
        collection_id,
        claims.sub,
        manifest,
        &files,
    )
    .await
    {
        Ok(res) => HttpResponse::Ok().json(res),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Access Denied") || msg.contains("Authorization error") {
                HttpResponse::Forbidden().json(json!({ "error": msg }))
            } else if msg.contains("Bad request") || msg.contains("not found") {
                HttpResponse::BadRequest().json(json!({ "error": msg }))
            } else {
                log::error!("media-bulk multipart: {}", msg);
                HttpResponse::InternalServerError().json(json!({ "error": msg }))
            }
        }
    }
}

#[utoipa::path(
    post,
    path = "/collections/{id}/items/media-bulk-zip",
    tag = "collections",
    params(("id" = i32, Path, description = "Collection ID")),
    request_body(content = Vec<u8>, description = "application/zip body"),
    responses(
        (status = 200, description = "Import finished", body = MediaBulkImportResponse),
        (status = 400, description = "Invalid ZIP or manifest"),
        (status = 403, description = "Forbidden"),
        (status = 500, description = "Server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Bulk attach item images (ZIP)",
    description = "application/zip containing exactly one manifest.json plus image files (basenames must match manifest filenames)."
)]
#[post("/{id}/items/media-bulk-zip")]
pub async fn post_collection_media_bulk_zip(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    body: web::Bytes,
) -> impl Responder {
    let collection_id = id.into_inner();
    if body.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty ZIP body" }));
    }
    let (manifest, files) = match service::load_media_bulk_zip(&body) {
        Ok(x) => x,
        Err(e) => {
            return HttpResponse::BadRequest().json(json!({ "error": e.to_string() }));
        }
    };
    match service::bulk_import_collection_item_media(
        &pool,
        &redis_cache,
        collection_id,
        claims.sub,
        manifest,
        &files,
    )
    .await
    {
        Ok(res) => HttpResponse::Ok().json(res),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Access Denied") || msg.contains("Authorization error") {
                HttpResponse::Forbidden().json(json!({ "error": msg }))
            } else if msg.contains("Bad request") || msg.contains("not found") {
                HttpResponse::BadRequest().json(json!({ "error": msg }))
            } else {
                log::error!("media-bulk zip: {}", msg);
                HttpResponse::InternalServerError().json(json!({ "error": msg }))
            }
        }
    }
}

#[utoipa::path(
    put,
    path = "/collections/{id}/items/{item_id}/position",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID"),
        ("item_id" = i32, Path, description = "Item ID")
    ),
    request_body = UpdateItemPositionRequest,
    responses(
        (status = 200, description = "Item position updated successfully"),
        (status = 404, description = "Collection or item not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Update item position",
    description = "Updates the position of an item within a collection. Other items' positions will be adjusted automatically."
)]
#[put("/{id}/items/{item_id}/position")]
pub async fn update_item_position(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    path: web::Path<(i32, i32)>,
    req: web::Json<UpdateItemPositionRequest>,
) -> impl Responder {
    match service::update_item_position(
        &pool,
        &redis_cache,
        path.0,
        path.1,
        claims.sub,
        req.position,
    )
    .await
    {
        Ok(_) => HttpResponse::Ok().json(json!({
            "message": "Position updated successfully",
            "collection_id": path.0,
            "item_id": path.1,
            "position": req.position
        })),
        Err(e) => match e.to_string().as_str() {
            "Collection not found" => HttpResponse::NotFound().finish(),
            "Item not found" => HttpResponse::NotFound().finish(),
            "Access denied" => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to update item position: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    delete,
    path = "/collections/{id}/items/{item_id}",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID"),
        ("item_id" = i32, Path, description = "Item ID to remove")
    ),
    responses(
        (status = 200, description = "Item removed successfully"),
        (status = 404, description = "Collection or item not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Remove item from collection",
    description = "Removes a dictionary item and associated flashcards from a collection."
)]
#[delete("/{id}/items/{item_id}")]
pub async fn remove_item(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    path: web::Path<(i32, i32)>,
) -> impl Responder {
    let (collection_id, item_id) = path.into_inner();
    // Delete flashcards first, then remove the item
    match service::remove_item(&pool, &redis_cache, collection_id, item_id, claims.sub).await {
        Ok(_) => HttpResponse::Ok().json(json!({
            "message": "Item removed successfully",
            "collection_id": collection_id,
            "item_id": item_id
        })),
        Err(e) => {
            let message = e.to_string();
            match message.as_str() {
                "Collection not found" => HttpResponse::NotFound().finish(),
                "Access denied" => HttpResponse::Forbidden().finish(),
                "Item not found" => HttpResponse::NotFound().finish(),
                _ => HttpResponse::InternalServerError().json(json!({
                    "error": format!("Failed to remove item: {}", e)
                })),
            }
        }
    }
}

#[utoipa::path(
    post,
    path = "/collections/{id}/clone",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID to clone")
    ),
    responses(
        (status = 200, description = "Collection cloned successfully", body = CollectionResponse),
        (status = 404, description = "Collection not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Clone collection",
    description = "Creates a new collection as a copy of an existing one. The new collection includes all \
                  items from the source collection but can be modified independently. This is useful for \
                  creating personal copies of public collections or using existing collections as templates."
)]
#[post("/{id}/clone")]
pub async fn clone_collection(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
) -> impl Responder {
    match service::clone_collection(&pool, &redis_cache, id.into_inner(), claims.sub).await {
        Ok(collection) => HttpResponse::Ok().json(collection),
        Err(e) => match e.to_string().as_str() {
            "Collection not found" => HttpResponse::NotFound().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to clone collection: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    post,
    path = "/collections/merge",
    tag = "collections",
    request_body = MergeCollectionsRequest,
    responses(
        (status = 200, description = "Collections merged successfully", body = CollectionResponse),
        (status = 404, description = "One or both collections not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Merge collections",
    description = "Combines two collections into one, either by creating a new collection or adding items \
                  from one collection to another. Duplicate items are handled automatically. Both source \
                  collections must be owned by the requesting user. The original collections remain unchanged \
                  unless specified as the target collection."
)]
#[post("/merge")]
pub async fn merge_collections(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    req: web::Json<MergeCollectionsRequest>,
) -> impl Responder {
    match service::merge_collections(&pool, &redis_cache, claims.sub, &req).await {
        Ok(collection) => HttpResponse::Ok().json(collection),
        Err(e) => match e.to_string().as_str() {
            "Collection not found" => HttpResponse::NotFound().finish(),
            "Access denied" => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to merge collections: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    post,
    path = "/collections/kokoro-tts",
    tag = "collections",
    request_body = KokoroTtsGenerateRequest,
    responses(
        (status = 200, description = "Ogg Opus audio", content_type = "audio/ogg"),
        (status = 400, description = "Invalid text or voice"),
        (status = 429, description = "Rate limit exceeded"),
        (status = 500, description = "Synthesis failed")
    ),
    security(("bearer_auth" = [])),
    summary = "Synthesize Lojban text to audio (Kokoro German TTS)",
    description = "Authenticated users only. Converts Lojban text to IPA and returns Ogg Opus audio via Kokoro German Martin, Victoria, Eva, or Bernd. Rate limited per user."
)]
#[post("/kokoro-tts")]
pub async fn post_kokoro_tts(
    claims: Claims,
    kokoro_tts_limiter: web::Data<KokoroTtsLimiter>,
    req: web::Json<KokoroTtsGenerateRequest>,
) -> impl Responder {
    let text = req.text.trim().to_string();
    if text.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "error": "text must not be empty"
        }));
    }
    if text.chars().count() > KOKORO_TTS_MAX_TEXT_CHARS {
        return HttpResponse::BadRequest().json(json!({
            "error": format!("text exceeds {} characters", KOKORO_TTS_MAX_TEXT_CHARS)
        }));
    }

    let voice = req.voice.trim().to_string();
    if let Err(error) = crate::utils::kokoro_tts::KokoroVoice::parse(&voice) {
        return HttpResponse::BadRequest().json(json!({ "error": error }));
    }

    let speed = req
        .speed
        .unwrap_or(0.8)
        .clamp(KOKORO_TTS_SPEED_MIN, KOKORO_TTS_SPEED_MAX);

    match kokoro_tts_limiter.check_and_record(claims.sub).await {
        Ok(true) => {}
        Ok(false) => {
            return HttpResponse::TooManyRequests()
                .insert_header((
                    "Retry-After",
                    kokoro_tts_limiter.retry_after_secs().to_string(),
                ))
                .json(json!({ "error": "Rate limit exceeded" }));
        }
        Err(e) => {
            log::error!("Kokoro TTS rate limit Redis error: {}", e);
            return HttpResponse::InternalServerError().json(json!({
                "error": "Rate limit check failed"
            }));
        }
    }

    let text_for_block = text.clone();
    let voice_for_block = voice.clone();
    match tokio::task::spawn_blocking(move || {
        crate::utils::kokoro_tts_singleton::synthesize_lojban_to_ogg_opus(
            &text_for_block,
            &voice_for_block,
            speed,
        )
    })
    .await
    {
        Ok(Ok(bytes)) => HttpResponse::Ok().content_type("audio/ogg").body(bytes),
        Ok(Err(msg)) => {
            log::warn!("Kokoro TTS synthesis failed: {}", msg);
            if msg.contains("unknown voice") {
                HttpResponse::BadRequest().json(json!({ "error": msg }))
            } else {
                HttpResponse::InternalServerError().json(json!({
                    "error": msg
                }))
            }
        }
        Err(e) => {
            log::error!("Kokoro TTS spawn_blocking join: {}", e);
            HttpResponse::InternalServerError().json(json!({
                "error": "Synthesis task failed"
            }))
        }
    }
}

#[utoipa::path(
    get,
    path = "/collections/{id}/items/custom-text-bulk",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    responses(
        (status = 200, description = "Custom-text bulk rows", body = CustomTextBulkListResponse),
        (status = 403, description = "Access denied"),
        (status = 404, description = "Collection not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "List items for custom-text bulk edit",
    description = "Owner only. Returns collection items not linked to dictionary definition (definition_id IS NULL), including rows with text on only one side."
)]
#[get("/{id}/items/custom-text-bulk")]
pub async fn list_custom_text_bulk_items(
    pool: web::Data<Pool>,
    claims: Claims,
    id: web::Path<i32>,
) -> impl Responder {
    match service::list_custom_text_bulk_items(&pool, id.into_inner(), claims.sub).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Access Denied") || msg.contains("does not belong") {
                return HttpResponse::Forbidden().json(json!({ "error": msg }));
            }
            HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to list custom-text bulk items: {}", e)
            }))
        }
    }
}

#[utoipa::path(
    post,
    path = "/collections/{id}/items/bulk-remove",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    request_body = BulkRemoveItemsRequest,
    responses(
        (status = 200, description = "Deleted counts", body = BulkRemoveItemsResponse),
        (status = 400, description = "Validation failed"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Bulk remove collection items",
    description = "Owner only. Deletes multiple items in a single transaction (flashcard data and collection rows). At most 500 item ids per request."
)]
#[post("/{id}/items/bulk-remove")]
pub async fn bulk_remove_items(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    req: web::Json<BulkRemoveItemsRequest>,
) -> impl Responder {
    match service::remove_items_bulk(
        &pool,
        &redis_cache,
        id.into_inner(),
        claims.sub,
        &req.item_ids,
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Access Denied") || msg.contains("does not belong") {
                return HttpResponse::Forbidden().json(json!({ "error": msg }));
            }
            if msg.contains("Bad request")
                || msg.contains("At most")
                || msg.contains("item_ids")
                || msg.contains("One or more items")
            {
                return HttpResponse::BadRequest().json(json!({ "error": msg }));
            }
            HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to bulk remove items: {}", e)
            }))
        }
    }
}

#[utoipa::path(
    post,
    path = "/collections/{id}/items/bulk-add",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    request_body = BulkAddDefinitionsRequest,
    responses(
        (status = 200, description = "Inserted / skipped / invalid counts", body = BulkAddDefinitionsResponse),
        (status = 400, description = "Validation failed"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Bulk add dictionary definitions to a collection",
    description = "Owner only. Copies a batch of existing dictionary definitions into the collection in a single transaction. Idempotent: definitions already present are reported as skipped and not duplicated."
)]
#[post("/{id}/items/bulk-add")]
pub async fn bulk_add_items(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    req: web::Json<BulkAddDefinitionsRequest>,
) -> impl Responder {
    match service::add_items_bulk_by_definition_ids(
        &pool,
        &redis_cache,
        id.into_inner(),
        claims.sub,
        &req.definition_ids,
        req.notes.as_deref(),
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Access Denied") || msg.contains("does not belong") {
                return HttpResponse::Forbidden().json(json!({ "error": msg }));
            }
            if msg.contains("Bad request")
                || msg.contains("At most")
                || msg.contains("definition_ids")
            {
                return HttpResponse::BadRequest().json(json!({ "error": msg }));
            }
            HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to bulk add definitions: {}", e)
            }))
        }
    }
}

#[utoipa::path(
    put,
    path = "/collections/{id}/items/custom-text-bulk",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID")
    ),
    request_body = CustomTextBulkUpdateRequest,
    responses(
        (status = 200, description = "Updated and inserted counts", body = CustomTextBulkUpdateResponse),
        (status = 400, description = "Validation failed"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Bulk update custom front/back text",
    description = "Owner only. Updates existing custom-text-only rows (no definition_id) and optionally appends new ones in the same request. At most 500 total rows (updates + new) per request."
)]
#[put("/{id}/items/custom-text-bulk")]
pub async fn bulk_update_custom_text_items(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    req: web::Json<CustomTextBulkUpdateRequest>,
) -> impl Responder {
    match service::bulk_update_custom_text_items(
        &pool,
        &redis_cache,
        id.into_inner(),
        claims.sub,
        &req,
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Access Denied") || msg.contains("does not belong") {
                return HttpResponse::Forbidden().json(json!({ "error": msg }));
            }
            if msg.contains("Bad request")
                || msg.contains("Duplicate item_id")
                || msg.contains("At most")
                || msg.contains("not a custom-text-only")
            {
                return HttpResponse::BadRequest().json(json!({ "error": msg }));
            }
            HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to bulk update: {}", e)
            }))
        }
    }
}

#[utoipa::path(
    get,
    path = "/collections/items/search",
    tag = "collections",
    params(
        ("collection_ids" = String, Query, description = "Comma-separated collection IDs to search in"),
        ("page" = Option<i64>, Query, description = "Page number (starts from 1)"),
        ("per_page" = Option<i64>, Query, description = "Items per page (max 100)"),
        ("search" = Option<String>, Query, description = "Search term for filtering items")
    ),
    responses(
        (status = 200, description = "Matching items from the selected collections", body = SearchItemsResponse),
        (status = 400, description = "collection_ids missing or invalid"),
        (status = 500, description = "Internal server error")
    ),
    summary = "Search items in multiple public collections",
    description = "Searches collection items across a set of collection IDs in a single request. \
                  Only public collections are included; private IDs are skipped. \
                  Custom-text items (no definition_id) are included. \
                  Searching inside a single collection you own (including private) uses GET /collections/{id}/items."
)]
#[get("/items/search")]
pub async fn search_items_in_collections(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    query: web::Query<SearchCollectionsItemsQuery>,
) -> impl Responder {
    let mut collection_ids = parse_positive_id_list(&query.collection_ids, 50);
    if query.include_popular_collections == Some(true) {
        match service::popular_learnt_collection_ids(pool.get_ref(), redis_cache.get_ref()).await {
            Ok(popular) => {
                collection_ids = service::merge_collection_ids(collection_ids, popular);
            }
            Err(e) => {
                return HttpResponse::InternalServerError().json(json!({
                    "error": format!("Failed to load popular collections: {e}")
                }));
            }
        }
    }
    if collection_ids.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "error": "collection_ids is required"
        }));
    }

    let page = query.page.unwrap_or(1);
    let per_page = query
        .per_page
        .unwrap_or(50)
        .clamp(1, crate::pagination::MAX_PER_PAGE as _);

    let languages = query.languages.as_ref().and_then(|langs| {
        let parsed: Result<Vec<i32>, _> = langs
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::parse::<i32>)
            .collect();
        parsed.ok().filter(|v| !v.is_empty())
    });

    let semantic_embedding = if query.semantic == Some(true)
        && crate::search_helpers::valsi_regex_pattern(query.search.as_deref().unwrap_or(""))
            .is_none()
        && !crate::utils::embeddings::embeddings_disabled()
    {
        let processed = query.search.as_deref().unwrap_or("").trim().to_string();
        if processed.is_empty() {
            None
        } else {
            match crate::utils::embeddings::get_embedding(&processed).await {
                Ok(emb) => Some(pgvector::Vector::from(emb)),
                Err(e) => {
                    return HttpResponse::InternalServerError().json(json!({
                        "error": format!("Failed to generate embedding: {}", e)
                    }));
                }
            }
        }
    } else {
        None
    };

    let filters = ListCollectionItemsFilters {
        languages,
        selmaho: query.selmaho.clone(),
        word_type: crate::jbovlaste::dto::parse_word_type_list(&query.word_type),
        usernames: crate::jbovlaste::dto::parse_username_list(&query.username),
        exclude_usernames: crate::jbovlaste::dto::parse_username_list(&query.exclude_usernames),
        source_langid: query.source_langid,
        search_in_phrases: query.search_in_phrases,
        semantic_embedding,
        match_item_id: None,
        dedupe_by_content: false,
    };

    match service::search_items_in_collections(
        &pool,
        collection_ids,
        page,
        per_page,
        query.search.clone(),
        filters,
        true,
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => match e {
            AppError::BadRequest(msg) => HttpResponse::BadRequest().json(json!({ "error": msg })),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to search collections: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    get,
    path = "/collections/{id}/items",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID"),
        ("page" = Option<i64>, Query, description = "Page number (starts from 1)"),
        ("per_page" = Option<i64>, Query, description = "Items per page"),
        ("search" = Option<String>, Query, description = "Search term for filtering items")
    ),
    responses(
        (status = 200, description = "List of collection items", body = CollectionItemListResponse),
        (status = 404, description = "Collection not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "List collection items",
    description = "Retrieves a paginated list of items in a collection. Supports search filtering across notes, words, definitions, and definition notes. Public collections are accessible to anyone, while private collections require authentication as the owner."
)]
#[get("/{id}/items")]
pub async fn list_collection_items(
    pool: web::Data<Pool>,
    claims: Option<Claims>,
    id: web::Path<i32>,
    query: web::Query<ListCollectionItemsQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(1);
    let per_page = query
        .per_page
        .unwrap_or(20)
        .clamp(1, crate::pagination::MAX_PER_PAGE as _);

    // Parse comma-separated language ids; ignore malformed input rather than 400ing.
    let languages = query.languages.as_ref().and_then(|langs| {
        let parsed: Result<Vec<i32>, _> = langs
            .split(',')
            .filter(|s| !s.is_empty())
            .map(str::parse::<i32>)
            .collect();
        parsed.ok().filter(|v| !v.is_empty())
    });

    // Compute the query embedding for semantic ranking when requested. We only embed if there is
    // a non-empty search term and embeddings are not disabled; otherwise we silently fall back to
    // text search (mirrors how /jbovlaste/definitions decays for non-logged-in users).
    let semantic_embedding = if query.semantic == Some(true)
        && crate::search_helpers::valsi_regex_pattern(query.search.as_deref().unwrap_or(""))
            .is_none()
        && !crate::utils::embeddings::embeddings_disabled()
    {
        let processed = query.search.as_deref().unwrap_or("").trim().to_string();
        if processed.is_empty() {
            None
        } else {
            match crate::utils::embeddings::get_embedding(&processed).await {
                Ok(emb) => Some(pgvector::Vector::from(emb)),
                Err(e) => {
                    return HttpResponse::InternalServerError().json(json!({
                        "error": format!("Failed to generate embedding: {}", e)
                    }));
                }
            }
        }
    } else {
        None
    };

    let filters = ListCollectionItemsFilters {
        languages,
        selmaho: query.selmaho.clone(),
        word_type: crate::jbovlaste::dto::parse_word_type_list(&query.word_type),
        usernames: crate::jbovlaste::dto::parse_username_list(&query.username),
        exclude_usernames: crate::jbovlaste::dto::parse_username_list(&query.exclude_usernames),
        source_langid: query.source_langid,
        search_in_phrases: query.search_in_phrases,
        semantic_embedding,
        match_item_id: None,
        dedupe_by_content: false,
    };

    match service::list_collection_items(
        &pool,
        id.into_inner(),
        claims.map(|c| c.sub),
        page,
        per_page,
        query.search.clone(),
        query.item_id,
        query.exclude_with_flashcards,
        query.has_card_image_only,
        filters,
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => match e.to_string().as_str() {
            "Collection not found" => HttpResponse::NotFound().finish(),
            "Access denied" => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to list items: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    put,
    path = "/collections/{id}/items/{item_id}/notes",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Collection ID"),
        ("item_id" = i32, Path, description = "Item ID")
    ),
    request_body = UpdateItemNotesRequest,
    responses(
        (status = 200, description = "Item notes updated successfully", body = CollectionItemResponse),
        (status = 404, description = "Collection or item not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Update item notes",
    description = "Updates the notes associated with a collection item. Only the collection owner can modify notes."
)]
#[put("/{id}/items/{item_id}/notes")]
pub async fn update_item_notes(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    path: web::Path<(i32, i32)>,
    req: web::Json<UpdateItemNotesRequest>,
) -> impl Responder {
    match service::update_item_notes(&pool, &redis_cache, path.0, path.1, claims.sub, &req).await {
        Ok(item) => HttpResponse::Ok().json(item),
        Err(e) => match e.to_string().as_str() {
            "Collection not found" => HttpResponse::NotFound().finish(),
            "Item not found" => HttpResponse::NotFound().finish(),
            "Access denied" => HttpResponse::Forbidden().finish(),
            _ => HttpResponse::InternalServerError().json(json!({
                "error": format!("Failed to update item notes: {}", e)
            })),
        },
    }
}

#[utoipa::path(
    get,
    path = "/collections/{collection_id}/items/{item_id}/image/{side}",
    tag = "collections",
    params(
        ("collection_id" = i32, Path, description = "Collection ID"),
        ("item_id" = i32, Path, description = "Item ID"),
        ("side" = String, Path, description = "Image side (front/back)")
    ),
    responses(
        (status = 200, description = "Image data", content_type = "image/*"),
        (status = 404, description = "Image not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Get item image",
    description = "Retrieves the image associated with the front or back side of an item."
)]
#[get("/{collection_id}/items/{item_id}/image/{side}")]
pub async fn get_item_image(
    pool: web::Data<Pool>,
    path: web::Path<(i32, i32, String)>,
    claims: Option<Claims>,
) -> impl Responder {
    let (_collection_id, item_id, side) = path.into_inner();
    if !["front", "back"].contains(&side.as_str()) {
        return HttpResponse::BadRequest().body("Invalid side parameter");
    }

    match service::get_item_image(&pool, item_id, &side, claims.map(|c| c.sub)).await {
        Ok(Some((image_data, mime_type))) => {
            let cd = ContentDisposition {
                disposition: DispositionType::Inline,
                parameters: vec![],
            };
            HttpResponse::Ok()
                .content_type(mime_type)
                .insert_header(("X-Content-Type-Options", "nosniff"))
                .insert_header((
                    "Content-Security-Policy",
                    "sandbox; default-src 'none'; style-src 'unsafe-inline'",
                ))
                .insert_header(cd)
                .body(image_data)
        }
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Access denied") {
                HttpResponse::Forbidden().finish()
            } else {
                HttpResponse::InternalServerError().body(format!("Error: {}", e))
            }
        }
    }
}

#[utoipa::path(
    get,
    path = "/collections/{collection_id}/items/{item_id}/sound",
    tag = "collections",
    params(
        ("collection_id" = i32, Path, description = "Collection ID"),
        ("item_id" = i32, Path, description = "Item ID")
    ),
    responses(
        (status = 200, description = "Sound data", content_type = "audio/*"),
        (status = 404, description = "Sound not found"),
        (status = 403, description = "Access denied"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Get item sound",
    description = "Retrieves the sound file associated with a collection item."
)]
#[get("/{collection_id}/items/{item_id}/sound")]
pub async fn get_item_sound(
    pool: web::Data<Pool>,
    path: web::Path<(i32, i32)>,
    claims: Option<Claims>,
) -> impl Responder {
    let (_collection_id, item_id) = path.into_inner();

    match service::get_item_sound(&pool, item_id, claims.map(|c| c.sub)).await {
        Ok(Some((sound_data, mime_type))) => {
            let cd = ContentDisposition {
                disposition: DispositionType::Inline,
                parameters: vec![],
            };
            HttpResponse::Ok()
                .content_type(mime_type)
                .insert_header(("X-Content-Type-Options", "nosniff"))
                .insert_header((
                    "Content-Security-Policy",
                    "sandbox; default-src 'none'; style-src 'unsafe-inline'",
                ))
                .insert_header(cd)
                .body(sound_data)
        }
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Access denied") {
                HttpResponse::Forbidden().finish()
            } else {
                HttpResponse::InternalServerError().body(format!("Error: {}", e))
            }
        }
    }
}

#[utoipa::path(
    put,
    path = "/collections/{collection_id}/items/{item_id}/media",
    tag = "collections",
    params(
        ("collection_id" = i32, Path, description = "Collection ID"),
        ("item_id" = i32, Path, description = "Item ID")
    ),
    request_body = UpdateItemRequest,
    responses(
        (status = 200, description = "Media updated successfully"),
        (status = 400, description = "Invalid request - validation failed"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - User doesn't have access to collection"),
        (status = 404, description = "Collection or item not found"),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Update item media",
    description = "Updates the front/back images and/or custom sound for a collection item. \
                  Supports image (JPEG, PNG, GIF, WebP) and audio (MP3, OGG, WEBM; WAV not supported) formats \
                  with a 5MB size limit."
)]
#[put("/{collection_id}/items/{item_id}/media")]
pub async fn update_item_media(
    pool: web::Data<Pool>,
    claims: Claims,
    path: web::Path<(i32, i32)>,
    req: ImageJson<UpdateItemRequest, 30>,
) -> impl Responder {
    let (collection_id, item_id) = path.into_inner();
    match service::update_item_images(&pool, collection_id, item_id, claims.sub, &req).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("Collection not found") {
                HttpResponse::NotFound().finish()
            } else if msg.contains("Access denied") {
                HttpResponse::Forbidden().finish()
            } else if msg.contains("Invalid image")
                || msg.contains("Invalid audio")
                || msg.contains("exceeds 5MB")
            {
                HttpResponse::BadRequest().body(msg)
            } else {
                HttpResponse::InternalServerError().body(format!("Failed to update media: {}", e))
            }
        }
    }
}

#[utoipa::path(
    post,
    path = "/collections/import/json",
    tag = "collections",
    request_body = ImportJsonRequest,
    responses(
        (status = 200, description = "Collection imported successfully", body = ImportJsonResponse),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Import collection from JSON",
    description = "Creates a new collection from a JSON file containing word definitions. Items without definition_id will be skipped and reported in
warnings."
)]
#[post("/import/json")]
pub async fn import_json(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    req: web::Json<ImportJsonRequest>,
) -> impl Responder {
    match service::import_json(&pool, &redis_cache, claims.sub, &req).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to import collection: {}", e)
        })),
    }
}

#[utoipa::path(
    post,
    path = "/collections/{id}/import/json",
    tag = "collections",
    params(
        ("id" = i32, Path, description = "Target Collection ID")
    ),
    request_body = ImportCollectionJsonRequest,
    responses(
        (status = 200, description = "Import completed", body = ImportCollectionJsonResponse),
        (status = 400, description = "Invalid request data"),
        (status = 403, description = "Access denied to target collection"),
        (status = 404, description = "Target collection not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Import items into collection from JSON",
    description = "Imports items from a JSON export (using CollectionExportItem format) into an existing collection. Skips items that already exist in the target collection based on definition_id
or free content."
)]
#[post("/{id}/import/json")]
pub async fn import_collection_from_json(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    id: web::Path<i32>,
    req: web::Json<ImportCollectionJsonRequest>,
) -> impl Responder {
    match super::service::import_collection_from_json(
        &pool,
        &redis_cache,
        id.into_inner(),
        claims.sub,
        &req.items,
    )
    .await
    {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => {
            crate::utils::handle_import_error(crate::error::AppError::Internal(e.to_string()))
        }
    }
}

#[utoipa::path(
    post,
    path = "/collections/import/full",
    tag = "collections",
    request_body = ImportFullRequest,
    responses(
        (status = 200, description = "Collection imported with items and optionally flashcards/levels", body = ImportFullResponse),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = [])),
    summary = "Import full collection",
    description = "Creates a new collection from a full export JSON (collection metadata, items, optional levels). When levels are present, flashcards are created for each item and levels with prerequisites and card assignments are recreated."
)]
#[post("/import/full")]
pub async fn import_full(
    pool: web::Data<Pool>,
    redis_cache: web::Data<RedisCache>,
    claims: Claims,
    req: web::Json<ImportFullRequest>,
) -> impl Responder {
    match service::import_full(&pool, &redis_cache, claims.sub, &req).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Failed to import: {}", e)
        })),
    }
}

#[utoipa::path(
    get,
    path = "/collections/{collection_id}/search",
    tag = "collections",
    params(
        ("q" = String, Query, description = "Search query"),
        ("user_id" = Option<i32>, Query, description = "Filter by collection owner")
    ),
    responses(
        (status = 200, description = "Search results", body = SearchItemsResponse),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("bearer_auth" = [])
    ),
    summary = "Search collection items",
    description = "Searches across all collection items in word, definition, notes and free content fields"
)]
#[get("/{collection_id}/search")]
pub async fn search_collection_items(
    pool: web::Data<Pool>,
    claims: Claims,
    path: web::Path<i32>,
    query: web::Query<HashMap<String, String>>,
) -> impl Responder {
    let search_query = match query.get("q") {
        Some(q) => q,
        None => return HttpResponse::BadRequest().body("Missing search query"),
    };

    match service::search_items(&pool, claims.sub, search_query, Some(path.into_inner())).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("Search failed: {}", e)
        })),
    }
}

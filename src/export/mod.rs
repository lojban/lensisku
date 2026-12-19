pub mod controller;
mod dictionary_jobs;
pub mod dto;
mod json;
mod latex;
pub mod models;
mod public_collection;
pub mod service;

use actix_web::web;
use actix_web_httpauth::middleware::HttpAuthentication;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("export")
            .service(controller::download_cached_export)
            .service(controller::list_cached_exports)
            .service(controller::download_public_collection)
            .service(
                web::scope("")
                    .wrap(HttpAuthentication::bearer(crate::auth::validator))
                    .service(controller::export_dictionary)
                    .service(controller::export_search),
            ),
    );
}

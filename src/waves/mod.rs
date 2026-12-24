//! Unified HTTP API for **discussion waves**: comment threads plus mail archive, search and browse.
//!
//! Browse public discussions in SQL and rank nonblank searches separately.

pub mod controller;
pub mod dto;
pub(crate) mod indexer;
mod listing;
mod relevance;
mod service;
mod text;

use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/waves")
            .service(controller::activity_listing)
            .service(controller::search_waves)
            .service(controller::list_wave_threads),
    );
}

#[cfg(test)]
mod thread_tests;

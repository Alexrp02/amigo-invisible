mod create_game;
mod game_page;
mod gift_page;
mod home;
mod shared;
mod sitemap;
mod static_assets;

#[cfg(test)]
mod tests;

use axum::Router;
use axum::http::HeaderMap;
use axum::routing::{get, post};
use sqlx::SqlitePool;

use self::shared::first_header_value;

#[derive(Clone)]
pub struct AppState {
    pool: SqlitePool,
    base_url: Option<String>,
}

impl AppState {
    pub fn new(pool: SqlitePool, base_url: Option<String>) -> Self {
        Self { pool, base_url }
    }

    fn public_base_url(&self, headers: &HeaderMap) -> String {
        if let Some(base_url) = &self.base_url {
            return base_url.clone();
        }

        let host = first_header_value(headers, "x-forwarded-host")
            .or_else(|| first_header_value(headers, "host"))
            .unwrap_or_else(|| "localhost:3000".to_owned());
        let scheme =
            first_header_value(headers, "x-forwarded-proto").unwrap_or_else(|| "http".to_owned());

        format!("{scheme}://{host}")
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(home::home))
        .route("/robots.txt", get(static_assets::robots_txt))
        .route("/favicon.ico", get(static_assets::favicon))
        .route("/sitemap.xml", get(sitemap::sitemap))
        .route("/partidas", post(create_game::create_game))
        .route("/partida/{game_id}", get(game_page::game_page))
        .route("/regalo/{token}", get(gift_page::gift_page))
        .route("/estaticos/estilo.css", get(static_assets::stylesheet))
        .route("/estaticos/app.js", get(static_assets::script))
        .route(
            "/estaticos/restricciones.js",
            get(static_assets::restrictions_script),
        )
        .route("/estaticos/htmx.min.js", get(static_assets::htmx_script))
        .fallback(static_assets::not_found)
        .with_state(state)
}

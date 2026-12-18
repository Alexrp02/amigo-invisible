use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::ui;

const STYLESHEET: &str = include_str!("../../static/estilo.css");
const SCRIPT: &str = include_str!("../../static/app.js");
const RESTRICTIONS_SCRIPT: &str = include_str!("../../static/restricciones.js");
const HTMX_SCRIPT: &str = include_str!("../../static/htmx.min.js");
const ROBOTS_TXT: &str = include_str!("../../static/robots.txt");
const FAVICON: &[u8] = include_bytes!("../../static/favicon.ico");

pub(super) async fn stylesheet() -> Response {
    static_asset(STYLESHEET.as_bytes(), "text/css; charset=utf-8")
}

pub(super) async fn script() -> Response {
    static_asset(SCRIPT.as_bytes(), "text/javascript; charset=utf-8")
}

pub(super) async fn restrictions_script() -> Response {
    static_asset(RESTRICTIONS_SCRIPT.as_bytes(), "text/javascript; charset=utf-8")
}

pub(super) async fn htmx_script() -> Response {
    static_asset(HTMX_SCRIPT.as_bytes(), "text/javascript; charset=utf-8")
}

pub(super) async fn robots_txt() -> Response {
    static_asset(ROBOTS_TXT.as_bytes(), "text/plain; charset=utf-8")
}

pub(super) async fn favicon() -> Response {
    static_asset(FAVICON, "image/x-icon")
}

pub(super) async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, ui::not_found_page())
}

fn static_asset(body: &'static [u8], content_type: &'static str) -> Response {
    let mut response = body.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

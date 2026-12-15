use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::ui;

pub(super) enum AppError {
    NotFound,
    Internal(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            Self::NotFound => (StatusCode::NOT_FOUND, ui::not_found_page()).into_response(),
            Self::Internal(error) => {
                eprintln!("Error interno: {error}");
                (StatusCode::INTERNAL_SERVER_ERROR, ui::error_page()).into_response()
            }
        }
    }
}

pub(super) fn first_header_value(headers: &HeaderMap, name: &'static str) -> Option<String> {
    let value = headers.get(name)?.to_str().ok()?;
    let first = value.split(',').next()?.trim();
    if first.is_empty() {
        None
    } else {
        Some(first.to_owned())
    }
}

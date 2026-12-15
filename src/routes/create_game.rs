use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};

use super::AppState;
use super::shared::{AppError, first_header_value};
use crate::db::{self, NewPlayer};
use crate::draw;
use crate::ids::{AssignmentToken, GameId};
use crate::ui::{self, HomeView};
use crate::validation::{validate_names, validate_restrictions};

pub(super) async fn create_game(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let is_htmx = htmx_requested(&headers);

    let form = match parse_create_game_form(&body) {
        Ok(form) => form,
        Err(_) => {
            let message = "No pudimos leer el formulario. Inténtalo de nuevo.";
            if is_htmx {
                return banner_error(message);
            }
            let view = HomeView::initial_with_error(message);
            return page_error(&view);
        }
    };

    let names = match validate_names(&form.nombres) {
        Ok(names) => names,
        Err(error) => {
            let message = error.message();
            if is_htmx {
                return banner_error(message);
            }
            let restrictions = lenient_restrictions(&form.nombres, &form.restricciones);
            let view =
                HomeView::after_error_with_restrictions(&form.nombres, restrictions, message);
            return page_error(&view);
        }
    };

    let restrictions = match validate_restrictions(&names, &form.restricciones) {
        Ok(restrictions) => restrictions,
        Err(error) => {
            let message = error.message();
            if is_htmx {
                return banner_error(message);
            }
            let preserved = lenient_restrictions(&form.nombres, &form.restricciones);
            let view = HomeView::after_error_with_restrictions(&form.nombres, preserved, message);
            return page_error(&view);
        }
    };

    let assignments = match draw::draw(&names, &restrictions) {
        Ok(assignments) => assignments,
        Err(error) => {
            let message = error.message();
            if is_htmx {
                return banner_error(message);
            }
            let view = HomeView::after_error_with_restrictions(
                &form.nombres,
                restrictions.as_slice().to_vec(),
                message,
            );
            return page_error(&view);
        }
    };

    let game_id = GameId::generate();
    let players: Vec<NewPlayer> = assignments
        .into_iter()
        .map(|assignment| NewPlayer {
            name: assignment.player,
            target_name: assignment.target,
            token: AssignmentToken::generate(),
        })
        .collect();

    match db::create_game(&state.pool, &game_id, &players).await {
        Ok(()) => {
            let location = format!("/partida/{game_id}");
            if is_htmx {
                htmx_redirect(&location)
            } else {
                Redirect::to(&location).into_response()
            }
        }
        Err(error) => AppError::from(error).into_response(),
    }
}

struct RawCreateGameForm {
    nombres: Vec<String>,
    restricciones: Vec<(String, String)>,
}

fn htmx_requested(headers: &HeaderMap) -> bool {
    first_header_value(headers, "hx-request")
        .is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

fn banner_error(message: &str) -> Response {
    (StatusCode::BAD_REQUEST, ui::error_banner(message)).into_response()
}

fn page_error(view: &HomeView) -> Response {
    (StatusCode::BAD_REQUEST, ui::home_page(view)).into_response()
}

fn htmx_redirect(location: &str) -> Response {
    let mut response = StatusCode::OK.into_response();
    if let Ok(value) = HeaderValue::from_str(location) {
        response
            .headers_mut()
            .insert(HeaderName::from_static("hx-redirect"), value);
    }
    response
}

fn parse_create_game_form(body: &[u8]) -> Result<RawCreateGameForm, ()> {
    let pairs = serde_html_form::from_bytes::<Vec<(String, String)>>(body).map_err(|_| ())?;
    let mut nombres = Vec::new();
    let mut restricciones = Vec::new();

    for (key, value) in pairs {
        if key == "nombre" {
            nombres.push(value);
        } else if let Some(source) = key.strip_prefix("prohibido_") {
            restricciones.push((source.to_owned(), value));
        }
    }

    Ok(RawCreateGameForm {
        nombres,
        restricciones,
    })
}

fn lenient_restrictions(names: &[String], raw: &[(String, String)]) -> Vec<(usize, usize)> {
    let trimmed: Vec<&str> = names.iter().map(|name| name.trim()).collect();
    let mut pairs = Vec::new();

    for (raw_source, raw_target) in raw {
        let Ok(source) = raw_source.parse::<usize>() else {
            continue;
        };
        if source >= trimmed.len() {
            continue;
        }
        let target_name = raw_target.trim();
        let Some(target) = trimmed.iter().position(|name| *name == target_name) else {
            continue;
        };
        if source == target {
            continue;
        }
        let pair = if source < target {
            (source, target)
        } else {
            (target, source)
        };
        if !pairs.contains(&pair) {
            pairs.push(pair);
        }
    }

    pairs
}

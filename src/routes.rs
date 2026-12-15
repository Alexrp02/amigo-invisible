use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use maud::Html;
use sqlx::SqlitePool;

use crate::db::{self, NewPlayer};
use crate::draw;
use crate::ids::{AssignmentToken, GameId};
use crate::ui::{self, GiftView, HomeView, PlayerLinkView};
use crate::validation::{validate_names, validate_restrictions};

const STYLESHEET: &str = include_str!("../static/estilo.css");
const SCRIPT: &str = include_str!("../static/app.js");
const RESTRICTIONS_SCRIPT: &str = include_str!("../static/restricciones.js");
const HTMX_SCRIPT: &str = include_str!("../static/htmx.min.js");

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
        .route("/", get(home))
        .route("/partidas", post(create_game))
        .route("/partida/{game_id}", get(game_page))
        .route("/regalo/{token}", get(gift_page))
        .route("/estaticos/estilo.css", get(stylesheet))
        .route("/estaticos/app.js", get(script))
        .route("/estaticos/restricciones.js", get(restrictions_script))
        .route("/estaticos/htmx.min.js", get(htmx_script))
        .fallback(not_found)
        .with_state(state)
}

struct RawCreateGameForm {
    nombres: Vec<String>,
    restricciones: Vec<(String, String)>,
}

async fn home() -> Html {
    ui::home_page(&HomeView::initial())
}

async fn create_game(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> Response {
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

async fn game_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(raw_game_id): Path<String>,
) -> Result<Html, AppError> {
    let Ok(game_id) = GameId::parse(&raw_game_id) else {
        return Err(AppError::NotFound);
    };
    let Some(links) = db::game_links(&state.pool, &game_id).await? else {
        return Err(AppError::NotFound);
    };

    let base_url = state.public_base_url(&headers);
    let player_links: Vec<PlayerLinkView> = links
        .into_iter()
        .map(|link| PlayerLinkView {
            player_name: link.player_name,
            url: format!("{base_url}/regalo/{}", link.token),
            token: link.token,
        })
        .collect();

    Ok(ui::results_page(&player_links))
}

async fn gift_page(
    State(state): State<AppState>,
    Path(raw_token): Path<String>,
) -> Result<Html, AppError> {
    let Ok(token) = AssignmentToken::parse(&raw_token) else {
        return Err(AppError::NotFound);
    };
    let Some(assignment) = db::assignment_by_token(&state.pool, &token).await? else {
        return Err(AppError::NotFound);
    };

    Ok(ui::gift_page(&GiftView {
        player_name: assignment.player_name,
        target_name: assignment.target_name,
    }))
}

async fn stylesheet() -> Response {
    static_asset(STYLESHEET, "text/css; charset=utf-8")
}

async fn script() -> Response {
    static_asset(SCRIPT, "text/javascript; charset=utf-8")
}

async fn restrictions_script() -> Response {
    static_asset(RESTRICTIONS_SCRIPT, "text/javascript; charset=utf-8")
}

async fn htmx_script() -> Response {
    static_asset(HTMX_SCRIPT, "text/javascript; charset=utf-8")
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, ui::not_found_page())
}

fn static_asset(body: &'static str, content_type: &'static str) -> Response {
    let mut response = body.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

fn first_header_value(headers: &HeaderMap, name: &'static str) -> Option<String> {
    let value = headers.get(name)?.to_str().ok()?;
    let first = value.split(',').next()?.trim();
    if first.is_empty() {
        None
    } else {
        Some(first.to_owned())
    }
}

enum AppError {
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

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request};
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    use tower::ServiceExt;

    use super::*;

    async fn test_app(base_url: Option<String>) -> Router {
        let options = SqliteConnectOptions::from_str("sqlite::memory:").expect("valid sqlite url");
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .expect("in-memory database");
        db::migrate(&pool).await.expect("schema");
        router(AppState::new(pool, base_url))
    }

    fn post_game_request(body: &str) -> Request<Body> {
        Request::builder()
            .method(Method::POST)
            .uri("/partidas")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(body.to_owned()))
            .expect("request")
    }

    fn post_game_htmx_request(body: &str) -> Request<Body> {
        Request::builder()
            .method(Method::POST)
            .uri("/partidas")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header("hx-request", "true")
            .body(Body::from(body.to_owned()))
            .expect("request")
    }

    fn get_request(uri: &str) -> Request<Body> {
        Request::builder()
            .uri(uri)
            .header(header::HOST, "example.test")
            .body(Body::empty())
            .expect("request")
    }

    async fn body_text(response: Response) -> String {
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        String::from_utf8(bytes.to_vec()).expect("utf8 body")
    }

    fn extract_tokens(html: &str) -> Vec<String> {
        html.split("data-url=\"http://example.test/regalo/")
            .skip(1)
            .filter_map(|part| part.split('"').next())
            .map(str::to_owned)
            .collect()
    }

    fn extract_target(html: &str) -> String {
        html.split("<span class=\"revelacion-nombre\">")
            .nth(1)
            .and_then(|part| part.split("</span>").next())
            .map(str::to_owned)
            .expect("target in reveal page")
    }

    #[tokio::test]
    async fn full_sorteo_flow_uses_request_host_and_reusable_links() {
        let app = test_app(None).await;

        let response = app
            .clone()
            .oneshot(post_game_request("nombre=Ana&nombre=Beto&nombre=Carla"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .expect("location")
            .to_owned();
        assert!(location.starts_with("/partida/"));

        let response = app
            .clone()
            .oneshot(get_request(&location))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let results_html = body_text(response).await;

        let names = ["Ana", "Beto", "Carla"];
        for name in names {
            assert!(results_html.contains(&format!(
                "class=\"jugador-nombre\" title=\"{name}\">{name}</span>"
            )));
            assert!(results_html.contains(&format!("aria-label=\"Copiar enlace de {name}\"")));
        }
        assert!(results_html.contains("Toca el nombre de una persona para copiar su enlace."));
        assert!(results_html.contains("class=\"rejilla-jugadores\""));
        assert!(results_html.contains("class=\"jugador-fondo\""));
        assert!(results_html.contains("data-wave-count="));
        let tokens = extract_tokens(&results_html);
        assert_eq!(tokens.len(), names.len());

        let mut targets = Vec::new();
        for token in &tokens {
            let response = app
                .clone()
                .oneshot(get_request(&format!("/regalo/{token}")))
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK);
            let target = extract_target(&body_text(response).await);

            let again = app
                .clone()
                .oneshot(get_request(&format!("/regalo/{token}")))
                .await
                .expect("response");
            assert_eq!(extract_target(&body_text(again).await), target);

            targets.push(target);
        }

        for (index, name) in names.iter().enumerate() {
            assert_ne!(targets[index], *name);
            for (other_index, other_name) in names.iter().enumerate() {
                if index == other_index {
                    continue;
                }
                let is_mutual = targets[index] == *other_name && targets[other_index] == *name;
                assert!(!is_mutual);
            }
        }

        let mut sorted_targets = targets;
        sorted_targets.sort();
        let mut sorted_names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        sorted_names.sort();
        assert_eq!(sorted_targets, sorted_names);
    }

    #[tokio::test]
    async fn base_url_setting_overrides_the_request_host() {
        let app = test_app(Some("https://regalos.example".to_owned())).await;

        let response = app
            .clone()
            .oneshot(post_game_request("nombre=Ana&nombre=Beto"))
            .await
            .expect("response");
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .expect("location")
            .to_owned();

        let response = app.oneshot(get_request(&location)).await.expect("response");
        let html = body_text(response).await;
        assert!(html.contains("data-url=\"https://regalos.example/regalo/"));
    }

    #[tokio::test]
    async fn invalid_names_return_bad_request_and_keep_what_was_typed() {
        let app = test_app(None).await;

        let response = app
            .clone()
            .oneshot(post_game_request("nombre=Ana&nombre=Ana&nombre=Carla"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let html = body_text(response).await;
        assert!(html.contains("role=\"alert\""));
        assert!(html.contains("value=\"Ana\""));
        assert!(html.contains("value=\"Carla\""));

        let response = app
            .oneshot(post_game_request("nombre=Ana&nombre="))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let html = body_text(response).await;
        assert!(html.contains("Escribe el nombre de todas las personas."));
    }

    #[tokio::test]
    async fn home_page_includes_restriction_controls_dialog_and_script() {
        let app = test_app(None).await;

        let response = app.oneshot(get_request("/")).await.expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let html = body_text(response).await;
        assert!(html.contains("class=\"boton-restricciones\""));
        assert!(html.contains("id=\"dialogo-restricciones\""));
        assert!(html.contains("id=\"restricciones-ocultas\""));
        assert!(html.contains("src=\"/estaticos/restricciones.js\""));
        assert!(html.contains("src=\"/estaticos/htmx.min.js\""));
        assert!(!html.contains("htmx-config"));
        assert!(html.contains("hx-post=\"/partidas\""));
        assert!(html.contains("hx-status:400=\"target:#aviso-sorteo swap:innerHTML\""));
        assert!(html.contains("hx-status:4xx=\"swap:none\""));
        assert!(html.contains("hx-status:5xx=\"swap:none\""));
        assert!(html.contains("id=\"aviso-sorteo\""));
    }

    #[tokio::test]
    async fn htmx_requests_swap_only_the_error_banner_and_leave_the_form_alone() {
        let app = test_app(None).await;

        let response = app
            .oneshot(post_game_htmx_request(
                "nombre=Ana&nombre=Beto&nombre=Carla&prohibido_0=Beto&prohibido_0=Carla&prohibido_1=Carla",
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let html = body_text(response).await;
        assert_eq!(
            html,
            "<p class=\"aviso-error\" role=\"alert\">No hay forma de hacer el sorteo con esas restricciones. Quita alguna e inténtalo de nuevo.</p>"
        );
    }

    #[tokio::test]
    async fn htmx_success_returns_a_client_redirect_header() {
        let app = test_app(None).await;

        let response = app
            .oneshot(post_game_htmx_request(
                "nombre=Ana&nombre=Beto&nombre=Carla",
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let redirect = response
            .headers()
            .get("hx-redirect")
            .and_then(|value| value.to_str().ok())
            .expect("hx-redirect header");
        assert!(redirect.starts_with("/partida/"));
        assert!(body_text(response).await.is_empty());
    }

    #[tokio::test]
    async fn restrictions_are_symmetric_and_never_used_in_either_direction() {
        let app = test_app(None).await;

        let response = app
            .clone()
            .oneshot(post_game_request(
                "nombre=Ana&nombre=Beto&nombre=Carla&nombre=David&prohibido_0=Beto",
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .expect("location")
            .to_owned();

        let response = app
            .clone()
            .oneshot(get_request(&location))
            .await
            .expect("response");
        let results_html = body_text(response).await;
        let tokens = extract_tokens(&results_html);
        let names = ["Ana", "Beto", "Carla", "David"];
        assert_eq!(tokens.len(), names.len());

        for (index, token) in tokens.iter().enumerate() {
            let response = app
                .clone()
                .oneshot(get_request(&format!("/regalo/{token}")))
                .await
                .expect("response");
            let target = extract_target(&body_text(response).await);
            let is_forbidden = (names[index] == "Ana" && target == "Beto")
                || (names[index] == "Beto" && target == "Ana");
            assert!(!is_forbidden, "forbidden pair was assigned");
        }
    }

    #[tokio::test]
    async fn unknown_restriction_names_return_bad_request_and_keep_names() {
        let app = test_app(None).await;

        let response = app
            .clone()
            .oneshot(post_game_request(
                "nombre=Ana&nombre=Beto&nombre=Carla&prohibido_0=Desconocida",
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let html = body_text(response).await;
        assert!(html.contains("role=\"alert\""));
        assert!(html.contains("Hay una restricción con un nombre que no está en el sorteo."));
        for name in ["Ana", "Beto", "Carla"] {
            assert!(html.contains(&format!("value=\"{name}\"")));
        }

        let response = app
            .oneshot(post_game_request(
                "nombre=Ana&nombre=Beto&nombre=Carla&prohibido_x=Beto",
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(
            body_text(response)
                .await
                .contains("Las restricciones del formulario no son válidas.")
        );
    }

    #[tokio::test]
    async fn impossible_restrictions_show_error_and_keep_names_and_restrictions() {
        let app = test_app(None).await;

        let response = app
            .oneshot(post_game_request(
                "nombre=Ana&nombre=Beto&nombre=Carla&prohibido_0=Beto&prohibido_0=Carla&prohibido_1=Carla",
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let html = body_text(response).await;
        assert!(html.contains("role=\"alert\""));
        assert!(html.contains("No hay forma de hacer el sorteo con esas restricciones."));
        for name in ["Ana", "Beto", "Carla"] {
            assert!(html.contains(&format!("value=\"{name}\"")));
        }
        assert!(html.contains("name=\"prohibido_0\" value=\"Beto\""));
        assert!(html.contains("name=\"prohibido_0\" value=\"Carla\""));
        assert!(html.contains("name=\"prohibido_1\" value=\"Carla\""));
        assert!(html.contains("Evita a Beto, Carla"));
    }

    #[tokio::test]
    async fn unknown_game_and_token_return_not_found_page() {
        let app = test_app(None).await;

        let response = app
            .clone()
            .oneshot(get_request("/partida/no-existe"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert!(
            body_text(response)
                .await
                .contains("No encontramos este enlace")
        );

        let response = app
            .clone()
            .oneshot(get_request("/regalo/no-existe"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        for uri in [
            "/partida/00000000-0000-4000-8000-000000000000",
            "/regalo/00000000-0000-4000-8000-000000000000",
        ] {
            let response = app
                .clone()
                .oneshot(get_request(uri))
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
        }
    }

    #[tokio::test]
    async fn pages_include_footer_with_author_and_repository_link() {
        let app = test_app(None).await;

        let response = app.oneshot(get_request("/")).await.expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let html = body_text(response).await;
        assert!(html.contains("<footer class=\"pie\">"));
        assert!(html.contains("© 2026 Alejandro Ramos Peña"));
        assert!(html.contains("href=\"https://github.com/Alexrp02/amigo-invisible\""));
        assert!(html.contains("aria-label=\"Código en GitHub\""));
    }

    #[tokio::test]
    async fn static_assets_are_served_with_their_content_types() {
        let app = test_app(None).await;

        let response = app
            .clone()
            .oneshot(get_request("/estaticos/estilo.css"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE),
            Some(&HeaderValue::from_static("text/css; charset=utf-8"))
        );

        let response = app
            .clone()
            .oneshot(get_request("/estaticos/app.js"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE),
            Some(&HeaderValue::from_static("text/javascript; charset=utf-8"))
        );

        let response = app
            .clone()
            .oneshot(get_request("/estaticos/restricciones.js"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE),
            Some(&HeaderValue::from_static("text/javascript; charset=utf-8"))
        );

        let response = app
            .oneshot(get_request("/estaticos/htmx.min.js"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE),
            Some(&HeaderValue::from_static("text/javascript; charset=utf-8"))
        );
    }
}

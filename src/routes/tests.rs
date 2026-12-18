use std::str::FromStr;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderValue, Method, Request, StatusCode, header};
use axum::response::Response;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use tower::ServiceExt;

use super::{AppState, router};
use crate::db;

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

#[tokio::test]
async fn robots_txt_disallows_crawling_private_pages() {
    let app = test_app(None).await;

    let response = app
        .oneshot(get_request("/robots.txt"))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE),
        Some(&HeaderValue::from_static("text/plain; charset=utf-8"))
    );
    let body = body_text(response).await;
    assert!(body.contains("Disallow: /partida/"));
    assert!(body.contains("Disallow: /regalo/"));
}

#[tokio::test]
async fn home_page_declares_canonical_structured_data_and_favicon() {
    let app = test_app(Some("https://regalos.example".to_owned())).await;

    let response = app.oneshot(get_request("/")).await.expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let html = body_text(response).await;
    assert!(html.contains("rel=\"icon\" href=\"/favicon.ico\""));
    assert!(html.contains("rel=\"canonical\" href=\"https://regalos.example/\""));
    assert!(html.contains("type=\"application/ld+json\""));
    assert!(html.contains("\"@type\":\"WebSite\""));
    assert!(html.contains("\"url\":\"https://regalos.example/\""));
}

#[tokio::test]
async fn sitemap_lists_only_the_public_home_page() {
    let app = test_app(Some("https://regalos.example".to_owned())).await;

    let response = app
        .oneshot(get_request("/sitemap.xml"))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE),
        Some(&HeaderValue::from_static("application/xml; charset=utf-8"))
    );
    let body = body_text(response).await;
    assert!(body.contains("<loc>https://regalos.example/</loc>"));
    assert!(!body.contains("/partida/"));
    assert!(!body.contains("/regalo/"));
}

#[tokio::test]
async fn favicon_is_served_as_an_icon() {
    let app = test_app(None).await;

    let response = app
        .oneshot(get_request("/favicon.ico"))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE),
        Some(&HeaderValue::from_static("image/x-icon"))
    );
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    assert!(bytes.starts_with(&[0, 0, 1, 0]));
}

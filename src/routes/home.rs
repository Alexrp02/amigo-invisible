use axum::extract::State;
use axum::http::HeaderMap;
use maud::Html;

use super::AppState;
use crate::ui::{self, HomeView};

pub(super) async fn home(State(state): State<AppState>, headers: HeaderMap) -> Html {
    let base_url = state.public_base_url(&headers);
    ui::home_page(&HomeView::initial(), &base_url)
}

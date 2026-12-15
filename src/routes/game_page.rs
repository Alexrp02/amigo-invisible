use axum::extract::{Path, State};
use axum::http::HeaderMap;
use maud::Html;

use super::AppState;
use super::shared::AppError;
use crate::db;
use crate::ids::GameId;
use crate::ui::{self, PlayerLinkView};

pub(super) async fn game_page(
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

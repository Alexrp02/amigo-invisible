use axum::extract::{Path, State};
use maud::Html;

use super::AppState;
use super::shared::AppError;
use crate::db;
use crate::ids::AssignmentToken;
use crate::ui::{self, GiftView};

pub(super) async fn gift_page(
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

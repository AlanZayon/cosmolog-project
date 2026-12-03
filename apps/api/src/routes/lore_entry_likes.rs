use axum::extract::{Path, State};
use axum::Json;
use serde::Serialize;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::domain::codex::{self, LoreEntry};
use crate::domain::universes;
use crate::domain::{activity_notifications, lore_entry_likes};
use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct LikedResponse {
    pub liked: bool,
}

async fn published_entry(pool: &sqlx::PgPool, id: Uuid) -> Result<LoreEntry, AppError> {
    let entry = codex::find_entry_by_id(pool, id)
        .await
        .map_err(AppError::from_db)?
        .ok_or(AppError::NotFound)?;
    if entry.publish_state != "published" {
        return Err(AppError::NotFound);
    }
    Ok(entry)
}

pub async fn like_status(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<LikedResponse>, AppError> {
    let _entry = published_entry(&state.pool, id).await?;
    let liked = lore_entry_likes::has_like(&state.pool, id, user.user_id)
        .await
        .map_err(AppError::from_db)?;
    Ok(Json(LikedResponse { liked }))
}

pub async fn toggle_like(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<LikedResponse>, AppError> {
    let entry = published_entry(&state.pool, id).await?;
    let liked = lore_entry_likes::has_like(&state.pool, id, user.user_id)
        .await
        .map_err(AppError::from_db)?;
    if liked {
        lore_entry_likes::delete_like(&state.pool, id, user.user_id)
            .await
            .map_err(AppError::from_db)?;
        return Ok(Json(LikedResponse { liked: false }));
    }

    let newly_liked = lore_entry_likes::insert_like(&state.pool, id, user.user_id)
        .await
        .map_err(AppError::from_db)?;
    if newly_liked {
        let universe = universes::find_by_id(&state.pool, entry.universe_id)
            .await
            .map_err(AppError::from_db)?
            .ok_or(AppError::NotFound)?;
        let delivered = activity_notifications::insert_lore_entry_liked(
            &state.pool,
            universe.owner_id,
            user.user_id,
            entry.id,
            entry.universe_id,
        )
        .await
        .map_err(AppError::from_db)?;
        activity_notifications::deliver_optional(
            &state.pool,
            &state.activity_notification_events,
            delivered,
        )
        .await;
    }

    Ok(Json(LikedResponse { liked: true }))
}

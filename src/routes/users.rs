use axum::{
    Json,
    extract::{Path, State},
};

use crate::error::ApiError;
use crate::models::{PluginSummary, UserFullResponse, UserProfile, summarize_author_plugins};
use crate::routes::AppState;

pub async fn user_profile(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<UserProfile>, ApiError> {
    let user = state.client.fetch_user(id).await?;
    Ok(Json(user))
}

pub async fn user_plugins(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let plugins: Vec<PluginSummary> = state.client.fetch_user_plugins(id).await?;
    let stats = summarize_author_plugins(&plugins);
    Ok(Json(serde_json::json!({
        "user_id": id,
        "count": plugins.len(),
        "stats": stats,
        "data": plugins
    })))
}

pub async fn user_full(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<UserFullResponse>, ApiError> {
    let (user_res, plugins_res) = tokio::join!(
        state.client.fetch_user(id),
        state.client.fetch_user_plugins(id)
    );
    let user = user_res?;
    let plugins = plugins_res?;
    let stats = summarize_author_plugins(&plugins);
    Ok(Json(UserFullResponse {
        user,
        stats,
        plugins,
    }))
}

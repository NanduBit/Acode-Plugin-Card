use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;

use crate::client::validate_plugin_id;
use crate::error::ApiError;
use crate::models::{CommentItem, CommentsResponse, PaginationInfo, summarize_comments};
use crate::routes::AppState;

#[derive(Debug, Default, Deserialize)]
pub struct CommentsParams {
    pub page: Option<usize>,
    pub limit: Option<usize>,
    #[serde(default)]
    pub all: bool,
    pub vote: Option<String>,
    pub has_reply: Option<bool>,
    pub q: Option<String>,
}

pub async fn plugin_comments(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<CommentsParams>,
) -> Result<Json<CommentsResponse>, ApiError> {
    validate_plugin_id(&id)?;

    let vote_filter: Option<i32> = match params.vote.as_deref().map(|s| s.to_ascii_lowercase()) {
        None => None,
        Some(s) if s.is_empty() || s == "all" => None,
        Some(s) if s == "up" || s == "1" => Some(1),
        Some(s) if s == "down" || s == "-1" => Some(-1),
        Some(s) if s == "neutral" || s == "0" => Some(0),
        Some(other) => {
            return Err(ApiError::bad_request(format!(
                "Invalid vote filter '{other}'. Allowed: up, down, neutral, 1, -1, 0, all"
            )));
        }
    };

    let (mut items, page, limit, has_more) = if params.all {
        let (all, truncated) = state.client.fetch_all_comments(&id, 15).await?;
        let count = all.len();
        (all, 1, count.max(1), truncated)
    } else {
        let page = params.page.unwrap_or(1).max(1);
        let limit = params.limit.unwrap_or(50).clamp(1, 200);
        let rows = state.client.fetch_comments_page(&id, page, limit).await?;
        let more = rows.len() == limit;
        (rows, page, limit, more)
    };

    if let Some(vf) = vote_filter {
        items.retain(|c| c.vote == vf);
    }
    if let Some(hr) = params.has_reply {
        items.retain(|c| c.has_reply == hr);
    }
    if let Some(q) = params.q.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty()) {
        items.retain(|c| {
            c.comment.to_ascii_lowercase().contains(&q)
                || c.user_name.as_deref().unwrap_or("").to_ascii_lowercase().contains(&q)
                || c.author_reply.as_deref().unwrap_or("").to_ascii_lowercase().contains(&q)
        });
    }

    let summary = summarize_comments(&items);
    let returned = items.len();

    Ok(Json(CommentsResponse {
        plugin_id: id,
        summary,
        pagination: PaginationInfo {
            page,
            limit,
            returned,
            has_more,
            total: None,
        },
        data: items,
    }))
}

pub async fn single_comment(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<CommentItem>, ApiError> {
    let item = state.client.fetch_single_comment(id).await?;
    Ok(Json(item))
}

use axum::{
    Json,
    extract::{Path, Query, State},
    response::Response,
};
use serde::Deserialize;

use crate::client::validate_asset_filename;
use crate::error::ApiError;
use crate::models::{HomeSpotlightResponse, build_deep_catalog_breakdown};
use crate::routes::AppState;
use crate::routes::plugins::asset_to_response;

#[derive(Debug, Default, Deserialize)]
pub struct IosParam {
    #[serde(default)]
    pub ios: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct StatsParam {
    #[serde(default)]
    pub deep: bool,
    #[serde(default)]
    pub ios: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct FaqParams {
    pub platform: Option<String>,
    pub categories: Option<bool>,
    pub id: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct SponsorParams {
    pub scope: Option<String>,
    pub page: Option<usize>,
    pub limit: Option<usize>,
}

pub async fn upstream_status(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let base = state.client.base_url();
    let status_url = format!("{base}/api/status");
    let time_url = format!("{base}/api/server-time");
    let tg_url = format!("{base}/api/telegram-members-count");

    let (status, time, telegram) = tokio::join!(
        state
            .client
            .get_json_cached("meta:upstream_status".to_string(), &status_url),
        state
            .client
            .get_json_cached("meta:server_time".to_string(), &time_url),
        state
            .client
            .get_json_cached("meta:telegram_members".to_string(), &tg_url),
    );

    Ok(Json(serde_json::json!({
        "upstream": base,
        "status": status.unwrap_or(serde_json::Value::Null),
        "server_time": time.ok().and_then(|v| v.get("time").cloned()).unwrap_or(serde_json::Value::Null),
        "telegram": telegram.unwrap_or(serde_json::Value::Null),
    })))
}

pub async fn marketplace_stats(
    State(state): State<AppState>,
    Query(params): Query<StatsParam>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let counts = state.client.fetch_all_counts(params.ios).await?;
    if !params.deep {
        return Ok(Json(serde_json::json!({
            "counts": counts
        })));
    }
    let catalog = state.client.fetch_full_catalog(params.ios).await?;
    let breakdown = build_deep_catalog_breakdown(&catalog);
    Ok(Json(serde_json::json!({
        "counts": counts,
        "breakdown": breakdown
    })))
}

pub async fn home_spotlight(
    State(state): State<AppState>,
    Query(params): Query<IosParam>,
) -> Result<Json<HomeSpotlightResponse>, ApiError> {
    let data = state.client.fetch_home_spotlight(params.ios).await?;
    Ok(Json(data))
}

pub async fn plugin_schema(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let url = format!("{}/schema/plugin/v0.1.0.json", state.client.base_url());
    let data = state
        .client
        .get_json_cached("meta:schema:plugin:0.1.0".to_string(), &url)
        .await?;
    Ok(Json(data))
}

pub async fn team(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let url = format!("{}/api/team", state.client.base_url());
    let data = state
        .client
        .get_json_cached("meta:team".to_string(), &url)
        .await?;
    Ok(Json(data))
}

pub async fn faqs(
    State(state): State<AppState>,
    Query(params): Query<FaqParams>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut qs = Vec::new();
    if let Some(p) = &params.platform {
        if !matches!(p.as_str(), "android" | "ios" | "both") {
            return Err(ApiError::bad_request(format!(
                "Invalid platform '{p}'. Allowed: android, ios, both"
            )));
        }
        qs.push(format!("platform={}", urlencoding::encode(p)));
    }
    if params.categories.unwrap_or(true) && params.id.is_none() {
        qs.push("categories=1".to_string());
    }
    if let Some(id) = &params.id {
        qs.push(format!("id={}", urlencoding::encode(id)));
    }

    let suffix = if qs.is_empty() {
        String::new()
    } else {
        format!("?{}", qs.join("&"))
    };
    let url = format!("{}/api/faqs{suffix}", state.client.base_url());
    let data = state
        .client
        .get_json_cached(format!("meta:faqs:{suffix}"), &url)
        .await?;
    Ok(Json(data))
}

pub async fn sponsors(
    State(state): State<AppState>,
    Query(params): Query<SponsorParams>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let scope = params.scope.unwrap_or_else(|| "active".to_string());
    if !matches!(scope.as_str(), "active" | "expired") {
        return Err(ApiError::bad_request(format!(
            "Invalid sponsor scope '{scope}'. Allowed: active, expired"
        )));
    }
    let page = params.page.unwrap_or(1).max(1);
    let limit = params.limit.unwrap_or(50).clamp(1, 200);
    let qs = format!("scope={scope}&page={page}&limit={limit}");
    let url = format!("{}/api/sponsors?{qs}", state.client.base_url());
    let data = state
        .client
        .get_json_cached(format!("meta:sponsors:{qs}"), &url)
        .await?;
    Ok(Json(data))
}

pub async fn top_sponsor(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let url = format!("{}/api/sponsors/top", state.client.base_url());
    let data = state
        .client
        .get_json_cached("meta:sponsors:top".to_string(), &url)
        .await?;
    Ok(Json(data))
}

pub async fn sponsor_image(
    State(state): State<AppState>,
    Path(filename): Path<String>,
) -> Result<Response, ApiError> {
    validate_asset_filename(&filename)?;
    let url = format!(
        "{}/sponsor/image/{}",
        state.client.base_url(),
        urlencoding::encode(&filename)
    );
    let asset = state.client.get_asset_cached(&url).await?;
    Ok(asset_to_response(&asset, "public, max-age=86400"))
}

pub async fn og_plugins(State(state): State<AppState>) -> Result<Response, ApiError> {
    let url = format!("{}/og/plugins.png", state.client.base_url());
    let asset = state.client.get_asset_cached(&url).await?;
    Ok(asset_to_response(&asset, "public, max-age=86400"))
}

pub async fn og_default(State(state): State<AppState>) -> Result<Response, ApiError> {
    let url = format!("{}/og/default.png", state.client.base_url());
    let asset = state.client.get_asset_cached(&url).await?;
    Ok(asset_to_response(&asset, "public, max-age=86400"))
}

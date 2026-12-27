use std::collections::BTreeMap;

use axum::{
    Json,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

use crate::client::{ListPluginsQuery, validate_plugin_id};
use crate::error::ApiError;
use crate::models::{
    AssetDataResponse, CatalogCounts, CheckUpdateResponse, KeywordCount, PaginationInfo,
    PluginDetail, PluginFullResponse, PluginListResponse, PluginStats, PluginSummary,
    UpstreamAsset, summarize_comments,
};
use crate::routes::AppState;

const ALLOWED_ORDERS: &[&str] = &[
    "popular",
    "trending",
    "downloads",
    "rating",
    "updated",
    "newest",
    "name",
];

#[derive(Debug, Default, Deserialize)]
pub struct PluginListParams {
    #[serde(alias = "name")]
    pub q: Option<String>,
    pub mode: Option<String>,
    #[serde(alias = "orderBy", alias = "sort")]
    pub order_by: Option<String>,
    pub page: Option<usize>,
    pub limit: Option<usize>,
    pub price: Option<String>,
    #[serde(alias = "editor")]
    pub supported_editor: Option<String>,
    #[serde(alias = "user_id", alias = "author_id")]
    pub user: Option<String>,
    #[serde(default)]
    pub ios: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct AllPluginsParams {
    pub q: Option<String>,
    pub price: Option<String>,
    #[serde(alias = "editor")]
    pub supported_editor: Option<String>,
    pub keyword: Option<String>,
    pub license: Option<String>,
    pub author_verified: Option<bool>,
    #[serde(alias = "orderBy", alias = "sort")]
    pub order_by: Option<String>,
    #[serde(default)]
    pub ios: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct CountParams {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    #[serde(default)]
    pub ios: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct KeywordParams {
    pub limit: Option<usize>,
    pub q: Option<String>,
    #[serde(default)]
    pub ios: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct FullPluginParams {
    #[serde(default)]
    pub include_icon: bool,
    #[serde(default)]
    pub include_author_plugins: bool,
    #[serde(default)]
    pub all_comments: bool,
    pub comments_limit: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
pub struct OgParams {
    pub v: Option<String>,
    pub r: Option<String>,
}

fn normalize_order(raw: Option<String>, fallback: &str) -> Result<String, ApiError> {
    let val = raw.unwrap_or_else(|| fallback.to_string()).to_ascii_lowercase();
    if ALLOWED_ORDERS.contains(&val.as_str()) {
        Ok(val)
    } else {
        Err(ApiError::bad_request(format!(
            "Invalid order_by '{val}'. Allowed: {}",
            ALLOWED_ORDERS.join(", ")
        )))
    }
}

fn normalize_price(raw: Option<String>) -> Result<Option<String>, ApiError> {
    match raw.map(|s| s.to_ascii_lowercase()) {
        None => Ok(None),
        Some(s) if s == "all" || s.is_empty() => Ok(None),
        Some(s) if matches!(s.as_str(), "free" | "paid") => Ok(Some(s)),
        Some(s) => Err(ApiError::bad_request(format!(
            "Invalid price filter '{s}'. Allowed: all, free, paid"
        ))),
    }
}

fn normalize_editor(raw: Option<String>) -> Result<Option<String>, ApiError> {
    match raw.map(|s| s.to_ascii_lowercase()) {
        None => Ok(None),
        Some(s) if s.is_empty() => Ok(None),
        Some(s) if matches!(s.as_str(), "all" | "cm" | "ace") => Ok(Some(s)),
        Some(s) => Err(ApiError::bad_request(format!(
            "Invalid supported_editor '{s}'. Allowed: all, cm, ace"
        ))),
    }
}

async fn run_list(
    state: &AppState,
    params: PluginListParams,
    forced_order: Option<&str>,
) -> Result<Json<PluginListResponse>, ApiError> {
    let page = params.page.unwrap_or(1).max(1);
    let limit = params.limit.unwrap_or(20).clamp(1, 1000);
    let order_by = match forced_order {
        Some(o) => o.to_string(),
        None => normalize_order(params.order_by, "popular")?,
    };
    let price = normalize_price(params.price)?;
    let supported_editor = normalize_editor(params.supported_editor)?;

    let q = match (params.mode, params.q) {
        (Some(mode), _) if !mode.trim().is_empty() => {
            Some(format!("mode:{}", mode.trim().trim_start_matches("mode:")))
        }
        (_, Some(text)) if !text.trim().is_empty() => Some(text.trim().to_string()),
        _ => None,
    };

    let data = state
        .client
        .list_plugins(&ListPluginsQuery {
            q,
            order_by: Some(order_by),
            page,
            limit,
            price,
            supported_editor,
            user: params.user.filter(|u| !u.trim().is_empty()),
            ios: params.ios,
        })
        .await?;

    let returned = data.len();
    Ok(Json(PluginListResponse {
        pagination: PaginationInfo {
            page,
            limit,
            returned,
            has_more: returned == limit,
            total: None,
        },
        data,
    }))
}

pub async fn list_plugins(
    State(state): State<AppState>,
    Query(params): Query<PluginListParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    run_list(&state, params, None).await
}

pub async fn popular_plugins(
    State(state): State<AppState>,
    Query(params): Query<PluginListParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    run_list(&state, params, Some("popular")).await
}

pub async fn trending_plugins(
    State(state): State<AppState>,
    Query(params): Query<PluginListParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    run_list(&state, params, Some("trending")).await
}

pub async fn newest_plugins(
    State(state): State<AppState>,
    Query(params): Query<PluginListParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    run_list(&state, params, Some("newest")).await
}

pub async fn top_rated_plugins(
    State(state): State<AppState>,
    Query(params): Query<PluginListParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    run_list(&state, params, Some("rating")).await
}

pub async fn most_downloaded_plugins(
    State(state): State<AppState>,
    Query(params): Query<PluginListParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    run_list(&state, params, Some("downloads")).await
}

pub async fn recently_updated_plugins(
    State(state): State<AppState>,
    Query(params): Query<PluginListParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    run_list(&state, params, Some("updated")).await
}

pub async fn plugins_by_mode(
    State(state): State<AppState>,
    Path(mode): Path<String>,
    Query(mut params): Query<PluginListParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    params.mode = Some(mode);
    run_list(&state, params, None).await
}

pub async fn all_plugins(
    State(state): State<AppState>,
    Query(params): Query<AllPluginsParams>,
) -> Result<Json<PluginListResponse>, ApiError> {
    let price = normalize_price(params.price)?;
    let editor = normalize_editor(params.supported_editor)?;
    let order = normalize_order(params.order_by, "popular")?;
    let q_lower = params.q.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());
    let kw_lower = params.keyword.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());
    let lic_lower = params.license.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());

    let catalog = state.client.fetch_full_catalog(params.ios).await?;
    let mut filtered: Vec<PluginSummary> = catalog
        .iter()
        .filter(|p| {
            if let Some(pr) = &price {
                if pr == "free" && !p.is_free {
                    return false;
                }
                if pr == "paid" && p.is_free {
                    return false;
                }
            }
            if let Some(ed) = &editor
                && ed != "all"
            {
                let pe = p.supported_editor.as_deref().unwrap_or("");
                if pe != ed && pe != "all" {
                    return false;
                }
            }
            if let Some(ver) = params.author_verified
                && p.author_verified != ver
            {
                return false;
            }
            if let Some(kw) = &kw_lower
                && !p.keywords.iter().any(|k| k.to_ascii_lowercase() == *kw)
            {
                return false;
            }
            if let Some(lic) = &lic_lower
                && !p
                    .license
                    .as_deref()
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .contains(lic)
            {
                return false;
            }
            if let Some(q) = &q_lower {
                let hay_name = p.name.to_ascii_lowercase();
                let hay_id = p.id.to_ascii_lowercase();
                let hay_author = p.author.as_deref().unwrap_or("").to_ascii_lowercase();
                let matched_kw = p.keywords.iter().any(|k| k.to_ascii_lowercase().contains(q));
                if !hay_name.contains(q)
                    && !hay_id.contains(q)
                    && !hay_author.contains(q)
                    && !matched_kw
                {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();

    match order.as_str() {
        "downloads" => filtered.sort_by(|a, b| b.downloads.cmp(&a.downloads)),
        "rating" => filtered.sort_by(|a, b| {
            let sa = (a.votes_up as f64 + 1.0) / (a.votes_total as f64 + 2.0);
            let sb = (b.votes_up as f64 + 1.0) / (b.votes_total as f64 + 2.0);
            sb.total_cmp(&sa).then_with(|| b.votes_up.cmp(&a.votes_up))
        }),
        "updated" => filtered.sort_by(|a, b| {
            let da = a.package_updated_at.as_deref().or(a.created_at.as_deref()).unwrap_or("");
            let db = b.package_updated_at.as_deref().or(b.created_at.as_deref()).unwrap_or("");
            db.cmp(da)
        }),
        "newest" => filtered.sort_by(|a, b| {
            b.created_at.as_deref().unwrap_or("").cmp(a.created_at.as_deref().unwrap_or(""))
        }),
        "name" => filtered.sort_by(|a, b| {
            a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase())
        }),
        // "popular" and "trending" keep the upstream catalog ordering.
        _ => {}
    }

    let total = filtered.len();
    Ok(Json(PluginListResponse {
        pagination: PaginationInfo {
            page: 1,
            limit: total.max(1),
            returned: total,
            has_more: false,
            total: Some(total),
        },
        data: filtered,
    }))
}

pub async fn plugin_count(
    State(state): State<AppState>,
    Query(params): Query<CountParams>,
) -> Result<Json<serde_json::Value>, ApiError> {
    match params.kind.as_deref() {
        Some("free") => {
            let count = state.client.fetch_count(Some("free"), params.ios).await?;
            Ok(Json(serde_json::json!({ "type": "free", "count": count })))
        }
        Some("paid") => {
            let count = state.client.fetch_count(Some("paid"), params.ios).await?;
            Ok(Json(serde_json::json!({ "type": "paid", "count": count })))
        }
        Some("all") | None => {
            let counts: CatalogCounts = state.client.fetch_all_counts(params.ios).await?;
            Ok(Json(serde_json::to_value(counts).unwrap_or_default()))
        }
        Some(other) => Err(ApiError::bad_request(format!(
            "Invalid type '{other}'. Allowed: all, free, paid"
        ))),
    }
}

pub async fn plugin_keywords(
    State(state): State<AppState>,
    Query(params): Query<KeywordParams>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let catalog = state.client.fetch_full_catalog(params.ios).await?;
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for p in catalog.iter() {
        let mut seen = std::collections::HashSet::new();
        for kw in &p.keywords {
            let norm = kw.to_ascii_lowercase();
            if seen.insert(norm.clone()) {
                *counts.entry(norm).or_insert(0) += 1;
            }
        }
    }

    let q_lower = params.q.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());
    let mut list: Vec<KeywordCount> = counts
        .into_iter()
        .filter(|(k, _)| q_lower.as_deref().is_none_or(|q| k.contains(q)))
        .map(|(keyword, count)| KeywordCount { keyword, count })
        .collect();
    list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.keyword.cmp(&b.keyword)));

    let total_unique = list.len();
    let limit = params.limit.unwrap_or(100).clamp(1, 2000);
    list.truncate(limit);

    Ok(Json(serde_json::json!({
        "total_unique_keywords": total_unique,
        "returned": list.len(),
        "data": list
    })))
}

pub async fn plugin_detail(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PluginDetail>, ApiError> {
    validate_plugin_id(&id)?;
    let detail = state.client.fetch_plugin_detail(&id).await?;
    Ok(Json(detail))
}

pub async fn plugin_full(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<FullPluginParams>,
) -> Result<Json<PluginFullResponse>, ApiError> {
    validate_plugin_id(&id)?;
    let comments_limit = params.comments_limit.unwrap_or(100).clamp(1, 200);
    let icon_url = format!(
        "{}/plugin-icon/{}",
        state.client.base_url(),
        urlencoding::encode(&id)
    );

    // Fire primary upstream requests concurrently for minimal latency.
    let detail_fut = state.client.fetch_plugin_detail(&id);
    let stats_fut = state.client.fetch_plugin_stats(&id);
    let comments_fut = async {
        if params.all_comments {
            state.client.fetch_all_comments(&id, 10).await
        } else {
            state
                .client
                .fetch_comments_page(&id, 1, comments_limit)
                .await
                .map(|c| {
                    let truncated = c.len() == comments_limit;
                    (c, truncated)
                })
        }
    };
    let icon_fut = async {
        if params.include_icon {
            state.client.get_asset_cached(&icon_url).await.ok()
        } else {
            None
        }
    };

    let (detail_res, stats_res, comments_res, icon_opt) =
        tokio::join!(detail_fut, stats_fut, comments_fut, icon_fut);

    let detail = detail_res?;
    let stats = stats_res.ok();
    let (comments, comments_truncated) = comments_res.unwrap_or_default();
    let reviews = summarize_comments(&comments);
    let icon_data = icon_opt.map(|asset| asset.to_data_response(Some(id.clone())));

    let (author, author_plugins) = if let Some(uid) = detail.summary.user_id {
        let user_fut = state.client.fetch_user(uid);
        let plugins_fut = async {
            if params.include_author_plugins {
                state.client.fetch_user_plugins(uid).await.ok()
            } else {
                None
            }
        };
        let (u, ps) = tokio::join!(user_fut, plugins_fut);
        (u.ok(), ps)
    } else {
        (None, None)
    };

    Ok(Json(PluginFullResponse {
        plugin: detail,
        stats,
        author,
        reviews,
        comments,
        comments_truncated,
        icon_data,
        author_plugins,
    }))
}

pub async fn plugin_description(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    validate_plugin_id(&id)?;
    let description = state.client.fetch_plugin_description(&id).await?;
    Ok(Json(serde_json::json!({
        "id": id,
        "description": description,
        "length": description.as_ref().map(|d| d.len()).unwrap_or(0)
    })))
}

pub async fn plugin_changelog(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    validate_plugin_id(&id)?;
    let detail = state.client.fetch_plugin_detail(&id).await?;
    Ok(Json(serde_json::json!({
        "id": detail.summary.id,
        "version": detail.summary.version,
        "package_updated_at": detail.summary.package_updated_at,
        "changelogs": detail.changelogs,
        "length": detail.changelogs.as_ref().map(|c| c.len()).unwrap_or(0)
    })))
}

pub async fn plugin_contributors(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    validate_plugin_id(&id)?;
    let detail = state.client.fetch_plugin_detail(&id).await?;
    Ok(Json(serde_json::json!({
        "id": detail.summary.id,
        "count": detail.contributors.len(),
        "contributors": detail.contributors
    })))
}

pub async fn plugin_stats(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PluginStats>, ApiError> {
    validate_plugin_id(&id)?;
    let stats = state.client.fetch_plugin_stats(&id).await?;
    Ok(Json(stats))
}

pub async fn check_update(
    State(state): State<AppState>,
    Path((id, version)): Path<(String, String)>,
) -> Result<Json<CheckUpdateResponse>, ApiError> {
    validate_plugin_id(&id)?;
    let res = state.client.fetch_check_update(&id, &version).await?;
    Ok(Json(res))
}

pub fn asset_to_response(asset: &UpstreamAsset, fallback_cache_control: &str) -> Response {
    let mut headers = HeaderMap::new();
    if let Ok(v) = HeaderValue::from_str(&asset.content_type) {
        headers.insert(header::CONTENT_TYPE, v);
    }
    let cc = asset
        .cache_control
        .as_deref()
        .filter(|s| !s.is_empty() && !s.contains("max-age=0"))
        .unwrap_or(fallback_cache_control);
    if let Ok(v) = HeaderValue::from_str(cc) {
        headers.insert(header::CACHE_CONTROL, v);
    }
    if let Some(etag) = &asset.etag
        && let Ok(v) = HeaderValue::from_str(etag)
    {
        headers.insert(header::ETAG, v);
    }
    if let Some(lm) = &asset.last_modified
        && let Ok(v) = HeaderValue::from_str(lm)
    {
        headers.insert(header::LAST_MODIFIED, v);
    }
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );

    (StatusCode::OK, headers, asset.bytes.clone()).into_response()
}

pub async fn plugin_icon(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    validate_plugin_id(&id)?;
    let url = format!(
        "{}/plugin-icon/{}",
        state.client.base_url(),
        urlencoding::encode(&id)
    );
    let asset = state.client.get_asset_cached(&url).await?;
    Ok(asset_to_response(&asset, "public, max-age=3600"))
}

pub async fn plugin_icon_data(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<AssetDataResponse>, ApiError> {
    validate_plugin_id(&id)?;
    let url = format!(
        "{}/plugin-icon/{}",
        state.client.base_url(),
        urlencoding::encode(&id)
    );
    let asset = state.client.get_asset_cached(&url).await?;
    Ok(Json(asset.to_data_response(Some(id))))
}

fn build_og_url(base_url: &str, id: &str, params: &OgParams) -> String {
    let mut url = format!("{base_url}/og/plugin/{}.png", urlencoding::encode(id));
    let mut qs = Vec::new();
    if let Some(v) = &params.v {
        qs.push(format!("v={}", urlencoding::encode(v)));
    }
    if let Some(r) = &params.r {
        qs.push(format!("r={}", urlencoding::encode(r)));
    }
    if !qs.is_empty() {
        url.push('?');
        url.push_str(&qs.join("&"));
    }
    url
}

pub async fn plugin_og(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<OgParams>,
) -> Result<Response, ApiError> {
    validate_plugin_id(&id)?;
    let url = build_og_url(state.client.base_url(), &id, &params);
    let asset = state.client.get_asset_cached(&url).await?;
    Ok(asset_to_response(&asset, "public, max-age=86400"))
}

pub async fn plugin_og_data(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<OgParams>,
) -> Result<Json<AssetDataResponse>, ApiError> {
    validate_plugin_id(&id)?;
    let url = build_og_url(state.client.base_url(), &id, &params);
    let asset = state.client.get_asset_cached(&url).await?;
    Ok(Json(asset.to_data_response(Some(id))))
}

pub async fn plugin_badge(
    State(state): State<AppState>,
    Path((id, metric)): Path<(String, String)>,
) -> Result<Response, ApiError> {
    validate_plugin_id(&id)?;
    let clean = metric
        .trim_end_matches(".svg")
        .to_ascii_lowercase();
    if !matches!(clean.as_str(), "downloads" | "rating" | "version" | "updated") {
        return Err(ApiError::bad_request(format!(
            "Invalid badge metric '{metric}'. Allowed: downloads, rating, version, updated"
        )));
    }
    let url = format!(
        "{}/api/plugin-stats/{}/{clean}.svg",
        state.client.base_url(),
        urlencoding::encode(&id)
    );
    let asset = state.client.get_asset_cached(&url).await?;
    Ok(asset_to_response(&asset, "public, max-age=300"))
}

pub async fn plugin_download(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    validate_plugin_id(&id)?;
    let resp = state.client.fetch_free_plugin_zip(&id).await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/zip"),
    );
    if let Ok(cd) = HeaderValue::from_str(&format!("attachment; filename=\"{id}.zip\"")) {
        headers.insert(header::CONTENT_DISPOSITION, cd);
    }
    if let Some(len) = resp.headers().get(header::CONTENT_LENGTH) {
        headers.insert(header::CONTENT_LENGTH, len.clone());
    }
    let stream = resp.bytes_stream();
    Ok((StatusCode::OK, headers, Body::from_stream(stream)).into_response())
}

use std::sync::Arc;
use std::time::Duration;

use http::{HeaderMap, HeaderValue, StatusCode, header};
use reqwest::Client;
use serde::de::DeserializeOwned;

use crate::cache::AppCache;
use crate::config::Config;
use crate::error::ApiError;
use crate::models::{
    CatalogCounts, CheckUpdateResponse, CommentItem, HomeSpotlightItem, HomeSpotlightResponse,
    PluginDetail, PluginStats, PluginSummary, RawCheckUpdate, RawComment, RawCount,
    RawDescription, RawHomeList, RawPlugin, RawPluginStats, RawUser, UpstreamAsset, UserProfile,
    normalize_comment, normalize_plugin_detail, normalize_plugin_summary, normalize_stats,
    normalize_user, parse_u64,
};

#[derive(Clone)]
pub struct AcodeClient {
    http: Client,
    base_url: String,
    pub cache: AppCache,
}

#[derive(Debug, Default, Clone)]
pub struct ListPluginsQuery {
    pub q: Option<String>,
    pub order_by: Option<String>,
    pub page: usize,
    pub limit: usize,
    pub price: Option<String>,
    pub supported_editor: Option<String>,
    pub user: Option<String>,
    pub ios: bool,
}

impl AcodeClient {
    pub fn new(config: &Config) -> Result<Self, ApiError> {
        let mut default_headers = HeaderMap::new();
        // Passing acode.app Referer ensures upstream returns all supported_editor types
        // (including legacy ace-only plugins) unless the caller explicitly filters them.
        let referer_val = format!("{}/plugins", config.upstream_url);
        if let Ok(v) = HeaderValue::from_str(&referer_val) {
            default_headers.insert(header::REFERER, v);
        }
        default_headers.insert(
            header::ACCEPT,
            HeaderValue::from_static("application/json, */*;q=0.8"),
        );

        let http = Client::builder()
            .user_agent("acode-plugins-api-rs/0.1 (+https://acode.app/plugins)")
            .default_headers(default_headers)
            .timeout(Duration::from_secs(config.request_timeout_secs))
            .connect_timeout(Duration::from_secs(10))
            .pool_max_idle_per_host(32)
            .pool_idle_timeout(Duration::from_secs(90))
            .tcp_keepalive(Duration::from_secs(60))
            .build()
            .map_err(|e| ApiError::Network(format!("Failed to initialize HTTP client: {e}")))?;

        Ok(Self {
            http,
            base_url: config.upstream_url.clone(),
            cache: AppCache::new(config),
        })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    async fn get_response(&self, url: &str, ios_flavor: bool) -> Result<reqwest::Response, ApiError> {
        let mut req = self.http.get(url);
        if ios_flavor {
            req = req.header("X-Build-Flavor", "ios");
        }
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            return Ok(resp);
        }

        let body_text = resp.text().await.unwrap_or_default();
        let message = serde_json::from_str::<serde_json::Value>(&body_text)
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(ToString::to_string))
            .unwrap_or_else(|| {
                if body_text.trim().is_empty() {
                    format!("Upstream returned HTTP {}", status.as_u16())
                } else {
                    body_text.chars().take(300).collect()
                }
            });

        match status {
            StatusCode::NOT_FOUND => Err(ApiError::not_found(message)),
            StatusCode::TOO_MANY_REQUESTS => Err(ApiError::RateLimited(message)),
            _ => Err(ApiError::Upstream { status, message }),
        }
    }

    async fn get_json<T: DeserializeOwned>(&self, url: &str, ios_flavor: bool) -> Result<T, ApiError> {
        let resp = self.get_response(url, ios_flavor).await?;
        let text = resp.text().await?;
        serde_json::from_str::<T>(&text).map_err(|e| {
            ApiError::Parse(format!("Invalid JSON from upstream ({url}): {e}"))
        })
    }

    /// Handles upstream routes that may return an empty body for `null` (e.g. `/api/sponsors/top`).
    async fn get_json_nullable(&self, url: &str) -> Result<serde_json::Value, ApiError> {
        let resp = self.get_response(url, false).await?;
        let text = resp.text().await?;
        if text.trim().is_empty() {
            return Ok(serde_json::Value::Null);
        }
        serde_json::from_str::<serde_json::Value>(&text)
            .map_err(|e| ApiError::Parse(format!("Invalid JSON from upstream ({url}): {e}")))
    }

    pub async fn get_json_cached(&self, cache_key: String, url: &str) -> Result<serde_json::Value, ApiError> {
        if let Some(hit) = self.cache.json.get(&cache_key).await {
            return Ok(hit);
        }
        let value = self.get_json_nullable(url).await?;
        self.cache.json.insert(cache_key, value.clone()).await;
        Ok(value)
    }

    pub async fn get_asset_cached(&self, url: &str) -> Result<Arc<UpstreamAsset>, ApiError> {
        if let Some(hit) = self.cache.assets.get(url).await {
            return Ok(hit);
        }
        let resp = self.get_response(url, false).await?;
        let headers = resp.headers().clone();
        let content_type = headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(';').next().unwrap_or(s).trim().to_string())
            .unwrap_or_else(|| "application/octet-stream".to_string());
        let etag = headers
            .get(header::ETAG)
            .and_then(|v| v.to_str().ok())
            .map(ToString::to_string);
        let last_modified = headers
            .get(header::LAST_MODIFIED)
            .and_then(|v| v.to_str().ok())
            .map(ToString::to_string);
        let cache_control = headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok())
            .map(ToString::to_string);
        let bytes = resp.bytes().await?;

        let asset = Arc::new(UpstreamAsset {
            bytes,
            content_type,
            etag,
            last_modified,
            cache_control,
            source_url: url.to_string(),
        });
        self.cache.assets.insert(url.to_string(), asset.clone()).await;
        Ok(asset)
    }

    pub async fn list_plugins(&self, query: &ListPluginsQuery) -> Result<Vec<PluginSummary>, ApiError> {
        let mut params: Vec<(&str, String)> = Vec::new();
        params.push(("page", query.page.to_string()));
        params.push(("limit", query.limit.to_string()));
        if let Some(order) = &query.order_by {
            params.push(("orderBy", order.clone()));
        }
        if let Some(q) = &query.q {
            params.push(("name", q.clone()));
        }
        if let Some(price) = &query.price
            && matches!(price.as_str(), "free" | "paid")
        {
            params.push(("price", price.clone()));
        }
        if let Some(editor) = &query.supported_editor
            && matches!(editor.as_str(), "all" | "cm" | "ace")
        {
            params.push(("supported_editor", editor.clone()));
        }
        if let Some(user) = &query.user {
            params.push(("user", user.clone()));
        }

        let qs = params
            .iter()
            .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
            .collect::<Vec<_>>()
            .join("&");
        let url = format!("{}/api/plugin?{qs}", self.base_url);
        let cache_key = format!("plugins:list:ios={}:{qs}", query.ios);

        if let Some(cached) = self.cache.json.get(&cache_key).await
            && let Ok(parsed) = serde_json::from_value::<Vec<PluginSummary>>(cached)
        {
            return Ok(parsed);
        }

        let raw: Vec<RawPlugin> = self.get_json(&url, query.ios).await?;
        let normalized: Vec<PluginSummary> = raw
            .into_iter()
            .map(|p| normalize_plugin_summary(p, &self.base_url))
            .collect();

        if let Ok(val) = serde_json::to_value(&normalized) {
            self.cache.json.insert(cache_key, val).await;
        }
        Ok(normalized)
    }

    /// Fetches and caches the entire approved plugin catalog (all editors) in a minimal number of requests.
    pub async fn fetch_full_catalog(&self, ios: bool) -> Result<Arc<Vec<PluginSummary>>, ApiError> {
        let key = if ios { "full:ios" } else { "full:all" };
        if let Some(hit) = self.cache.catalog.get(key).await {
            return Ok(hit);
        }

        let page_size = 1000usize;
        let mut all = Vec::new();
        let mut page = 1usize;
        loop {
            let chunk = self
                .list_plugins(&ListPluginsQuery {
                    q: None,
                    order_by: Some("popular".to_string()),
                    page,
                    limit: page_size,
                    price: None,
                    supported_editor: None,
                    user: None,
                    ios,
                })
                .await?;
            let count = chunk.len();
            all.extend(chunk);
            if count < page_size || page >= 20 {
                break;
            }
            page += 1;
        }

        let arc = Arc::new(all);
        self.cache.catalog.insert(key.to_string(), arc.clone()).await;
        Ok(arc)
    }

    pub async fn fetch_plugin_detail(&self, id: &str) -> Result<PluginDetail, ApiError> {
        let cache_key = format!("plugin:detail:{id}");
        if let Some(cached) = self.cache.json.get(&cache_key).await
            && let Ok(parsed) = serde_json::from_value::<PluginDetail>(cached)
        {
            return Ok(parsed);
        }

        let url = format!("{}/api/plugin/{}", self.base_url, urlencoding::encode(id));
        let raw: RawPlugin = self.get_json(&url, false).await?;
        let detail = normalize_plugin_detail(raw, &self.base_url);
        if let Ok(val) = serde_json::to_value(&detail) {
            self.cache.json.insert(cache_key, val).await;
        }
        Ok(detail)
    }

    pub async fn fetch_plugin_description(&self, id: &str) -> Result<Option<String>, ApiError> {
        let cache_key = format!("plugin:desc:{id}");
        if let Some(cached) = self.cache.json.get(&cache_key).await {
            return Ok(cached
                .get("description")
                .and_then(|v| v.as_str())
                .map(ToString::to_string));
        }

        let url = format!(
            "{}/api/plugin/description/{}",
            self.base_url,
            urlencoding::encode(id)
        );
        let raw: RawDescription = self.get_json(&url, false).await?;
        let val = serde_json::json!({ "description": raw.description });
        self.cache.json.insert(cache_key, val).await;
        Ok(raw.description)
    }

    pub async fn fetch_plugin_stats(&self, id: &str) -> Result<PluginStats, ApiError> {
        let cache_key = format!("plugin:stats:{id}");
        if let Some(cached) = self.cache.json.get(&cache_key).await
            && let Ok(parsed) = serde_json::from_value::<PluginStats>(cached)
        {
            return Ok(parsed);
        }

        let url = format!(
            "{}/api/plugin-stats/{}",
            self.base_url,
            urlencoding::encode(id)
        );
        let raw: RawPluginStats = self.get_json(&url, false).await?;
        let stats = normalize_stats(raw, &self.base_url);
        if let Ok(val) = serde_json::to_value(&stats) {
            self.cache.json.insert(cache_key, val).await;
        }
        Ok(stats)
    }

    pub async fn fetch_check_update(
        &self,
        id: &str,
        version: &str,
    ) -> Result<CheckUpdateResponse, ApiError> {
        let url = format!(
            "{}/api/plugin/check-update/{}/{}",
            self.base_url,
            urlencoding::encode(id),
            urlencoding::encode(version)
        );
        let raw: RawCheckUpdate = self.get_json(&url, false).await?;
        Ok(CheckUpdateResponse {
            id: id.to_string(),
            checked_version: version.to_string(),
            latest_version: raw.version,
            update_available: raw.update,
        })
    }

    pub async fn fetch_comments_page(
        &self,
        plugin_id: &str,
        page: usize,
        limit: usize,
    ) -> Result<Vec<CommentItem>, ApiError> {
        let cache_key = format!("comments:plugin:{plugin_id}:p={page}:l={limit}");
        if let Some(cached) = self.cache.comments.get(&cache_key).await
            && let Ok(parsed) = serde_json::from_value::<Vec<CommentItem>>(cached)
        {
            return Ok(parsed);
        }

        let url = format!(
            "{}/api/comments/{}?page={page}&limit={limit}",
            self.base_url,
            urlencoding::encode(plugin_id)
        );
        let raw: Vec<RawComment> = self.get_json(&url, false).await?;
        let items: Vec<CommentItem> = raw
            .into_iter()
            .map(|c| normalize_comment(c, &self.base_url))
            .collect();

        if let Ok(val) = serde_json::to_value(&items) {
            self.cache.comments.insert(cache_key, val).await;
        }
        Ok(items)
    }

    pub async fn fetch_all_comments(
        &self,
        plugin_id: &str,
        max_pages: usize,
    ) -> Result<(Vec<CommentItem>, bool), ApiError> {
        let limit = 200usize;
        let mut all = Vec::new();
        let mut truncated = false;
        for page in 1..=max_pages {
            let chunk = self.fetch_comments_page(plugin_id, page, limit).await?;
            let count = chunk.len();
            all.extend(chunk);
            if count < limit {
                break;
            }
            if page == max_pages {
                truncated = true;
            }
        }
        Ok((all, truncated))
    }

    pub async fn fetch_single_comment(&self, comment_id: u64) -> Result<CommentItem, ApiError> {
        let cache_key = format!("comments:single:{comment_id}");
        if let Some(cached) = self.cache.comments.get(&cache_key).await
            && let Ok(parsed) = serde_json::from_value::<CommentItem>(cached)
        {
            return Ok(parsed);
        }

        let url = format!("{}/api/comments/{comment_id}?type=comment", self.base_url);
        let raw: RawComment = self.get_json(&url, false).await?;
        let item = normalize_comment(raw, &self.base_url);
        if let Ok(val) = serde_json::to_value(&item) {
            self.cache.comments.insert(cache_key, val).await;
        }
        Ok(item)
    }

    pub async fn fetch_user(&self, user_id: u64) -> Result<UserProfile, ApiError> {
        let cache_key = format!("user:{user_id}");
        if let Some(cached) = self.cache.json.get(&cache_key).await
            && let Ok(parsed) = serde_json::from_value::<UserProfile>(cached)
        {
            return Ok(parsed);
        }

        let url = format!("{}/api/user/{user_id}", self.base_url);
        let raw: RawUser = self.get_json(&url, false).await?;
        let user = normalize_user(raw, &self.base_url);
        if let Ok(val) = serde_json::to_value(&user) {
            self.cache.json.insert(cache_key, val).await;
        }
        Ok(user)
    }

    pub async fn fetch_user_plugins(&self, user_id: u64) -> Result<Vec<PluginSummary>, ApiError> {
        let mut all = Vec::new();
        let limit = 200usize;
        for page in 1..=10 {
            let chunk = self
                .list_plugins(&ListPluginsQuery {
                    q: None,
                    order_by: Some("downloads".to_string()),
                    page,
                    limit,
                    price: None,
                    supported_editor: None,
                    user: Some(user_id.to_string()),
                    ios: false,
                })
                .await?;
            let count = chunk.len();
            all.extend(chunk);
            if count < limit {
                break;
            }
        }
        Ok(all)
    }

    pub async fn fetch_count(&self, kind: Option<&str>, ios: bool) -> Result<u64, ApiError> {
        let suffix = match kind {
            Some("free") => "/free",
            Some("paid") => "/paid",
            _ => "",
        };
        let url = format!("{}/api/plugins/count{suffix}", self.base_url);
        let cache_key = format!("count:{suffix}:ios={ios}");
        if let Some(cached) = self.cache.json.get(&cache_key).await
            && let Some(c) = cached.get("count").and_then(|v| v.as_u64())
        {
            return Ok(c);
        }
        let raw: RawCount = self.get_json(&url, ios).await?;
        self.cache
            .json
            .insert(cache_key, serde_json::json!({ "count": raw.count }))
            .await;
        Ok(raw.count)
    }

    pub async fn fetch_all_counts(&self, ios: bool) -> Result<CatalogCounts, ApiError> {
        let (total, free, paid) = tokio::try_join!(
            self.fetch_count(None, ios),
            self.fetch_count(Some("free"), ios),
            self.fetch_count(Some("paid"), ios),
        )?;
        Ok(CatalogCounts { total, free, paid })
    }

    pub async fn fetch_home_spotlight(&self, ios: bool) -> Result<HomeSpotlightResponse, ApiError> {
        let cache_key = format!("meta:home:ios={ios}");
        if let Some(cached) = self.cache.json.get(&cache_key).await
            && let Ok(parsed) = serde_json::from_value::<HomeSpotlightResponse>(cached)
        {
            return Ok(parsed);
        }
        let url = format!("{}/api/plugins/home/list", self.base_url);
        let raw: RawHomeList = self.get_json(&url, ios).await?;
        let plugins = raw
            .plugins
            .into_iter()
            .map(|p| {
                let enc = urlencoding::encode(&p.id).into_owned();
                HomeSpotlightItem {
                    id: p.id,
                    name: p.name,
                    author: p.author,
                    downloads: parse_u64(&p.downloads),
                    icon_url: format!("{}/plugin-icon/{enc}", self.base_url),
                    store_url: format!("{}/plugin/{enc}", self.base_url),
                    proxy_detail_url: format!("/api/v1/plugins/{enc}"),
                    proxy_full_url: format!("/api/v1/plugins/{enc}/full"),
                }
            })
            .collect();
        let resp = HomeSpotlightResponse {
            count: raw.count,
            plugins,
        };
        if let Ok(val) = serde_json::to_value(&resp) {
            self.cache.json.insert(cache_key, val).await;
        }
        Ok(resp)
    }

    /// Streams a free plugin zip from upstream without sending device/package params
    /// so proxy downloads never artificially inflate upstream download counters.
    pub async fn fetch_free_plugin_zip(&self, id: &str) -> Result<reqwest::Response, ApiError> {
        let detail = self.fetch_plugin_detail(id).await?;
        if !detail.summary.is_free {
            return Err(ApiError::payment_required(format!(
                "'{}' is a paid plugin ({}). Purchase it at {}",
                detail.summary.name,
                detail
                    .summary
                    .price_formatted
                    .unwrap_or_else(|| format!("{}", detail.summary.price)),
                detail.summary.store_url
            )));
        }
        let url = format!(
            "{}/api/plugin/download/{}",
            self.base_url,
            urlencoding::encode(id)
        );
        self.get_response(&url, false).await
    }
}

pub fn validate_plugin_id(id: &str) -> Result<(), ApiError> {
    let valid = (4..=64).contains(&id.len())
        && id.as_bytes()[0].is_ascii_alphabetic()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-');
    if valid {
        Ok(())
    } else {
        Err(ApiError::bad_request(format!("Invalid plugin ID: '{id}'")))
    }
}

pub fn validate_asset_filename(name: &str) -> Result<(), ApiError> {
    let valid = !name.is_empty()
        && name.len() <= 128
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
    if valid {
        Ok(())
    } else {
        Err(ApiError::bad_request(format!("Invalid filename: '{name}'")))
    }
}

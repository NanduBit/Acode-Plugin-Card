use std::collections::BTreeMap;

use axum::body::Bytes;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Raw binary asset cached from upstream (icon PNG, OG PNG, SVG badge, sponsor logo).
#[derive(Debug, Clone)]
pub struct UpstreamAsset {
    pub bytes: Bytes,
    pub content_type: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub cache_control: Option<String>,
    pub source_url: String,
}

impl UpstreamAsset {
    pub fn to_data_response(&self, id: Option<String>) -> AssetDataResponse {
        let sha256 = hex::encode(Sha256::digest(&self.bytes));
        let b64 = base64::engine::general_purpose::STANDARD.encode(&self.bytes);
        let data_uri = format!("data:{};base64,{}", self.content_type, b64);
        AssetDataResponse {
            id,
            content_type: self.content_type.clone(),
            size_bytes: self.bytes.len(),
            sha256,
            etag: self.etag.clone(),
            last_modified: self.last_modified.clone(),
            source_url: self.source_url.clone(),
            base64: b64,
            data_uri,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetDataResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub content_type: String,
    pub size_bytes: usize,
    pub sha256: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub source_url: String,
    pub base64: String,
    pub data_uri: String,
}

// ---------------------------------------------------------------------------
// Upstream raw deserialization structs
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct RawPlugin {
    pub id: String,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    pub name: String,
    #[serde(default)]
    pub price: serde_json::Value,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(rename = "currencySymbol", default)]
    pub currency_symbol: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub user_id: Option<u64>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub keywords: Option<serde_json::Value>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub votes_up: serde_json::Value,
    #[serde(default)]
    pub votes_down: serde_json::Value,
    #[serde(default)]
    pub downloads: serde_json::Value,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub package_updated_at: Option<String>,
    #[serde(default)]
    pub comment_count: serde_json::Value,
    #[serde(default)]
    pub supported_editor: Option<String>,
    #[serde(default)]
    pub author_verified: serde_json::Value,
    #[serde(default)]
    pub min_version_code: Option<i64>,
    #[serde(default)]
    pub owned: Option<bool>,
    // Detail-only fields
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub changelogs: Option<String>,
    #[serde(default)]
    pub contributors: Option<serde_json::Value>,
    #[serde(default)]
    pub author_email: Option<String>,
    #[serde(default)]
    pub author_github: Option<String>,
    #[serde(default)]
    pub author_website: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RawComment {
    pub id: u64,
    pub plugin_id: String,
    pub user_id: u64,
    #[serde(default)]
    pub comment: String,
    #[serde(default)]
    pub vote: i32,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub author_reply: Option<String>,
    #[serde(default)]
    pub flagged_by_author: Option<serde_json::Value>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub github: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RawUser {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub github: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub x: Option<String>,
    #[serde(default)]
    pub linkedin: Option<String>,
    #[serde(default)]
    pub verified: serde_json::Value,
    #[serde(default)]
    pub acode_pro: serde_json::Value,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RawPluginStats {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub votes_up: u64,
    #[serde(default)]
    pub votes_down: u64,
    #[serde(default)]
    pub rating: Option<u8>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RawHomeList {
    pub count: u64,
    pub plugins: Vec<RawHomePlugin>,
}

#[derive(Debug, Deserialize)]
pub struct RawHomePlugin {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub downloads: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct RawCheckUpdate {
    pub update: bool,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RawDescription {
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RawCount {
    pub count: u64,
}

// ---------------------------------------------------------------------------
// Public normalized & enriched response structs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contributor {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BadgeLinks {
    pub downloads: String,
    pub rating: String,
    pub version: String,
    pub updated: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyLinks {
    pub detail: String,
    pub full: String,
    pub description: String,
    pub changelog: String,
    pub contributors: String,
    pub stats: String,
    pub comments: String,
    pub reviews: String,
    pub icon: String,
    pub icon_data: String,
    pub og_image: String,
    pub og_data: String,
    pub card: String,
    pub api_card: String,
    pub badges: BadgeLinks,
    pub check_update: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_full: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSummary {
    pub id: String,
    pub sku: Option<String>,
    pub name: String,
    pub version: Option<String>,
    pub author: Option<String>,
    pub user_id: Option<u64>,
    pub author_verified: bool,
    pub license: Option<String>,
    pub supported_editor: Option<String>,
    pub min_version_code: Option<i64>,
    pub repository: Option<String>,
    pub keywords: Vec<String>,
    pub downloads: u64,
    pub votes_up: u64,
    pub votes_down: u64,
    pub votes_total: u64,
    pub rating_percent: Option<u8>,
    pub rating_stars: Option<f32>,
    pub comment_count: u64,
    pub price: f64,
    pub price_formatted: Option<String>,
    pub currency: Option<String>,
    pub currency_symbol: Option<String>,
    pub is_free: bool,
    pub owned: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub package_updated_at: Option<String>,
    pub icon_url: String,
    pub og_image_url: String,
    pub store_url: String,
    pub author_profile_url: Option<String>,
    pub upstream_badges: BadgeLinks,
    pub proxy_links: ProxyLinks,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDetail {
    #[serde(flatten)]
    pub summary: PluginSummary,
    pub description: Option<String>,
    pub changelogs: Option<String>,
    pub contributors: Vec<Contributor>,
    pub author_email: Option<String>,
    pub author_github: Option<String>,
    pub author_github_url: Option<String>,
    pub author_website: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginStats {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub downloads: u64,
    pub votes_up: u64,
    pub votes_down: u64,
    pub votes_total: u64,
    pub rating_percent: Option<u8>,
    pub rating_stars: Option<f32>,
    pub updated_at: Option<String>,
    pub store_url: String,
    pub upstream_badges: BadgeLinks,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentItem {
    pub id: u64,
    pub plugin_id: String,
    pub user_id: u64,
    pub user_name: Option<String>,
    pub user_github: Option<String>,
    pub user_github_url: Option<String>,
    pub user_profile_url: String,
    pub comment: String,
    pub vote: i32,
    pub vote_label: String,
    pub author_reply: Option<String>,
    pub has_reply: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flagged_by_author: Option<bool>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentsSummary {
    pub returned: usize,
    pub upvotes: usize,
    pub downvotes: usize,
    pub neutral: usize,
    pub with_replies: usize,
    pub with_text: usize,
    pub approval_percent: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentsResponse {
    pub plugin_id: String,
    pub summary: CommentsSummary,
    pub pagination: PaginationInfo,
    pub data: Vec<CommentItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: u64,
    pub name: String,
    pub verified: bool,
    pub acode_pro: bool,
    pub github: Option<String>,
    pub github_url: Option<String>,
    pub website: Option<String>,
    pub x: Option<String>,
    pub x_url: Option<String>,
    pub linkedin: Option<String>,
    pub linkedin_url: Option<String>,
    pub avatar_url: Option<String>,
    pub created_at: Option<String>,
    pub profile_url: String,
    pub plugins_url: String,
    pub full_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorStatsSummary {
    pub total_plugins: usize,
    pub free_plugins: usize,
    pub paid_plugins: usize,
    pub total_downloads: u64,
    pub total_votes_up: u64,
    pub total_votes_down: u64,
    pub total_comments: u64,
    pub overall_rating_percent: Option<u8>,
    pub editor_support: BTreeMap<String, usize>,
    pub top_plugin_id: Option<String>,
    pub top_plugin_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserFullResponse {
    pub user: UserProfile,
    pub stats: AuthorStatsSummary,
    pub plugins: Vec<PluginSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginFullResponse {
    pub plugin: PluginDetail,
    pub stats: Option<PluginStats>,
    pub author: Option<UserProfile>,
    pub reviews: CommentsSummary,
    pub comments: Vec<CommentItem>,
    pub comments_truncated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_data: Option<AssetDataResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_plugins: Option<Vec<PluginSummary>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationInfo {
    pub page: usize,
    pub limit: usize,
    pub returned: usize,
    pub has_more: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginListResponse {
    pub pagination: PaginationInfo,
    pub data: Vec<PluginSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogCounts {
    pub total: u64,
    pub free: u64,
    pub paid: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeSpotlightItem {
    pub id: String,
    pub name: String,
    pub author: Option<String>,
    pub downloads: u64,
    pub icon_url: String,
    pub store_url: String,
    pub proxy_detail_url: String,
    pub proxy_full_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HomeSpotlightResponse {
    pub count: u64,
    pub plugins: Vec<HomeSpotlightItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckUpdateResponse {
    pub id: String,
    pub checked_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeywordCount {
    pub keyword: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepCatalogBreakdown {
    pub total_plugins: usize,
    pub free_plugins: usize,
    pub paid_plugins: usize,
    pub verified_author_plugins: usize,
    pub unique_authors: usize,
    pub total_downloads: u64,
    pub total_votes_up: u64,
    pub total_votes_down: u64,
    pub total_comments: u64,
    pub by_supported_editor: BTreeMap<String, usize>,
    pub by_license: BTreeMap<String, usize>,
    pub top_keywords: Vec<KeywordCount>,
}

// ---------------------------------------------------------------------------
// Conversion & parsing helpers
// ---------------------------------------------------------------------------

pub fn parse_u64(v: &serde_json::Value) -> u64 {
    match v {
        serde_json::Value::Number(n) => n.as_u64().or_else(|| n.as_f64().map(|f| f.max(0.0) as u64)).unwrap_or(0),
        serde_json::Value::String(s) => s.trim().parse::<u64>().unwrap_or(0),
        _ => 0,
    }
}

pub fn parse_bool(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
        serde_json::Value::String(s) => matches!(s.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"),
        _ => false,
    }
}

pub fn parse_price(v: &serde_json::Value) -> f64 {
    match v {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0),
        serde_json::Value::String(s) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

pub fn non_empty(s: Option<String>) -> Option<String> {
    s.map(|x| x.trim().to_string()).filter(|x| !x.is_empty())
}

pub fn compute_ratings(votes_up: u64, votes_down: u64) -> (u64, Option<u8>, Option<f32>) {
    let total = votes_up + votes_down;
    if total == 0 {
        return (0, None, None);
    }
    let ratio = votes_up as f64 / total as f64;
    let percent = (ratio * 100.0).round() as u8;
    let stars = ((ratio * 5.0) * 100.0).round() as f32 / 100.0;
    (total, Some(percent), Some(stars))
}

pub fn parse_keywords(raw: Option<serde_json::Value>) -> Vec<String> {
    match raw {
        Some(serde_json::Value::Array(arr)) => arr
            .into_iter()
            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect(),
        Some(serde_json::Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Vec::new();
            }
            if let Ok(list) = serde_json::from_str::<Vec<String>>(trimmed) {
                return list
                    .into_iter()
                    .map(|k| k.trim().to_string())
                    .filter(|k| !k.is_empty())
                    .collect();
            }
            trimmed
                .split(',')
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty())
                .collect()
        }
        _ => Vec::new(),
    }
}

pub fn parse_contributors(raw: Option<serde_json::Value>) -> Vec<Contributor> {
    match raw {
        Some(serde_json::Value::Array(arr)) => arr
            .into_iter()
            .filter_map(|v| serde_json::from_value::<Contributor>(v).ok())
            .collect(),
        Some(serde_json::Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Vec::new();
            }
            serde_json::from_str::<Vec<Contributor>>(trimmed).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

pub fn normalize_plugin_summary(raw: RawPlugin, upstream_base: &str) -> PluginSummary {
    let encoded_id = urlencoding::encode(&raw.id);
    let downloads = parse_u64(&raw.downloads);
    let votes_up = parse_u64(&raw.votes_up);
    let votes_down = parse_u64(&raw.votes_down);
    let (votes_total, rating_percent, rating_stars) = compute_ratings(votes_up, votes_down);
    let price = parse_price(&raw.price);
    let is_free = price <= 0.0;

    let price_formatted = if is_free {
        None
    } else {
        let sym = raw.currency_symbol.as_deref().unwrap_or("");
        match &raw.price {
            serde_json::Value::String(s) => Some(format!("{sym}{s}")),
            _ => Some(format!("{sym}{price:.2}")),
        }
    };

    let icon_url = non_empty(raw.icon)
        .unwrap_or_else(|| format!("{upstream_base}/plugin-icon/{encoded_id}"));
    let og_image_url = format!("{upstream_base}/og/plugin/{encoded_id}.png");
    let store_url = format!("{upstream_base}/plugin/{encoded_id}");
    let author_profile_url = raw.user_id.map(|uid| format!("{upstream_base}/profile/{uid}"));

    let upstream_badges = BadgeLinks {
        downloads: format!("{upstream_base}/api/plugin-stats/{encoded_id}/downloads.svg"),
        rating: format!("{upstream_base}/api/plugin-stats/{encoded_id}/rating.svg"),
        version: format!("{upstream_base}/api/plugin-stats/{encoded_id}/version.svg"),
        updated: format!("{upstream_base}/api/plugin-stats/{encoded_id}/updated.svg"),
    };

    let proxy_links = ProxyLinks {
        detail: format!("/api/v1/plugins/{encoded_id}"),
        full: format!("/api/v1/plugins/{encoded_id}/full"),
        description: format!("/api/v1/plugins/{encoded_id}/description"),
        changelog: format!("/api/v1/plugins/{encoded_id}/changelog"),
        contributors: format!("/api/v1/plugins/{encoded_id}/contributors"),
        stats: format!("/api/v1/plugins/{encoded_id}/stats"),
        comments: format!("/api/v1/plugins/{encoded_id}/comments"),
        reviews: format!("/api/v1/plugins/{encoded_id}/reviews"),
        icon: format!("/api/v1/plugins/{encoded_id}/icon"),
        icon_data: format!("/api/v1/plugins/{encoded_id}/icon/data"),
        og_image: format!("/api/v1/plugins/{encoded_id}/og"),
        og_data: format!("/api/v1/plugins/{encoded_id}/og/data"),
        card: format!("/card/{encoded_id}"),
        api_card: format!("/api/v1/plugins/{encoded_id}/card"),
        badges: BadgeLinks {
            downloads: format!("/api/v1/plugins/{encoded_id}/badge/downloads"),
            rating: format!("/api/v1/plugins/{encoded_id}/badge/rating"),
            version: format!("/api/v1/plugins/{encoded_id}/badge/version"),
            updated: format!("/api/v1/plugins/{encoded_id}/badge/updated"),
        },
        check_update: format!("/api/v1/plugins/{encoded_id}/check-update/{{version}}"),
        download: is_free.then(|| format!("/api/v1/plugins/{encoded_id}/download")),
        author: raw.user_id.map(|uid| format!("/api/v1/users/{uid}")),
        author_full: raw.user_id.map(|uid| format!("/api/v1/users/{uid}/full")),
    };

    PluginSummary {
        id: raw.id,
        sku: non_empty(raw.sku),
        name: raw.name,
        version: non_empty(raw.version),
        author: non_empty(raw.author),
        user_id: raw.user_id,
        author_verified: parse_bool(&raw.author_verified),
        license: non_empty(raw.license),
        supported_editor: non_empty(raw.supported_editor),
        min_version_code: raw.min_version_code,
        repository: non_empty(raw.repository),
        keywords: parse_keywords(raw.keywords),
        downloads,
        votes_up,
        votes_down,
        votes_total,
        rating_percent,
        rating_stars,
        comment_count: parse_u64(&raw.comment_count),
        price,
        price_formatted,
        currency: non_empty(raw.currency),
        currency_symbol: non_empty(raw.currency_symbol),
        is_free,
        owned: raw.owned.unwrap_or(is_free),
        created_at: non_empty(raw.created_at),
        updated_at: non_empty(raw.updated_at),
        package_updated_at: non_empty(raw.package_updated_at),
        icon_url,
        og_image_url,
        store_url,
        author_profile_url,
        upstream_badges,
        proxy_links,
    }
}

pub fn normalize_plugin_detail(mut raw: RawPlugin, upstream_base: &str) -> PluginDetail {
    let description = raw.description.take();
    let changelogs = raw.changelogs.take();
    let contributors = parse_contributors(raw.contributors.take());
    let author_email = non_empty(raw.author_email.take());
    let author_github = non_empty(raw.author_github.take());
    let author_github_url = author_github
        .as_deref()
        .map(|g| format!("https://github.com/{g}"));
    let author_website = non_empty(raw.author_website.take());

    let summary = normalize_plugin_summary(raw, upstream_base);
    PluginDetail {
        summary,
        description,
        changelogs,
        contributors,
        author_email,
        author_github,
        author_github_url,
        author_website,
    }
}

pub fn normalize_stats(raw: RawPluginStats, upstream_base: &str) -> PluginStats {
    let encoded_id = urlencoding::encode(&raw.id).into_owned();
    let (votes_total, computed_rating, rating_stars) =
        compute_ratings(raw.votes_up, raw.votes_down);
    PluginStats {
        id: raw.id,
        name: raw.name,
        version: raw.version,
        downloads: raw.downloads,
        votes_up: raw.votes_up,
        votes_down: raw.votes_down,
        votes_total,
        rating_percent: raw.rating.or(computed_rating),
        rating_stars,
        updated_at: raw.updated_at,
        store_url: format!("{upstream_base}/plugin/{encoded_id}"),
        upstream_badges: BadgeLinks {
            downloads: format!("{upstream_base}/api/plugin-stats/{encoded_id}/downloads.svg"),
            rating: format!("{upstream_base}/api/plugin-stats/{encoded_id}/rating.svg"),
            version: format!("{upstream_base}/api/plugin-stats/{encoded_id}/version.svg"),
            updated: format!("{upstream_base}/api/plugin-stats/{encoded_id}/updated.svg"),
        },
    }
}

pub fn normalize_comment(raw: RawComment, upstream_base: &str) -> CommentItem {
    let vote_label = match raw.vote {
        1 => "up",
        -1 => "down",
        _ => "neutral",
    }
    .to_string();
    let user_github = non_empty(raw.github);
    let user_github_url = user_github
        .as_deref()
        .map(|g| format!("https://github.com/{g}"));
    let author_reply = non_empty(raw.author_reply);
    let has_reply = author_reply.is_some();
    let flagged_by_author = raw.flagged_by_author.as_ref().map(parse_bool);

    CommentItem {
        id: raw.id,
        plugin_id: raw.plugin_id,
        user_id: raw.user_id,
        user_name: non_empty(raw.name),
        user_github,
        user_github_url,
        user_profile_url: format!("{upstream_base}/profile/{}", raw.user_id),
        comment: raw.comment,
        vote: raw.vote,
        vote_label,
        author_reply,
        has_reply,
        flagged_by_author,
        created_at: non_empty(raw.created_at),
        updated_at: non_empty(raw.updated_at),
    }
}

pub fn summarize_comments(items: &[CommentItem]) -> CommentsSummary {
    let mut upvotes = 0usize;
    let mut downvotes = 0usize;
    let mut neutral = 0usize;
    let mut with_replies = 0usize;
    let mut with_text = 0usize;

    for item in items {
        match item.vote {
            1 => upvotes += 1,
            -1 => downvotes += 1,
            _ => neutral += 1,
        }
        if item.has_reply {
            with_replies += 1;
        }
        if !item.comment.trim().is_empty() {
            with_text += 1;
        }
    }

    let (_, approval_percent, _) = compute_ratings(upvotes as u64, downvotes as u64);
    CommentsSummary {
        returned: items.len(),
        upvotes,
        downvotes,
        neutral,
        with_replies,
        with_text,
        approval_percent,
    }
}

pub fn normalize_user(raw: RawUser, upstream_base: &str) -> UserProfile {
    let github = non_empty(raw.github);
    let github_url = github.as_deref().map(|g| format!("https://github.com/{g}"));
    let x = non_empty(raw.x);
    let x_url = x.as_deref().map(|h| {
        let handle = h.trim_start_matches('@');
        format!("https://x.com/{handle}")
    });
    let linkedin = non_empty(raw.linkedin);
    let linkedin_url = linkedin
        .as_deref()
        .map(|l| format!("https://www.linkedin.com/in/{l}"));

    UserProfile {
        id: raw.id,
        name: raw.name,
        verified: parse_bool(&raw.verified),
        acode_pro: parse_bool(&raw.acode_pro),
        github,
        github_url,
        website: non_empty(raw.website),
        x,
        x_url,
        linkedin,
        linkedin_url,
        avatar_url: non_empty(raw.avatar_url),
        created_at: non_empty(raw.created_at),
        profile_url: format!("{upstream_base}/profile/{}", raw.id),
        plugins_url: format!("/api/v1/users/{}/plugins", raw.id),
        full_url: format!("/api/v1/users/{}/full", raw.id),
    }
}

pub fn summarize_author_plugins(plugins: &[PluginSummary]) -> AuthorStatsSummary {
    let mut free_plugins = 0usize;
    let mut paid_plugins = 0usize;
    let mut total_downloads = 0u64;
    let mut total_votes_up = 0u64;
    let mut total_votes_down = 0u64;
    let mut total_comments = 0u64;
    let mut editor_support: BTreeMap<String, usize> = BTreeMap::new();
    let mut top: Option<&PluginSummary> = None;

    for p in plugins {
        if p.is_free {
            free_plugins += 1;
        } else {
            paid_plugins += 1;
        }
        total_downloads += p.downloads;
        total_votes_up += p.votes_up;
        total_votes_down += p.votes_down;
        total_comments += p.comment_count;
        let editor = p.supported_editor.as_deref().unwrap_or("unknown");
        *editor_support.entry(editor.to_string()).or_insert(0) += 1;
        if top.is_none_or(|t| p.downloads > t.downloads) {
            top = Some(p);
        }
    }

    let (_, overall_rating_percent, _) = compute_ratings(total_votes_up, total_votes_down);
    AuthorStatsSummary {
        total_plugins: plugins.len(),
        free_plugins,
        paid_plugins,
        total_downloads,
        total_votes_up,
        total_votes_down,
        total_comments,
        overall_rating_percent,
        editor_support,
        top_plugin_id: top.map(|p| p.id.clone()),
        top_plugin_name: top.map(|p| p.name.clone()),
    }
}

pub fn build_deep_catalog_breakdown(plugins: &[PluginSummary]) -> DeepCatalogBreakdown {
    let mut free_plugins = 0usize;
    let mut paid_plugins = 0usize;
    let mut verified_author_plugins = 0usize;
    let mut total_downloads = 0u64;
    let mut total_votes_up = 0u64;
    let mut total_votes_down = 0u64;
    let mut total_comments = 0u64;
    let mut authors = std::collections::HashSet::new();
    let mut by_supported_editor: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_license: BTreeMap<String, usize> = BTreeMap::new();
    let mut keyword_counts: BTreeMap<String, usize> = BTreeMap::new();

    for p in plugins {
        if p.is_free {
            free_plugins += 1;
        } else {
            paid_plugins += 1;
        }
        if p.author_verified {
            verified_author_plugins += 1;
        }
        if let Some(uid) = p.user_id {
            authors.insert(uid);
        }
        total_downloads += p.downloads;
        total_votes_up += p.votes_up;
        total_votes_down += p.votes_down;
        total_comments += p.comment_count;

        let editor = p.supported_editor.as_deref().unwrap_or("unknown");
        *by_supported_editor.entry(editor.to_string()).or_insert(0) += 1;

        let license = p.license.as_deref().unwrap_or("Unknown");
        *by_license.entry(license.to_string()).or_insert(0) += 1;

        let mut seen = std::collections::HashSet::new();
        for kw in &p.keywords {
            let norm = kw.to_ascii_lowercase();
            if seen.insert(norm.clone()) {
                *keyword_counts.entry(norm).or_insert(0) += 1;
            }
        }
    }

    let mut top_keywords: Vec<KeywordCount> = keyword_counts
        .into_iter()
        .map(|(keyword, count)| KeywordCount { keyword, count })
        .collect();
    top_keywords.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.keyword.cmp(&b.keyword)));
    top_keywords.truncate(50);

    DeepCatalogBreakdown {
        total_plugins: plugins.len(),
        free_plugins,
        paid_plugins,
        verified_author_plugins,
        unique_authors: authors.len(),
        total_downloads,
        total_votes_up,
        total_votes_down,
        total_comments,
        by_supported_editor,
        by_license,
        top_keywords,
    }
}

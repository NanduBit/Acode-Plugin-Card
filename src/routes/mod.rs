use std::sync::Arc;

use axum::{
    Json, Router,
    extract::State,
    extract::Query,
    routing::get,
};
use serde::Deserialize;

use crate::client::AcodeClient;
use crate::config::Config;

pub mod cards;
pub mod comments;
pub mod meta;
pub mod plugins;
pub mod users;

#[derive(Clone)]
pub struct AppState {
    pub client: AcodeClient,
    pub config: Arc<Config>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(cards::homepage))
        .route("/api", get(index))
        .route("/api/v1", get(index))
        .route("/health", get(health))
        // Image card generator & embed endpoints
        .route("/api/v1/cards/options", get(cards::cards_options))
        .route("/api/v1/cards/{id}", get(cards::plugin_card))
        .route("/card/{id}", get(cards::plugin_card))
        // Meta & ecosystem endpoints
        .route("/api/v1/meta/status", get(meta::upstream_status))
        .route("/api/v1/meta/stats", get(meta::marketplace_stats))
        .route("/api/v1/meta/home", get(meta::home_spotlight))
        .route("/api/v1/meta/schema", get(meta::plugin_schema))
        .route("/api/v1/meta/team", get(meta::team))
        .route("/api/v1/meta/faqs", get(meta::faqs))
        .route("/api/v1/meta/sponsors", get(meta::sponsors))
        .route("/api/v1/meta/sponsors/top", get(meta::top_sponsor))
        .route(
            "/api/v1/meta/sponsors/image/{filename}",
            get(meta::sponsor_image),
        )
        // Directory OG images
        .route("/api/v1/og/plugins", get(meta::og_plugins))
        .route("/api/v1/og/default", get(meta::og_default))
        // Plugin catalog & discovery endpoints (static routes before `{id}`)
        .route("/api/v1/plugins", get(plugins::list_plugins))
        .route("/api/v1/plugins/all", get(plugins::all_plugins))
        .route("/api/v1/plugins/count", get(plugins::plugin_count))
        .route("/api/v1/plugins/keywords", get(plugins::plugin_keywords))
        .route("/api/v1/plugins/trending", get(plugins::trending_plugins))
        .route("/api/v1/plugins/popular", get(plugins::popular_plugins))
        .route("/api/v1/plugins/newest", get(plugins::newest_plugins))
        .route("/api/v1/plugins/top-rated", get(plugins::top_rated_plugins))
        .route(
            "/api/v1/plugins/most-downloaded",
            get(plugins::most_downloaded_plugins),
        )
        .route(
            "/api/v1/plugins/recently-updated",
            get(plugins::recently_updated_plugins),
        )
        .route("/api/v1/plugins/mode/{mode}", get(plugins::plugins_by_mode))
        // Single plugin endpoints
        .route("/api/v1/plugins/{id}", get(plugins::plugin_detail))
        .route("/api/v1/plugins/{id}/full", get(plugins::plugin_full))
        .route("/api/v1/plugins/{id}/card", get(cards::plugin_card))
        .route(
            "/api/v1/plugins/{id}/description",
            get(plugins::plugin_description),
        )
        .route(
            "/api/v1/plugins/{id}/changelog",
            get(plugins::plugin_changelog),
        )
        .route(
            "/api/v1/plugins/{id}/contributors",
            get(plugins::plugin_contributors),
        )
        .route("/api/v1/plugins/{id}/stats", get(plugins::plugin_stats))
        .route(
            "/api/v1/plugins/{id}/check-update/{version}",
            get(plugins::check_update),
        )
        .route("/api/v1/plugins/{id}/icon", get(plugins::plugin_icon))
        .route(
            "/api/v1/plugins/{id}/icon/data",
            get(plugins::plugin_icon_data),
        )
        .route("/api/v1/plugins/{id}/og", get(plugins::plugin_og))
        .route("/api/v1/plugins/{id}/og/data", get(plugins::plugin_og_data))
        .route(
            "/api/v1/plugins/{id}/badge/{metric}",
            get(plugins::plugin_badge),
        )
        .route(
            "/api/v1/plugins/{id}/download",
            get(plugins::plugin_download),
        )
        .route(
            "/api/v1/plugins/{id}/comments",
            get(comments::plugin_comments),
        )
        .route(
            "/api/v1/plugins/{id}/reviews",
            get(comments::plugin_comments),
        )
        // Direct comment lookup
        .route("/api/v1/comments/{id}", get(comments::single_comment))
        // Author / user endpoints
        .route("/api/v1/users/{id}", get(users::user_profile))
        .route("/api/v1/users/{id}/plugins", get(users::user_plugins))
        .route("/api/v1/users/{id}/full", get(users::user_full))
        .with_state(state)
}

#[derive(Deserialize)]
struct HealthQuery {
    #[serde(default)]
    deep: bool,
}

async fn health(
    State(state): State<AppState>,
    Query(query): Query<HealthQuery>,
) -> Json<serde_json::Value> {
    let upstream_ok = if query.deep {
        let url = format!("{}/api/status", state.client.base_url());
        state
            .client
            .get_json_cached("meta:upstream_status".to_string(), &url)
            .await
            .is_ok()
    } else {
        true
    };

    Json(serde_json::json!({
        "status": if upstream_ok { "ok" } else { "degraded" },
        "service": "acode-plugins-api",
        "version": env!("CARGO_PKG_VERSION"),
        "upstream": state.client.base_url(),
        "upstream_reachable": if query.deep { serde_json::Value::Bool(upstream_ok) } else { serde_json::Value::Null },
        "cache": state.client.cache.stats(),
        "ttls_secs": {
            "json": state.config.cache_ttl_secs,
            "comments": state.config.comments_cache_ttl_secs,
            "catalog": state.config.catalog_cache_ttl_secs,
            "assets": state.config.asset_cache_ttl_secs,
            "cards": state.config.card_cache_ttl_secs,
        }
    }))
}

async fn index(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "name": "Acode Plugins Wrapper API (Rust)",
        "version": env!("CARGO_PKG_VERSION"),
        "upstream": state.client.base_url(),
        "docs": "See api.md for complete endpoint documentation.",
        "homepage": "GET / (Acode Plugin Card Studio customizer)",
        "endpoints": {
            "health": "GET /health[?deep=true]",
            "cards": {
                "card": "GET /card/{id}[?type=&theme=&show=&hide=&accent=&bg=&fg=&radius=&numbers=&animated=&width=&download=]",
                "api_card": "GET /api/v1/cards/{id} (alias) / GET /api/v1/plugins/{id}/card",
                "options": "GET /api/v1/cards/options"
            },
            "plugins": {
                "list": "GET /api/v1/plugins?q=&mode=&order_by=&page=&limit=&price=&supported_editor=&user=&ios=",
                "all": "GET /api/v1/plugins/all?q=&price=&supported_editor=&keyword=&license=&author_verified=&order_by=&ios=",
                "count": "GET /api/v1/plugins/count[?type=free|paid&ios=true]",
                "keywords": "GET /api/v1/plugins/keywords[?limit=100&q=]",
                "shortcuts": [
                    "GET /api/v1/plugins/popular",
                    "GET /api/v1/plugins/trending",
                    "GET /api/v1/plugins/newest",
                    "GET /api/v1/plugins/top-rated",
                    "GET /api/v1/plugins/most-downloaded",
                    "GET /api/v1/plugins/recently-updated"
                ],
                "by_mode": "GET /api/v1/plugins/mode/{mode}",
                "detail": "GET /api/v1/plugins/{id}",
                "full": "GET /api/v1/plugins/{id}/full[?include_icon=true&include_author_plugins=true&all_comments=true&comments_limit=100]",
                "description": "GET /api/v1/plugins/{id}/description",
                "changelog": "GET /api/v1/plugins/{id}/changelog",
                "contributors": "GET /api/v1/plugins/{id}/contributors",
                "stats": "GET /api/v1/plugins/{id}/stats",
                "check_update": "GET /api/v1/plugins/{id}/check-update/{version}",
                "icon": "GET /api/v1/plugins/{id}/icon",
                "icon_data": "GET /api/v1/plugins/{id}/icon/data",
                "og_image": "GET /api/v1/plugins/{id}/og[?v=&r=]",
                "og_data": "GET /api/v1/plugins/{id}/og/data[?v=&r=]",
                "badge": "GET /api/v1/plugins/{id}/badge/{downloads|rating|version|updated}[.svg]",
                "download": "GET /api/v1/plugins/{id}/download (free plugins only)",
                "comments": "GET /api/v1/plugins/{id}/comments[?page=1&limit=50&all=true&vote=up|down|neutral&has_reply=true|false&q=]",
                "reviews": "GET /api/v1/plugins/{id}/reviews (alias for comments)"
            },
            "comments": {
                "single": "GET /api/v1/comments/{comment_id}"
            },
            "users": {
                "profile": "GET /api/v1/users/{user_id}",
                "plugins": "GET /api/v1/users/{user_id}/plugins",
                "full": "GET /api/v1/users/{user_id}/full"
            },
            "meta": {
                "status": "GET /api/v1/meta/status",
                "stats": "GET /api/v1/meta/stats[?deep=true&ios=true]",
                "home": "GET /api/v1/meta/home[?ios=true]",
                "schema": "GET /api/v1/meta/schema",
                "team": "GET /api/v1/meta/team",
                "faqs": "GET /api/v1/meta/faqs[?platform=android|ios|both&categories=true|false&id=]",
                "sponsors": "GET /api/v1/meta/sponsors[?scope=active|expired&page=1&limit=20]",
                "top_sponsor": "GET /api/v1/meta/sponsors/top",
                "sponsor_image": "GET /api/v1/meta/sponsors/image/{filename}"
            },
            "og": {
                "plugins": "GET /api/v1/og/plugins",
                "default": "GET /api/v1/og/default"
            }
        }
    }))
}

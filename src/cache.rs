use std::sync::Arc;
use std::time::Duration;

use moka::future::Cache;
use serde::Serialize;

use crate::cards::CardArtifact;
use crate::config::Config;
use crate::models::{PluginSummary, UpstreamAsset};

#[derive(Clone)]
pub struct AppCache {
    pub json: Cache<String, serde_json::Value>,
    pub comments: Cache<String, serde_json::Value>,
    pub catalog: Cache<String, Arc<Vec<PluginSummary>>>,
    pub assets: Cache<String, Arc<UpstreamAsset>>,
    pub cards: Cache<String, Arc<CardArtifact>>,
}

#[derive(Debug, Serialize)]
pub struct CacheStats {
    pub json_entries: u64,
    pub comment_entries: u64,
    pub catalog_entries: u64,
    pub asset_entries: u64,
    pub card_entries: u64,
}

impl AppCache {
    pub fn new(config: &Config) -> Self {
        Self {
            json: Cache::builder()
                .max_capacity(4_000)
                .time_to_live(Duration::from_secs(config.cache_ttl_secs))
                .build(),
            comments: Cache::builder()
                .max_capacity(2_000)
                .time_to_live(Duration::from_secs(config.comments_cache_ttl_secs))
                .build(),
            catalog: Cache::builder()
                .max_capacity(16)
                .time_to_live(Duration::from_secs(config.catalog_cache_ttl_secs))
                .build(),
            assets: Cache::builder()
                .max_capacity(1_000)
                .time_to_live(Duration::from_secs(config.asset_cache_ttl_secs))
                .build(),
            cards: Cache::builder()
                .max_capacity(2_000)
                .time_to_live(Duration::from_secs(config.card_cache_ttl_secs))
                .build(),
        }
    }

    pub fn stats(&self) -> CacheStats {
        CacheStats {
            json_entries: self.json.entry_count(),
            comment_entries: self.comments.entry_count(),
            catalog_entries: self.catalog.entry_count(),
            asset_entries: self.assets.entry_count(),
            card_entries: self.cards.entry_count(),
        }
    }
}

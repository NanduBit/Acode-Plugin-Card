use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub upstream_url: String,
    pub cache_ttl_secs: u64,
    pub catalog_cache_ttl_secs: u64,
    pub asset_cache_ttl_secs: u64,
    pub comments_cache_ttl_secs: u64,
    pub card_cache_ttl_secs: u64,
    pub request_timeout_secs: u64,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env_u64("PORT", 8080) as u16,
            upstream_url: env::var("UPSTREAM_URL")
                .unwrap_or_else(|_| "https://acode.app".to_string())
                .trim_end_matches('/')
                .to_string(),
            cache_ttl_secs: env_u64("CACHE_TTL_SECS", 120),
            catalog_cache_ttl_secs: env_u64("CATALOG_CACHE_TTL_SECS", 300),
            asset_cache_ttl_secs: env_u64("ASSET_CACHE_TTL_SECS", 3600),
            comments_cache_ttl_secs: env_u64("COMMENTS_CACHE_TTL_SECS", 60),
            card_cache_ttl_secs: env_u64("CARD_CACHE_TTL_SECS", 300),
            request_timeout_secs: env_u64("REQUEST_TIMEOUT_SECS", 20),
        }
    }

    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

fn env_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(default)
}

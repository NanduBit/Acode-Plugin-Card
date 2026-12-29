pub mod svg;
pub mod templates;
pub mod theme;

use serde::{Deserialize, Deserializer};
use sha2::{Digest, Sha256};

use crate::error::ApiError;
use theme::{PALETTES, Theme, resolve_theme};

// ---------------------------------------------------------------------------
// Templates
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Hero,
    Compact,
    Stats,
    Terminal,
    Minimal,
    Banner,
    Tile,
}

impl Template {
    pub const ALL: &'static [Template] = &[
        Template::Hero,
        Template::Compact,
        Template::Stats,
        Template::Terminal,
        Template::Minimal,
        Template::Banner,
        Template::Tile,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Template::Hero => "hero",
            Template::Compact => "compact",
            Template::Stats => "stats",
            Template::Terminal => "terminal",
            Template::Minimal => "minimal",
            Template::Banner => "banner",
            Template::Tile => "tile",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Template::Hero => "Hero",
            Template::Compact => "Compact",
            Template::Stats => "Stats",
            Template::Terminal => "Terminal",
            Template::Minimal => "Minimal",
            Template::Banner => "Banner",
            Template::Tile => "Tile",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Template::Hero => "Wide feature card with icon, description, tags and stats",
            Template::Compact => "Slim one-glance badge for READMEs and lists",
            Template::Stats => "Analytics dashboard with metric tiles and approval bar",
            Template::Terminal => "Monospace terminal readout with plugin metadata",
            Template::Minimal => "Clean borderless strip with a single stats row",
            Template::Banner => "1200x630 social preview / Open Graph style banner",
            Template::Tile => "Centered square tile for showcases and grids",
        }
    }

    pub fn nominal_size(self) -> (u32, u32) {
        match self {
            Template::Hero => (900, 288),
            Template::Compact => (640, 142),
            Template::Stats => (760, 360),
            Template::Terminal => (760, 350),
            Template::Minimal => (680, 120),
            Template::Banner => (1200, 630),
            Template::Tile => (440, 420),
        }
    }

    pub fn default_radius(self) -> f64 {
        match self {
            Template::Hero => 26.0,
            Template::Compact => 22.0,
            Template::Stats => 26.0,
            Template::Terminal => 20.0,
            Template::Minimal => 20.0,
            Template::Banner => 36.0,
            Template::Tile => 30.0,
        }
    }

    pub fn parse(raw: &str) -> Result<Self, ApiError> {
        let key = raw.trim().to_ascii_lowercase();
        let found = match key.as_str() {
            "hero" | "default" | "wide" => Some(Template::Hero),
            "compact" | "badge" | "slim" => Some(Template::Compact),
            "stats" | "analytics" | "stat" => Some(Template::Stats),
            "terminal" | "term" | "cli" | "console" => Some(Template::Terminal),
            "minimal" | "clean" | "strip" => Some(Template::Minimal),
            "banner" | "og" | "social" => Some(Template::Banner),
            "tile" | "square" | "poster" => Some(Template::Tile),
            _ => None,
        };
        found.ok_or_else(|| {
            let ids: Vec<&str> = Template::ALL.iter().map(|t| t.id()).collect();
            ApiError::bad_request(format!(
                "Unknown card type '{raw}'. Available types: {}",
                ids.join(", ")
            ))
        })
    }
}

// ---------------------------------------------------------------------------
// Feature toggles
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Features {
    pub icon: bool,
    pub author: bool,
    pub verified: bool,
    pub description: bool,
    pub keywords: bool,
    pub stats: bool,
    pub version: bool,
    pub license: bool,
    pub editor: bool,
    pub price: bool,
    pub comments: bool,
    pub updated: bool,
    pub branding: bool,
}

pub const FEATURE_IDS: &[&str] = &[
    "icon",
    "author",
    "verified",
    "description",
    "keywords",
    "stats",
    "version",
    "license",
    "editor",
    "price",
    "comments",
    "updated",
    "branding",
];

pub const FEATURE_META: &[(&str, &str, &str)] = &[
    (
        "icon",
        "Icon",
        "Embed the plugin icon (self-contained data URI)",
    ),
    ("author", "Author", "Show the plugin author name"),
    (
        "verified",
        "Verified badge",
        "Show the verified check next to the author",
    ),
    (
        "description",
        "Description",
        "Include a short markdown-stripped summary",
    ),
    ("keywords", "Keywords", "Show plugin keyword chips"),
    ("stats", "Stats", "Show downloads, rating and votes"),
    ("version", "Version", "Show the current plugin version"),
    ("license", "License", "Show the plugin license"),
    ("editor", "Editor", "Show CodeMirror / Ace support"),
    ("price", "Price badge", "Show Free / paid price badge"),
    ("comments", "Comments", "Show the review/comment count"),
    (
        "updated",
        "Updated date",
        "Show the last package update date",
    ),
    (
        "branding",
        "Branding",
        "Show acode.app / Acode Plugin branding",
    ),
];

impl Default for Features {
    fn default() -> Self {
        Self {
            icon: true,
            author: true,
            verified: true,
            description: false,
            keywords: false,
            stats: true,
            version: true,
            license: false,
            editor: false,
            price: false,
            comments: false,
            updated: false,
            branding: false,
        }
    }
}

impl Features {
    pub fn for_template(template: Template) -> Self {
        let mut f = Self::default();
        match template {
            Template::Hero => {
                f.description = true;
                f.keywords = true;
                f.license = true;
                f.editor = true;
                f.price = true;
                f.comments = true;
                f.branding = true;
            }
            Template::Compact => {
                f.price = true;
                f.branding = true;
            }
            Template::Stats => {
                f.license = true;
                f.editor = true;
                f.price = true;
                f.comments = true;
                f.updated = true;
                f.branding = true;
            }
            Template::Terminal => {
                f.keywords = true;
                f.license = true;
                f.editor = true;
                f.price = true;
                f.comments = true;
                f.updated = true;
            }
            Template::Minimal => {}
            Template::Banner => {
                f.description = true;
                f.keywords = true;
                f.license = true;
                f.editor = true;
                f.price = true;
                f.comments = true;
                f.updated = true;
                f.branding = true;
            }
            Template::Tile => {
                f.keywords = true;
                f.price = true;
                f.comments = true;
                f.branding = true;
            }
        }
        f
    }

    pub fn get(&self, id: &str) -> Option<bool> {
        Some(match id {
            "icon" => self.icon,
            "author" => self.author,
            "verified" => self.verified,
            "description" => self.description,
            "keywords" => self.keywords,
            "stats" => self.stats,
            "version" => self.version,
            "license" => self.license,
            "editor" => self.editor,
            "price" => self.price,
            "comments" => self.comments,
            "updated" => self.updated,
            "branding" => self.branding,
            _ => return None,
        })
    }

    pub fn set(&mut self, id: &str, value: bool) -> bool {
        match id {
            "icon" => self.icon = value,
            "author" => self.author = value,
            "verified" => self.verified = value,
            "description" => self.description = value,
            "keywords" => self.keywords = value,
            "stats" => self.stats = value,
            "version" => self.version = value,
            "license" => self.license = value,
            "editor" => self.editor = value,
            "price" => self.price = value,
            "comments" => self.comments = value,
            "updated" => self.updated = value,
            "branding" => self.branding = value,
            _ => return false,
        }
        true
    }

    pub fn enabled_ids(&self) -> Vec<&'static str> {
        FEATURE_IDS
            .iter()
            .copied()
            .filter(|id| self.get(id).unwrap_or(false))
            .collect()
    }

    pub fn bits(&self) -> u32 {
        let mut bits = 0u32;
        for (i, id) in FEATURE_IDS.iter().enumerate() {
            if self.get(id).unwrap_or(false) {
                bits |= 1 << i;
            }
        }
        bits
    }
}

// ---------------------------------------------------------------------------
// Request params & parsing
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberFormat {
    Short,
    Exact,
}

impl NumberFormat {
    pub fn id(self) -> &'static str {
        match self {
            NumberFormat::Short => "short",
            NumberFormat::Exact => "exact",
        }
    }
}

fn opt_bool<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    match raw {
        None => Ok(None),
        Some(s) => parse_bool_str(&s)
            .map(Some)
            .ok_or_else(|| serde::de::Error::custom(format!("Invalid boolean value '{s}'"))),
    }
}

fn parse_bool_str(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct CardParams {
    #[serde(rename = "type", alias = "style", alias = "layout", alias = "template")]
    pub template: Option<String>,
    pub theme: Option<String>,
    pub show: Option<String>,
    pub hide: Option<String>,
    pub numbers: Option<String>,
    pub accent: Option<String>,
    pub bg: Option<String>,
    pub fg: Option<String>,
    pub radius: Option<f64>,
    pub width: Option<u32>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub animated: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub download: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub icon: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub author: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub verified: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub description: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub keywords: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub stats: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub version: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub license: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub editor: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub price: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub comments: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub updated: Option<bool>,
    #[serde(default, deserialize_with = "opt_bool")]
    pub branding: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct CardOptions {
    pub template: Template,
    pub theme: Theme,
    pub features: Features,
    pub numbers: NumberFormat,
    pub radius: f64,
    pub animated: bool,
    pub width: Option<u32>,
    pub download: bool,
}

fn parse_toggle_list(raw: &str) -> Result<Vec<String>, ApiError> {
    let mut out = Vec::new();
    for part in raw.split(',') {
        let id = part.trim().to_ascii_lowercase();
        if id.is_empty() {
            continue;
        }
        if id == "all" {
            out.extend(FEATURE_IDS.iter().map(|s| s.to_string()));
            continue;
        }
        if !FEATURE_IDS.contains(&id.as_str()) {
            return Err(ApiError::bad_request(format!(
                "Unknown feature '{id}'. Allowed: {}",
                FEATURE_IDS.join(", ")
            )));
        }
        out.push(id);
    }
    Ok(out)
}

impl CardOptions {
    pub fn from_params(params: &CardParams) -> Result<Self, ApiError> {
        let template = match params.template.as_deref() {
            Some(raw) if !raw.trim().is_empty() => Template::parse(raw)?,
            _ => Template::Hero,
        };

        let theme_id = params
            .theme
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("acode");
        let theme = resolve_theme(
            theme_id,
            params.accent.as_deref(),
            params.bg.as_deref(),
            params.fg.as_deref(),
        )?;

        let mut features = Features::for_template(template);
        if let Some(show) = &params.show {
            for id in parse_toggle_list(show)? {
                features.set(&id, true);
            }
        }
        if let Some(hide) = &params.hide {
            for id in parse_toggle_list(hide)? {
                features.set(&id, false);
            }
        }
        let explicit = [
            ("icon", params.icon),
            ("author", params.author),
            ("verified", params.verified),
            ("description", params.description),
            ("keywords", params.keywords),
            ("stats", params.stats),
            ("version", params.version),
            ("license", params.license),
            ("editor", params.editor),
            ("price", params.price),
            ("comments", params.comments),
            ("updated", params.updated),
            ("branding", params.branding),
        ];
        for (id, value) in explicit {
            if let Some(v) = value {
                features.set(id, v);
            }
        }

        let numbers = match params
            .numbers
            .as_deref()
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            None | Some("") | Some("short") | Some("compact") => NumberFormat::Short,
            Some("exact") | Some("full") => NumberFormat::Exact,
            Some(other) => {
                return Err(ApiError::bad_request(format!(
                    "Invalid numbers format '{other}'. Allowed: short, exact"
                )));
            }
        };

        let radius = match params.radius {
            Some(r) if r.is_finite() && (0.0..=64.0).contains(&r) => r,
            Some(_) => {
                return Err(ApiError::bad_request(
                    "Invalid radius. Must be between 0 and 64",
                ));
            }
            None => template.default_radius(),
        };

        let width = match params.width {
            Some(w) if (100..=4096).contains(&w) => Some(w),
            Some(_) => {
                return Err(ApiError::bad_request(
                    "Invalid width. Must be between 100 and 4096",
                ));
            }
            None => None,
        };

        Ok(Self {
            template,
            theme,
            features,
            numbers,
            radius,
            animated: params.animated.unwrap_or(false),
            width,
            download: params.download.unwrap_or(false),
        })
    }

    /// Stable cache key for the rendered SVG (download flag excluded).
    pub fn cache_key(&self, plugin_id: &str) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            plugin_id,
            self.template.id(),
            self.features.bits(),
            self.numbers.id(),
            self.radius,
            self.animated,
            self.width.unwrap_or(0),
            self.theme.dark,
            self.theme.bg,
            self.theme.bg2,
            self.theme.surface,
            self.theme.border,
            self.theme.chip,
            self.theme.fg,
            self.theme.muted,
            self.theme.accent,
            self.theme.accent2,
            self.theme.star,
            self.theme.good,
            self.theme.terminal_bg,
            self.theme.terminal_bar,
        )
    }
}

// ---------------------------------------------------------------------------
// Artifact & metadata
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct CardArtifact {
    pub svg: String,
    pub etag: String,
}

impl CardArtifact {
    pub fn new(svg: String) -> Self {
        let digest = hex::encode(Sha256::digest(svg.as_bytes()));
        let etag = format!("\"{}\"", &digest[..32]);
        Self { svg, etag }
    }
}

pub fn options_json() -> serde_json::Value {
    let types: Vec<serde_json::Value> = Template::ALL
        .iter()
        .map(|t| {
            let (w, h) = t.nominal_size();
            let defaults = Features::for_template(*t).enabled_ids();
            serde_json::json!({
                "id": t.id(),
                "name": t.name(),
                "description": t.description(),
                "width": w,
                "height": h,
                "radius": t.default_radius(),
                "defaults": defaults,
            })
        })
        .collect();

    let themes: Vec<serde_json::Value> = PALETTES
        .iter()
        .map(|p| {
            serde_json::json!({
                "id": p.id,
                "name": p.name,
                "dark": p.dark,
                "bg": p.bg,
                "bg2": p.bg2,
                "surface": p.surface,
                "border": p.border,
                "chip": p.chip,
                "fg": p.fg,
                "muted": p.muted,
                "accent": p.accent,
                "accent2": p.accent2,
                "star": p.star,
            })
        })
        .collect();

    let features: Vec<serde_json::Value> = FEATURE_META
        .iter()
        .map(|(id, name, description)| {
            serde_json::json!({
                "id": id,
                "name": name,
                "description": description,
            })
        })
        .collect();

    serde_json::json!({
        "types": types,
        "themes": themes,
        "features": features,
        "numbers": ["short", "exact"],
        "endpoint": "/card/{plugin_id}",
        "formats": ["svg"],
    })
}

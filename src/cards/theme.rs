use crate::error::ApiError;

/// Static palette definition for a card theme.
pub struct Palette {
    pub id: &'static str,
    pub name: &'static str,
    pub dark: bool,
    pub bg: &'static str,
    pub bg2: &'static str,
    pub surface: &'static str,
    pub border: &'static str,
    pub chip: &'static str,
    pub fg: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
    pub accent2: &'static str,
    pub star: &'static str,
    pub good: &'static str,
    pub terminal_bg: &'static str,
    pub terminal_bar: &'static str,
}

/// Resolved theme (palette + optional user colour overrides).
#[derive(Debug, Clone)]
pub struct Theme {
    pub id: String,
    pub dark: bool,
    pub bg: String,
    pub bg2: String,
    pub surface: String,
    pub border: String,
    pub chip: String,
    pub fg: String,
    pub muted: String,
    pub accent: String,
    pub accent2: String,
    pub star: String,
    pub good: String,
    pub terminal_bg: String,
    pub terminal_bar: String,
}

pub const PALETTES: &[Palette] = &[
    Palette {
        id: "acode",
        name: "Acode",
        dark: true,
        bg: "#101011",
        bg2: "#15171d",
        surface: "#191b21",
        border: "#2a2d36",
        chip: "#1f2530",
        fg: "#f1f2f4",
        muted: "#9aa2b2",
        accent: "#3499fe",
        accent2: "#5eead4",
        star: "#fbb315",
        good: "#3ddc97",
        terminal_bg: "#0b0c0f",
        terminal_bar: "#17191e",
    },
    Palette {
        id: "acode-light",
        name: "Acode Light",
        dark: false,
        bg: "#f5f5f6",
        bg2: "#ffffff",
        surface: "#ffffff",
        border: "#d8dce4",
        chip: "#eaf2fc",
        fg: "#17171a",
        muted: "#5d6472",
        accent: "#0a6fd6",
        accent2: "#0f766e",
        star: "#e59a08",
        good: "#106b41",
        terminal_bg: "#ffffff",
        terminal_bar: "#eceef3",
    },
    Palette {
        id: "midnight",
        name: "Midnight",
        dark: true,
        bg: "#0b1020",
        bg2: "#111b35",
        surface: "#141d35",
        border: "#263352",
        chip: "#1a2745",
        fg: "#e8eefc",
        muted: "#8fa0c4",
        accent: "#7c9cff",
        accent2: "#22d3ee",
        star: "#ffd166",
        good: "#4ade80",
        terminal_bg: "#070b16",
        terminal_bar: "#111a30",
    },
    Palette {
        id: "dracula",
        name: "Dracula",
        dark: true,
        bg: "#21222c",
        bg2: "#282a36",
        surface: "#2e303e",
        border: "#44475a",
        chip: "#343746",
        fg: "#f8f8f2",
        muted: "#a9adc7",
        accent: "#bd93f9",
        accent2: "#ff79c6",
        star: "#f1fa8c",
        good: "#50fa7b",
        terminal_bg: "#191a21",
        terminal_bar: "#282a36",
    },
    Palette {
        id: "nord",
        name: "Nord",
        dark: true,
        bg: "#242933",
        bg2: "#2e3440",
        surface: "#343b49",
        border: "#4c566a",
        chip: "#3b4252",
        fg: "#eceff4",
        muted: "#a6b1c2",
        accent: "#88c0d0",
        accent2: "#81a1c1",
        star: "#ebcb8b",
        good: "#a3be8c",
        terminal_bg: "#1d222b",
        terminal_bar: "#2e3440",
    },
    Palette {
        id: "tokyonight",
        name: "Tokyo Night",
        dark: true,
        bg: "#16161e",
        bg2: "#1a1b26",
        surface: "#1f2335",
        border: "#2f3549",
        chip: "#24283b",
        fg: "#c0caf5",
        muted: "#7f8bb0",
        accent: "#7aa2f7",
        accent2: "#bb9af7",
        star: "#e0af68",
        good: "#9ece6a",
        terminal_bg: "#111118",
        terminal_bar: "#1a1b26",
    },
    Palette {
        id: "catppuccin",
        name: "Catppuccin",
        dark: true,
        bg: "#181825",
        bg2: "#1e1e2e",
        surface: "#24273a",
        border: "#363a4f",
        chip: "#2b2e42",
        fg: "#cdd6f4",
        muted: "#9399b2",
        accent: "#89b4fa",
        accent2: "#cba6f7",
        star: "#f9e2af",
        good: "#a6e3a1",
        terminal_bg: "#11111b",
        terminal_bar: "#1e1e2e",
    },
    Palette {
        id: "gruvbox",
        name: "Gruvbox",
        dark: true,
        bg: "#1d2021",
        bg2: "#282828",
        surface: "#32302f",
        border: "#504945",
        chip: "#3c3836",
        fg: "#fbf1c7",
        muted: "#bdae93",
        accent: "#fabd2f",
        accent2: "#fe8019",
        star: "#fabd2f",
        good: "#b8bb26",
        terminal_bg: "#141617",
        terminal_bar: "#282828",
    },
    Palette {
        id: "github-dark",
        name: "GitHub Dark",
        dark: true,
        bg: "#0d1117",
        bg2: "#11161f",
        surface: "#161b22",
        border: "#30363d",
        chip: "#1b222c",
        fg: "#e6edf3",
        muted: "#8b949e",
        accent: "#58a6ff",
        accent2: "#3fb950",
        star: "#d29922",
        good: "#3fb950",
        terminal_bg: "#010409",
        terminal_bar: "#161b22",
    },
    Palette {
        id: "sunset",
        name: "Sunset",
        dark: true,
        bg: "#1a1218",
        bg2: "#261620",
        surface: "#2b1a24",
        border: "#4a2b3a",
        chip: "#35202c",
        fg: "#fff1e6",
        muted: "#c3a0a8",
        accent: "#ff7a59",
        accent2: "#ff4d8d",
        star: "#ffd166",
        good: "#4ade80",
        terminal_bg: "#120c11",
        terminal_bar: "#261620",
    },
    Palette {
        id: "emerald",
        name: "Emerald",
        dark: true,
        bg: "#06140f",
        bg2: "#0a1f18",
        surface: "#0e2a20",
        border: "#1c4637",
        chip: "#123326",
        fg: "#e7fff5",
        muted: "#8db8a6",
        accent: "#34d399",
        accent2: "#22d3ee",
        star: "#fde047",
        good: "#34d399",
        terminal_bg: "#040e0b",
        terminal_bar: "#0a1f18",
    },
    Palette {
        id: "synthwave",
        name: "Synthwave",
        dark: true,
        bg: "#160d2e",
        bg2: "#241247",
        surface: "#2a1650",
        border: "#4b2b85",
        chip: "#331a61",
        fg: "#f5e9ff",
        muted: "#b39ddb",
        accent: "#ff2e97",
        accent2: "#00e5ff",
        star: "#ffe66d",
        good: "#5ef2a4",
        terminal_bg: "#100822",
        terminal_bar: "#241247",
    },
    Palette {
        id: "mono",
        name: "Mono",
        dark: true,
        bg: "#0a0a0a",
        bg2: "#121212",
        surface: "#171717",
        border: "#2e2e2e",
        chip: "#1f1f1f",
        fg: "#fafafa",
        muted: "#a1a1a1",
        accent: "#ffffff",
        accent2: "#a3a3a3",
        star: "#ffffff",
        good: "#ffffff",
        terminal_bg: "#050505",
        terminal_bar: "#171717",
    },
    Palette {
        id: "ocean",
        name: "Ocean",
        dark: true,
        bg: "#061826",
        bg2: "#0a2438",
        surface: "#0d2c44",
        border: "#1a4666",
        chip: "#113652",
        fg: "#e6f6ff",
        muted: "#8db6cf",
        accent: "#38bdf8",
        accent2: "#2dd4bf",
        star: "#fcd34d",
        good: "#4ade80",
        terminal_bg: "#04111b",
        terminal_bar: "#0a2438",
    },
    Palette {
        id: "paper",
        name: "Paper",
        dark: false,
        bg: "#faf8f5",
        bg2: "#ffffff",
        surface: "#ffffff",
        border: "#d8d2c7",
        chip: "#f1ece2",
        fg: "#1c1917",
        muted: "#6b625a",
        accent: "#b45309",
        accent2: "#0f766e",
        star: "#d97706",
        good: "#15803d",
        terminal_bg: "#fffdf9",
        terminal_bar: "#efeae0",
    },
    Palette {
        id: "blossom",
        name: "Blossom",
        dark: false,
        bg: "#fff5f8",
        bg2: "#ffffff",
        surface: "#ffffff",
        border: "#f3c6d4",
        chip: "#fde7ee",
        fg: "#3b1725",
        muted: "#8a5a6b",
        accent: "#e11d74",
        accent2: "#8b5cf6",
        star: "#f59e0b",
        good: "#16a34a",
        terminal_bg: "#fffafc",
        terminal_bar: "#fbedf2",
    },
];

pub fn find_palette(id: &str) -> Option<&'static Palette> {
    let key = id.trim().to_ascii_lowercase();
    let key = match key.as_str() {
        "acode-dark" | "dark" => "acode",
        "light" => "acode-light",
        "tokyo-night" | "tokyo" => "tokyonight",
        "catppuccin-mocha" | "mocha" => "catppuccin",
        "github" => "github-dark",
        "synth" => "synthwave",
        other => other,
    };
    PALETTES.iter().find(|p| p.id == key)
}

pub fn resolve_theme(
    theme_id: &str,
    accent: Option<&str>,
    bg: Option<&str>,
    fg: Option<&str>,
) -> Result<Theme, ApiError> {
    let palette = find_palette(theme_id).ok_or_else(|| {
        let ids: Vec<&str> = PALETTES.iter().map(|p| p.id).collect();
        ApiError::bad_request(format!(
            "Unknown theme '{}'. Available themes: {}",
            theme_id,
            ids.join(", ")
        ))
    })?;

    let accent_override = accent.map(normalize_hex).transpose()?;
    let bg_override = bg.map(normalize_hex).transpose()?;
    let fg_override = fg.map(normalize_hex).transpose()?;

    let mut theme = Theme {
        id: palette.id.to_string(),
        dark: palette.dark,
        bg: palette.bg.to_string(),
        bg2: palette.bg2.to_string(),
        surface: palette.surface.to_string(),
        border: palette.border.to_string(),
        chip: palette.chip.to_string(),
        fg: palette.fg.to_string(),
        muted: palette.muted.to_string(),
        accent: palette.accent.to_string(),
        accent2: palette.accent2.to_string(),
        star: palette.star.to_string(),
        good: palette.good.to_string(),
        terminal_bg: palette.terminal_bg.to_string(),
        terminal_bar: palette.terminal_bar.to_string(),
    };

    if let Some(bg_hex) = bg_override {
        let dark = luminance(&bg_hex) < 0.5;
        let base_fg = if dark { "#f1f2f4" } else { "#17171a" };
        theme.dark = dark;
        theme.bg2 = blend(&bg_hex, if dark { "#ffffff" } else { "#000000" }, 0.035);
        theme.surface = if dark {
            blend(&bg_hex, "#ffffff", 0.055)
        } else {
            blend(&bg_hex, "#ffffff", 0.65)
        };
        theme.border = blend(&bg_hex, base_fg, if dark { 0.16 } else { 0.13 });
        theme.chip = blend(&bg_hex, base_fg, if dark { 0.10 } else { 0.07 });
        theme.terminal_bg = if dark {
            blend(&bg_hex, "#000000", 0.25)
        } else {
            blend(&bg_hex, "#ffffff", 0.5)
        };
        theme.terminal_bar = blend(&bg_hex, base_fg, if dark { 0.07 } else { 0.05 });
        theme.muted = blend(base_fg, &bg_hex, 0.36);
        if fg_override.is_none() {
            theme.fg = base_fg.to_string();
        }
        theme.bg = bg_hex;
    }

    if let Some(fg_hex) = fg_override {
        theme.muted = blend(&fg_hex, &theme.bg, 0.36);
        theme.fg = fg_hex;
    }

    if let Some(accent_hex) = accent_override {
        theme.accent = accent_hex;
    }

    Ok(theme)
}

pub fn normalize_hex(input: &str) -> Result<String, ApiError> {
    let raw = input.trim().trim_start_matches('#');
    let expanded = match raw.len() {
        3 => raw
            .chars()
            .map(|c| {
                let mut s = String::with_capacity(2);
                s.push(c);
                s.push(c);
                s
            })
            .collect::<String>(),
        6 => raw.to_string(),
        _ => {
            return Err(ApiError::bad_request(format!(
                "Invalid colour '{}'. Use 3 or 6 digit hex, e.g. #3499fe",
                input
            )));
        }
    };
    if !expanded.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ApiError::bad_request(format!(
            "Invalid colour '{}'. Use 3 or 6 digit hex, e.g. #3499fe",
            input
        )));
    }
    Ok(format!("#{}", expanded.to_ascii_lowercase()))
}

pub fn parse_rgb(hex: &str) -> (u8, u8, u8) {
    let raw = hex.trim().trim_start_matches('#');
    let full = match raw.len() {
        3 => raw.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 => raw.to_string(),
        _ => return (0, 0, 0),
    };
    (
        u8::from_str_radix(&full[0..2], 16).unwrap_or(0),
        u8::from_str_radix(&full[2..4], 16).unwrap_or(0),
        u8::from_str_radix(&full[4..6], 16).unwrap_or(0),
    )
}

pub fn to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Blend two hex colours. `t = 0.0` returns `a`, `t = 1.0` returns `b`.
pub fn blend(a: &str, b: &str, t: f64) -> String {
    let (ar, ag, ab) = parse_rgb(a);
    let (br, bg, bb) = parse_rgb(b);
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 {
        (x as f64 + (y as f64 - x as f64) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    to_hex(mix(ar, br), mix(ag, bg), mix(ab, bb))
}

pub fn luminance(hex: &str) -> f64 {
    let (r, g, b) = parse_rgb(hex);
    (0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64) / 255.0
}

/// High-contrast text colour for a coloured background.
pub fn contrast_fg(hex: &str) -> &'static str {
    if luminance(hex) > 0.62 {
        "#0b0c0f"
    } else {
        "#ffffff"
    }
}

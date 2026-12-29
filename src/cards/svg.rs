use crate::cards::NumberFormat;
use crate::cards::theme::{Theme, blend, contrast_fg};

pub const SANS: &str =
    "Inter, 'SF Pro Display', 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif";
pub const MONO: &str =
    "'JetBrains Mono', 'Fira Code', ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";

/// Compact number formatting for SVG attributes.
pub fn n(v: f64) -> String {
    let rounded = (v * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 0.005 {
        format!("{:.0}", rounded)
    } else if (rounded * 10.0 - (rounded * 10.0).round()).abs() < 0.005 {
        format!("{:.1}", rounded)
    } else {
        format!("{:.2}", rounded)
    }
}

/// XML/HTML escaping for all dynamic text.
pub fn esc(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

fn with_commas(n: u64) -> String {
    let raw = n.to_string();
    let mut out = String::new();
    let len = raw.len();
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn format_count(n: u64, fmt: NumberFormat) -> String {
    match fmt {
        NumberFormat::Exact => with_commas(n),
        NumberFormat::Short => {
            if n < 1_000 {
                n.to_string()
            } else if n < 1_000_000 {
                short_unit(n as f64 / 1_000.0, "k")
            } else if n < 1_000_000_000 {
                short_unit(n as f64 / 1_000_000.0, "M")
            } else {
                short_unit(n as f64 / 1_000_000_000.0, "B")
            }
        }
    }
}

fn short_unit(value: f64, suffix: &str) -> String {
    if value >= 100.0 {
        format!("{value:.0}{suffix}")
    } else {
        let s = format!("{value:.1}");
        let trimmed = s.trim_end_matches(".0");
        format!("{trimmed}{suffix}")
    }
}

pub fn format_date(raw: &str) -> String {
    let date = raw.split_whitespace().next().unwrap_or(raw);
    let mut parts = date.split('-');
    let (Some(y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next()) else {
        return raw.chars().take(16).collect();
    };
    let Ok(month) = m.parse::<usize>() else {
        return raw.chars().take(16).collect();
    };
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let Some(name) = MONTHS.get(month.saturating_sub(1)) else {
        return raw.chars().take(16).collect();
    };
    let day: u32 = d.trim_start_matches('0').parse().unwrap_or(0);
    if day == 0 || y.len() != 4 {
        return raw.chars().take(16).collect();
    }
    format!("{name} {day}, {y}")
}

pub fn editor_label(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "cm" => "CodeMirror".to_string(),
        "ace" => "Ace".to_string(),
        "all" => "Universal".to_string(),
        "" => String::new(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

pub fn rating_number(stars: Option<f32>) -> String {
    match stars {
        Some(v) => format!("{v:.1}"),
        None => "—".to_string(),
    }
}

/// Characters-per-em estimate used for wrapping and fitting text.
fn char_factor(ch: char, mono: bool) -> f64 {
    if mono {
        return 0.602;
    }
    match ch {
        ' ' => 0.28,
        'i' | 'l' | 'I' | 'j' | 't' | 'f' | 'r' | '1' | '.' | ',' | ':' | ';' | '!' | '\''
        | '|' | '(' | ')' | '[' | ']' => 0.31,
        'm' | 'w' | 'M' | 'W' => 0.86,
        'c' | 'k' | 's' | 'v' | 'x' | 'y' | 'z' | 'J' => 0.50,
        'a' | 'b' | 'd' | 'e' | 'g' | 'h' | 'n' | 'o' | 'p' | 'q' | 'u' => 0.56,
        '0'..='9' => 0.57,
        'A'..='Z' => 0.67,
        _ => 0.55,
    }
}

pub fn text_width(text: &str, size: f64, bold: bool, mono: bool) -> f64 {
    let raw: f64 = text.chars().map(|c| char_factor(c, mono)).sum::<f64>() * size;
    if bold && !mono { raw * 1.045 } else { raw }
}

pub fn truncate_text(text: &str, max_width: f64, size: f64, bold: bool, mono: bool) -> String {
    if text_width(text, size, bold, mono) <= max_width {
        return text.to_string();
    }
    let ellipsis = "…";
    let ellipsis_w = text_width(ellipsis, size, bold, mono);
    let budget = (max_width - ellipsis_w).max(0.0);
    let mut acc = 0.0;
    let mut out = String::new();
    for ch in text.chars() {
        let w = char_factor(ch, mono) * size * if bold && !mono { 1.045 } else { 1.0 };
        if acc + w > budget {
            break;
        }
        acc += w;
        out.push(ch);
    }
    let trimmed = out.trim_end();
    format!("{trimmed}{ellipsis}")
}

pub fn fit_font_size(text: &str, max_width: f64, sizes: &[f64], bold: bool, mono: bool) -> f64 {
    for &size in sizes {
        if text_width(text, size, bold, mono) <= max_width {
            return size;
        }
    }
    *sizes.last().unwrap_or(&16.0)
}

/// Greedy word wrap with ellipsis on the final line.
pub fn wrap_text(
    text: &str,
    max_width: f64,
    size: f64,
    max_lines: usize,
    bold: bool,
    mono: bool,
) -> Vec<String> {
    if max_lines == 0 || text.trim().is_empty() {
        return Vec::new();
    }
    let effective = (max_width - 1.0).max(10.0);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    let push_line = |lines: &mut Vec<String>, current: &mut String| {
        if !current.trim().is_empty() {
            lines.push(current.trim().to_string());
        }
        current.clear();
    };

    for paragraph in text.split('\n') {
        if !current.is_empty() {
            push_line(&mut lines, &mut current);
        }
        for word in paragraph.split_whitespace() {
            // Hard-split very long words (URLs etc.)
            let mut chunks: Vec<String> = Vec::new();
            let mut rest = word.to_string();
            while text_width(&rest, size, bold, mono) > effective && !rest.is_empty() {
                let mut cut = 0usize;
                let mut acc_w = 0.0;
                for (idx, ch) in rest.char_indices() {
                    let w = char_factor(ch, mono) * size;
                    if acc_w + w > effective {
                        break;
                    }
                    acc_w += w;
                    cut = idx + ch.len_utf8();
                }
                if cut == 0 {
                    cut = rest
                        .chars()
                        .next()
                        .map(|c| c.len_utf8())
                        .unwrap_or(rest.len());
                }
                chunks.push(rest[..cut].to_string());
                rest = rest[cut..].to_string();
            }
            if !rest.is_empty() {
                chunks.push(rest);
            }
            for chunk in chunks {
                let candidate = if current.is_empty() {
                    chunk.clone()
                } else {
                    format!("{current} {chunk}")
                };
                if text_width(&candidate, size, bold, mono) <= effective {
                    current = candidate;
                } else {
                    push_line(&mut lines, &mut current);
                    current = chunk;
                }
            }
        }
        push_line(&mut lines, &mut current);
    }

    if lines.len() > max_lines {
        lines.truncate(max_lines);
        let last_idx = max_lines - 1;
        let extra = "…";
        let last = lines[last_idx].clone();
        let mut candidate = format!("{last}{extra}");
        while text_width(&candidate, size, bold, mono) > effective && !lines[last_idx].is_empty() {
            lines[last_idx].pop();
            candidate = format!("{}{}", lines[last_idx], extra);
        }
        lines[last_idx] = candidate;
    }
    lines
}

/// Strips common markdown syntax to plain text suitable for cards.
pub fn clean_markdown(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '<' {
            let next = chars.get(i + 1).copied().unwrap_or(' ');
            if next.is_ascii_alphabetic() || next == '/' || next == '!' {
                if let Some(rel) = chars[i + 1..].iter().position(|&x| x == '>') {
                    i += rel + 2;
                    continue;
                }
            }
        }
        if c == '!' && chars.get(i + 1) == Some(&'[') {
            if let Some(close) = chars[i + 2..].iter().position(|&x| x == ']') {
                let close = close + i + 2;
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(paren) = chars[close + 2..].iter().position(|&x| x == ')') {
                        i = close + 2 + paren + 1;
                        continue;
                    }
                }
            }
        }
        if c == '[' {
            if let Some(close) = chars[i + 1..].iter().position(|&x| x == ']') {
                let close = close + i + 1;
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(paren) = chars[close + 2..].iter().position(|&x| x == ')') {
                        out.extend(&chars[i + 1..close]);
                        i = close + 2 + paren + 1;
                        continue;
                    }
                }
            }
        }
        match c {
            '#' | '*' | '_' | '`' | '>' | '~' => {}
            '\n' | '\r' | '\t' => out.push(' '),
            _ => out.push(c),
        }
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------------------------------------------------------------------------
// Vector primitives
// ---------------------------------------------------------------------------

pub fn background(
    width: f64,
    height: f64,
    radius: f64,
    theme: &Theme,
    defs: &mut String,
    base: Option<&str>,
) -> String {
    let (from, to) = match base {
        Some(fill) => (fill, fill),
        None => (theme.bg.as_str(), theme.bg2.as_str()),
    };
    let glow_a_r = (width * 0.55).max(height * 1.05);
    let glow_b_r = (height * 1.15).max(width * 0.34);
    defs.push_str(&format!(
        r##"<linearGradient id="acBg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{from}"/><stop offset="1" stop-color="{to}"/></linearGradient>
<radialGradient id="acGlowA" gradientUnits="userSpaceOnUse" cx="{}" cy="0" r="{}"><stop offset="0" stop-color="{}" stop-opacity="0.34"/><stop offset="0.45" stop-color="{}" stop-opacity="0.10"/><stop offset="1" stop-color="{}" stop-opacity="0"/></radialGradient>
<radialGradient id="acGlowB" gradientUnits="userSpaceOnUse" cx="0" cy="{}" r="{}"><stop offset="0" stop-color="{}" stop-opacity="0.22"/><stop offset="0.5" stop-color="{}" stop-opacity="0.06"/><stop offset="1" stop-color="{}" stop-opacity="0"/></radialGradient>
<pattern id="acGrid" width="36" height="36" patternUnits="userSpaceOnUse"><path d="M36 0H0V36" fill="none" stroke="{}" stroke-opacity="0.05" stroke-width="1"/></pattern>
<clipPath id="acCard"><rect width="{}" height="{}" rx="{}"/></clipPath>"##,
        n(width * 0.92),
        n(glow_a_r),
        theme.accent,
        theme.accent,
        theme.accent,
        n(height),
        n(glow_b_r),
        theme.accent2,
        theme.accent2,
        theme.accent2,
        theme.fg,
        n(width),
        n(height),
        n(radius),
    ));
    format!(
        r##"<g clip-path="url(#acCard)">
<rect width="{}" height="{}" fill="url(#acBg)"/>
<rect width="{}" height="{}" fill="url(#acGrid)"/>
<rect width="{}" height="{}" fill="url(#acGlowA)"/>
<rect width="{}" height="{}" fill="url(#acGlowB)"/>
</g>
<rect x="0.5" y="0.5" width="{}" height="{}" rx="{}" fill="none" stroke="{}" stroke-width="1"/>
<rect x="1.25" y="1.25" width="{}" height="{}" rx="{}" fill="none" stroke="{}" stroke-opacity="0.06" stroke-width="1"/>,
"##,
        n(width),
        n(height),
        n(width),
        n(height),
        n(width),
        n(height),
        n(width),
        n(height),
        n(width - 1.0),
        n(height - 1.0),
        n((radius - 0.5).max(0.0)),
        theme.border,
        n(width - 2.5),
        n(height - 2.5),
        n((radius - 1.25).max(0.0)),
        theme.fg,
    )
}

pub fn brand_pill(right_x: f64, top_y: f64, theme: &Theme) -> (String, f64) {
    let fs = 10.5;
    let w1 = text_width("ACODE", fs, true, false);
    let w2 = text_width(" PLUGIN", fs, false, false);
    let letter_spacing = 1.1;
    let text_w = w1 + w2 + letter_spacing * 10.0;
    let pad_l = 11.0;
    let mark = 10.0;
    let gap = 6.0;
    let pad_r = 12.0;
    let width = pad_l + mark + gap + text_w + pad_r;
    let height = 26.0;
    let x = right_x - width;
    let fill = blend(&theme.bg, &theme.fg, 0.07);
    let stroke = blend(&theme.bg, &theme.fg, 0.14);
    let cx = x + pad_l + mark / 2.0;
    let cy = top_y + height / 2.0;
    let mark_svg = format!(
        r##"<path d="M{cx} {my}l2.3 2.7 2.7 2.3-2.7 2.3-2.3 2.7-2.3-2.7-2.7-2.3 2.7-2.3z" fill="{}"/>"##,
        theme.accent,
        cx = n(cx),
        my = n(cy - 5.0),
    );
    let svg = format!(
        r##"<g><rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}" stroke="{}" stroke-width="1"/>{}
<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" letter-spacing="{}" fill="{}">ACODE<tspan dx="3" font-weight="500" fill="{}">PLUGIN</tspan></text></g>"##,
        n(x),
        n(top_y),
        n(width),
        n(height),
        n(height / 2.0),
        fill,
        stroke,
        mark_svg,
        n(x + pad_l + mark + gap),
        n(top_y + height / 2.0 + fs * 0.36),
        SANS,
        n(fs),
        n(letter_spacing),
        theme.accent,
        theme.muted,
    );
    (svg, width)
}

pub fn stroke_icon(
    name: &str,
    x: f64,
    y: f64,
    size: f64,
    color: &str,
    stroke_width: f64,
) -> String {
    let path = match name {
        "download" => "M12 3v12m0 0l-4.5-4.5M12 15l4.5-4.5M4.5 19.5h15",
        "comment" => "M21 11.5a8.5 8.5 0 0 1-8.5 8.5H8l-5 2.2 1.4-4.8A8.5 8.5 0 1 1 21 11.5z",
        "calendar" => "M5 6h14a1 1 0 0 1 1 1v13H4V7a1 1 0 0 1 1-1zM4 10h16M8 3v4M16 3v4",
        "license" => "M7 3h7l4 4v14H7zM14 3v4h4M9.5 12h5M9.5 16h5",
        "code" => "M8 8l-4 4 4 4M16 8l4 4-4 4M13.5 5l-3 14",
        "user" => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.5 20.5a7.5 7.5 0 0 1 15 0",
        "check" => "M5 12.5l4.5 4.5L19 7.5",
        "tag" => "M3.5 12.5V4.5h8l9 9-8 8-9-9zM7.5 8.5h.01",
        "vote" => "M12 20V6m0 0l-5.5 5.5M12 6l5.5 5.5M5 3.5h14",
        "link" => "M14 4h6v6M20 4l-9 9M18 14v5H5V6h5",
        "clock" => "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3.2 2",
        "spark" => "M12 2l2.6 7.4L22 12l-7.4 2.6L12 22l-2.6-7.4L2 12l7.4-2.6L12 2z",
        _ => "M12 5v14M5 12h14",
    };
    let scale = size / 24.0;
    format!(
        r##"<path d="{}" transform="translate({} {}) scale({})" fill="none" stroke="{}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"##,
        path,
        n(x),
        n(y),
        n(scale),
        color,
        n(stroke_width),
    )
}

pub fn solid_icon(name: &str, x: f64, y: f64, size: f64, color: &str) -> String {
    let path = match name {
        "star" => {
            "M12 2.4l2.95 5.98 6.6.96-4.78 4.66 1.13 6.57L12 17.47l-5.9 3.1 1.13-6.57L2.45 9.34l6.6-.96L12 2.4z"
        }
        "diamond" => "M12 1.5l3.2 7.3 7.3 3.2-7.3 3.2-3.2 7.3-3.2-7.3L1.5 12l7.3-3.2 3.2-7.3z",
        _ => "M12 2l10 20H2L12 2z",
    };
    let scale = size / 24.0;
    format!(
        r##"<path d="{}" transform="translate({} {}) scale({})" fill="{}"/>"##,
        path,
        n(x),
        n(y),
        n(scale),
        color
    )
}

/// Draws a row of 5 stars with fractional fill. Returns (svg, total_width).
pub fn star_row(
    x: f64,
    y: f64,
    stars: Option<f32>,
    size: f64,
    gap: f64,
    theme: &Theme,
    defs: &mut String,
) -> (String, f64) {
    let total = size * 5.0 + gap * 4.0;
    let empty = blend(&theme.bg, &theme.fg, 0.2);
    let mut svg = String::new();
    for i in 0..5 {
        let sx = x + i as f64 * (size + gap);
        svg.push_str(&solid_icon("star", sx, y, size, &empty));
    }
    if let Some(value) = stars {
        let clamped = value.clamp(0.0, 5.0);
        if clamped > 0.0 {
            defs.push_str(&format!(
                r##"<clipPath id="acStarsClip"><rect x="{}" y="{}" width="{}" height="{}"/></clipPath>"##,
                n(x - 1.0),
                n(y - 1.0),
                n(total * (clamped as f64 / 5.0) + 1.0),
                n(size + 2.0)
            ));
            svg.push_str(r##"<g clip-path="url(#acStarsClip)">"##);
            for i in 0..5 {
                let sx = x + i as f64 * (size + gap);
                svg.push_str(&solid_icon("star", sx, y, size, &theme.star));
            }
            svg.push_str("</g>");
        }
    }
    (svg, total)
}

pub fn verified_badge(x: f64, y: f64, size: f64, accent: &str) -> String {
    let cx = x + size / 2.0;
    let cy = y + size / 2.0;
    let r = size / 2.0;
    let scale = size / 24.0;
    format!(
        r##"<g><circle cx="{}" cy="{}" r="{}" fill="{}"/><path d="M5.5 12.5l4.2 4.2L18.8 7.6" transform="translate({} {}) scale({})" fill="none" stroke="#ffffff" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/></g>"##,
        n(cx),
        n(cy),
        n(r),
        accent,
        n(x),
        n(y),
        n(scale),
    )
}

pub fn chip_width(text: &str, fs: f64, pad_x: f64, bold: bool, mono: bool) -> f64 {
    text_width(text, fs, bold, mono) + pad_x * 2.0
}

#[allow(clippy::too_many_arguments)]
pub fn chip(
    x: f64,
    y: f64,
    text: &str,
    fs: f64,
    height: f64,
    pad_x: f64,
    fill: &str,
    fg: &str,
    bold: bool,
    mono: bool,
    stroke: Option<&str>,
) -> String {
    let width = chip_width(text, fs, pad_x, bold, mono);
    let stroke_attr = match stroke {
        Some(color) => format!(r##" stroke="{color}" stroke-width="1""##),
        None => String::new(),
    };
    let weight = if bold { "600" } else { "500" };
    let family = if mono { MONO } else { SANS };
    format!(
        r##"<g><rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"{}/>
<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="{}" fill="{}">{}</text></g>"##,
        n(x),
        n(y),
        n(width),
        n(height),
        n(height / 2.0),
        fill,
        stroke_attr,
        n(x + pad_x),
        n(y + height / 2.0 + fs * 0.36),
        family,
        n(fs),
        weight,
        fg,
        esc(text),
    )
}

/// Renders the plugin icon (or a gradient monogram fallback).
#[allow(clippy::too_many_arguments)]
pub fn icon_block(
    x: f64,
    y: f64,
    size: f64,
    radius: f64,
    icon_uri: Option<&str>,
    plugin_name: &str,
    theme: &Theme,
    defs: &mut String,
) -> String {
    defs.push_str(&format!(
        r##"<clipPath id="acIconClip"><rect x="{}" y="{}" width="{}" height="{}" rx="{}"/></clipPath>
<linearGradient id="acIconGrad" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>"##,
        n(x),
        n(y),
        n(size),
        n(size),
        n(radius),
        theme.accent,
        theme.accent2,
    ));
    let mut out = format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="url(#acIconGrad)"/>"##,
        n(x),
        n(y),
        n(size),
        n(size),
        n(radius)
    );
    if let Some(uri) = icon_uri {
        out.push_str(&format!(
            r##"<image href="{}" x="{}" y="{}" width="{}" height="{}" preserveAspectRatio="xMidYMid meet" clip-path="url(#acIconClip)"/>"##,
            uri,
            n(x),
            n(y),
            n(size),
            n(size),
        ));
    } else {
        let letter = plugin_name
            .chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().collect::<String>())
            .unwrap_or_else(|| "A".to_string());
        let fs = size * 0.46;
        let fill = contrast_fg(&theme.accent);
        out.push_str(&format!(
            r##"<text x="{}" y="{}" text-anchor="middle" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
            n(x + size / 2.0),
            n(y + size / 2.0 + fs * 0.36),
            SANS,
            n(fs),
            fill,
            esc(&letter),
        ));
    }
    out.push_str(&format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="none" stroke="{}" stroke-opacity="0.55" stroke-width="1"/>"##,
        n(x + 0.5),
        n(y + 0.5),
        n(size - 1.0),
        n(size - 1.0),
        n((radius - 0.5).max(0.0)),
        theme.fg,
    ));
    out
}

pub fn divider_line(x1: f64, x2: f64, y: f64, theme: &Theme) -> String {
    format!(
        r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="1"/>"##,
        n(x1),
        n(y),
        n(x2),
        n(y),
        theme.border
    )
}

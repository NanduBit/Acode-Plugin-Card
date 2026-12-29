use crate::cards::svg::{self, SANS};
use crate::cards::theme::{Theme, blend};
use crate::cards::{CardOptions, Features};
use crate::models::{PluginDetail, PluginStats};

pub struct CardContext<'a> {
    pub plugin: &'a PluginDetail,
    pub options: &'a CardOptions,
    pub theme: &'a Theme,
    pub icon_uri: Option<&'a str>,
    pub downloads: u64,
    pub votes_up: u64,
    pub votes_down: u64,
    pub votes_total: u64,
    pub rating_percent: Option<u8>,
    pub rating_stars: Option<f32>,
    pub comments: u64,
    pub description: String,
    pub keywords: Vec<String>,
    pub updated: Option<String>,
}

impl<'a> CardContext<'a> {
    pub fn new(
        plugin: &'a PluginDetail,
        stats: Option<&'a PluginStats>,
        icon_uri: Option<&'a str>,
        options: &'a CardOptions,
    ) -> Self {
        let summary = &plugin.summary;
        let downloads = stats.map(|s| s.downloads).unwrap_or(summary.downloads);
        let votes_up = stats.map(|s| s.votes_up).unwrap_or(summary.votes_up);
        let votes_down = stats.map(|s| s.votes_down).unwrap_or(summary.votes_down);
        let votes_total = stats.map(|s| s.votes_total).unwrap_or(summary.votes_total);
        let rating_percent = stats
            .and_then(|s| s.rating_percent)
            .or(summary.rating_percent);
        let rating_stars = stats.and_then(|s| s.rating_stars).or(summary.rating_stars);
        let description = plugin
            .description
            .as_deref()
            .map(svg::clean_markdown)
            .unwrap_or_default();
        let keywords: Vec<String> = summary
            .keywords
            .iter()
            .map(|k| k.trim().to_string())
            .filter(|k| !k.is_empty())
            .take(16)
            .collect();
        let updated = summary
            .package_updated_at
            .as_deref()
            .or(summary.updated_at.as_deref())
            .map(svg::format_date);
        Self {
            plugin,
            options,
            theme: &options.theme,
            icon_uri,
            downloads,
            votes_up,
            votes_down,
            votes_total,
            rating_percent,
            rating_stars,
            comments: summary.comment_count,
            description,
            keywords,
            updated,
        }
    }

    pub fn features(&self) -> &Features {
        &self.options.features
    }

    pub fn name(&self) -> &str {
        &self.plugin.summary.name
    }

    pub fn id(&self) -> &str {
        &self.plugin.summary.id
    }

    pub fn author(&self) -> Option<&str> {
        self.plugin
            .summary
            .author
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn verified(&self) -> bool {
        self.plugin.summary.author_verified
    }

    pub fn version(&self) -> Option<&str> {
        self.plugin
            .summary
            .version
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn license(&self) -> Option<&str> {
        self.plugin
            .summary
            .license
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn editor(&self) -> Option<String> {
        self.plugin
            .summary
            .supported_editor
            .as_deref()
            .map(svg::editor_label)
            .filter(|s| !s.is_empty())
    }

    pub fn price(&self) -> String {
        if self.plugin.summary.is_free {
            "Free".to_string()
        } else if let Some(p) = &self.plugin.summary.price_formatted {
            p.clone()
        } else {
            format!("${:.2}", self.plugin.summary.price)
        }
    }

    pub fn is_free(&self) -> bool {
        self.plugin.summary.is_free
    }

    pub fn downloads_str(&self) -> String {
        svg::format_count(self.downloads, self.options.numbers)
    }

    pub fn votes_str(&self) -> String {
        svg::format_count(self.votes_total, self.options.numbers)
    }

    pub fn comments_str(&self) -> String {
        svg::format_count(self.comments, self.options.numbers)
    }

    pub fn updated_str(&self) -> Option<&str> {
        self.updated.as_deref().filter(|s| !s.is_empty())
    }

    pub fn thumb_url(&self) -> String {
        format!(
            "https://acode.app/plugin/{}",
            urlencoding::encode(self.id())
        )
    }
}

/// A styled metadata pill.
#[derive(Clone)]
pub struct PillSpec {
    pub text: String,
    pub fill: String,
    pub fg: String,
}

pub fn meta_pills(ctx: &CardContext, include_updated: bool) -> Vec<PillSpec> {
    let f = ctx.features();
    let theme = ctx.theme;
    let mut pills = Vec::new();
    if f.version {
        if let Some(v) = ctx.version() {
            pills.push(PillSpec {
                text: format!("v{v}"),
                fill: blend(&theme.bg, &theme.accent, 0.16),
                fg: theme.accent.clone(),
            });
        }
    }
    if f.editor {
        if let Some(ed) = ctx.editor() {
            pills.push(PillSpec {
                text: ed,
                fill: theme.chip.clone(),
                fg: theme.muted.clone(),
            });
        }
    }
    if f.license {
        if let Some(lic) = ctx.license() {
            pills.push(PillSpec {
                text: lic.to_string(),
                fill: theme.chip.clone(),
                fg: theme.muted.clone(),
            });
        }
    }
    if f.price {
        let is_free = ctx.is_free();
        pills.push(PillSpec {
            text: ctx.price(),
            fill: if is_free {
                blend(&theme.bg, &theme.good, 0.16)
            } else {
                blend(&theme.bg, &theme.star, 0.18)
            },
            fg: if is_free {
                theme.good.clone()
            } else {
                theme.star.clone()
            },
        });
    }
    if include_updated && f.updated {
        if let Some(date) = ctx.updated_str() {
            pills.push(PillSpec {
                text: format!("Updated {date}"),
                fill: theme.chip.clone(),
                fg: theme.muted.clone(),
            });
        }
    }
    pills
}

/// Draws as many pills as fit between x_start and max_x. Returns the final x.
#[allow(clippy::too_many_arguments)]
pub fn append_pills(
    svg_out: &mut String,
    mut x: f64,
    max_x: f64,
    y: f64,
    height: f64,
    fs: f64,
    pad: f64,
    gap: f64,
    pills: &[PillSpec],
) -> f64 {
    for pill in pills {
        let w = svg::chip_width(&pill.text, fs, pad, true, false);
        if x + w > max_x + 0.5 && x > 0.0 && !svg_out.is_empty() {
            // Still draw the first pill even if the available slot is tight.
            if x > max_x {
                break;
            }
        }
        if x + w > max_x + 0.5 {
            break;
        }
        svg_out.push_str(&svg::chip(
            x, y, &pill.text, fs, height, pad, &pill.fill, &pill.fg, true, false, None,
        ));
        x += w + gap;
    }
    x
}

pub fn keyword_chip(
    x: f64,
    y: f64,
    text: &str,
    fs: f64,
    height: f64,
    pad: f64,
    theme: &Theme,
) -> String {
    let fill = blend(&theme.bg, &theme.accent, 0.14);
    let stroke = blend(&theme.bg, &theme.accent, 0.28);
    svg::chip(
        x,
        y,
        text,
        fs,
        height,
        pad,
        &fill,
        &theme.accent,
        false,
        false,
        Some(&stroke),
    )
}

/// Greedy single-row keyword chips with a trailing +N overflow chip.
#[allow(clippy::too_many_arguments)]
pub fn layout_keyword_chips(
    keywords: &[String],
    max_width: f64,
    fs: f64,
    pad: f64,
    max_chips: usize,
    prefix: &str,
) -> Vec<(String, f64)> {
    let gap = 6.0;
    let mut out: Vec<(String, f64)> = Vec::new();
    let mut used = 0.0;
    let mut i = 0usize;
    while i < keywords.len() && out.len() < max_chips {
        let label = format!("{prefix}{}", keywords[i]);
        let w = svg::chip_width(&label, fs, pad, false, false);
        let needed = if out.is_empty() { w } else { used + gap + w };
        if !out.is_empty() && needed > max_width {
            break;
        }
        out.push((label, w));
        used = needed;
        i += 1;
    }
    if i < keywords.len() {
        loop {
            let remaining = keywords.len() - out.len();
            let label = format!("+{remaining}");
            let w = svg::chip_width(&label, fs, pad, false, false);
            let needed = if out.is_empty() { w } else { used + gap + w };
            if needed <= max_width || out.is_empty() {
                if needed <= max_width {
                    out.push((label, w));
                }
                break;
            }
            out.pop();
            used = 0.0;
            for (idx, (_, w)) in out.iter().enumerate() {
                used += if idx == 0 { *w } else { gap + *w };
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Inline stat pieces (icon + value + suffix)
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub enum InlineStatKind {
    Downloads(String),
    Rating {
        stars: Option<f32>,
        value: String,
        suffix: String,
    },
    Comments(String),
    Updated(String),
}

#[derive(Clone)]
pub struct InlineStat {
    pub kind: InlineStatKind,
    pub width: f64,
}

#[derive(Clone, Copy)]
pub struct InlineStatSizes {
    pub value_fs: f64,
    pub suffix_fs: f64,
    pub star_size: f64,
    pub star_gap: f64,
    pub icon_size: f64,
    pub icon_gap: f64,
}

pub fn build_inline_stats(ctx: &CardContext, sizes: InlineStatSizes) -> Vec<InlineStat> {
    let f = ctx.features();
    let mut items = Vec::new();
    if f.stats {
        let dl = ctx.downloads_str();
        let w = sizes.icon_size
            + sizes.icon_gap
            + svg::text_width(&dl, sizes.value_fs, true, false)
            + svg::text_width(" downloads", sizes.suffix_fs, false, false);
        items.push(InlineStat {
            kind: InlineStatKind::Downloads(dl),
            width: w,
        });

        let stars_total = sizes.star_size * 5.0 + sizes.star_gap * 4.0;
        match ctx.rating_stars {
            Some(stars) => {
                let value = format!("{stars:.2}");
                let value = value
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string();
                let suffix = ctx
                    .rating_percent
                    .map(|p| format!("({p}%)"))
                    .unwrap_or_default();
                let mut w =
                    stars_total + 7.0 + svg::text_width(&value, sizes.value_fs, true, false);
                if !suffix.is_empty() {
                    w += 4.0 + svg::text_width(&suffix, sizes.suffix_fs, false, false);
                }
                items.push(InlineStat {
                    kind: InlineStatKind::Rating {
                        stars: Some(stars),
                        value,
                        suffix,
                    },
                    width: w,
                });
            }
            None => {
                let suffix = "Unrated".to_string();
                let w = stars_total + 7.0 + svg::text_width(&suffix, sizes.suffix_fs, false, false);
                items.push(InlineStat {
                    kind: InlineStatKind::Rating {
                        stars: None,
                        value: String::new(),
                        suffix,
                    },
                    width: w,
                });
            }
        }
    }
    if f.comments {
        let value = ctx.comments_str();
        let w = sizes.icon_size
            + sizes.icon_gap
            + svg::text_width(&value, sizes.value_fs, true, false)
            + svg::text_width(" comments", sizes.suffix_fs, false, false);
        items.push(InlineStat {
            kind: InlineStatKind::Comments(value),
            width: w,
        });
    }
    if f.updated {
        if let Some(date) = ctx.updated_str() {
            let date_fs = sizes.suffix_fs + 0.8;
            let w = sizes.icon_size
                + sizes.icon_gap
                + svg::text_width("Updated ", sizes.suffix_fs, false, false)
                + svg::text_width(date, date_fs, true, false);
            items.push(InlineStat {
                kind: InlineStatKind::Updated(date.to_string()),
                width: w,
            });
        }
    }
    items
}

#[allow(clippy::too_many_arguments)]
pub fn render_inline_stat(
    item: &InlineStat,
    x: f64,
    y: f64,
    row_h: f64,
    sizes: InlineStatSizes,
    theme: &Theme,
    defs: &mut String,
) -> String {
    let baseline = y + row_h / 2.0 + sizes.value_fs * 0.36;
    match &item.kind {
        InlineStatKind::Downloads(value) => {
            let icon_y = y + (row_h - sizes.icon_size) / 2.0;
            let icon = svg::stroke_icon("download", x, icon_y, sizes.icon_size, &theme.accent, 2.0);
            let tx = x + sizes.icon_size + sizes.icon_gap;
            format!(
                r##"{icon}<text x="{}" y="{}" font-family="{}" font-size="{}"><tspan font-weight="700" fill="{}">{}</tspan><tspan dx="4" font-weight="500" fill="{}">downloads</tspan></text>"##,
                svg::n(tx),
                svg::n(baseline),
                SANS,
                svg::n(sizes.value_fs),
                theme.fg,
                svg::esc(value),
                theme.muted,
            )
        }
        InlineStatKind::Rating {
            stars,
            value,
            suffix,
        } => {
            let stars_total = sizes.star_size * 5.0 + sizes.star_gap * 4.0;
            let star_y = y + (row_h - sizes.star_size) / 2.0;
            let (star_svg, _) = svg::star_row(
                x,
                star_y,
                *stars,
                sizes.star_size,
                sizes.star_gap,
                theme,
                defs,
            );
            let tx = x + stars_total + 7.0;
            if let Some(_) = stars {
                format!(
                    r##"{star_svg}<text x="{}" y="{}" font-family="{}" font-size="{}"><tspan font-weight="700" fill="{}">{}</tspan><tspan dx="4" font-weight="500" fill="{}">{}</tspan></text>"##,
                    svg::n(tx),
                    svg::n(baseline),
                    SANS,
                    svg::n(sizes.value_fs),
                    theme.fg,
                    svg::esc(value),
                    theme.muted,
                    svg::esc(suffix),
                )
            } else {
                format!(
                    r##"{star_svg}<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="500" fill="{}">{}</text>"##,
                    svg::n(tx),
                    svg::n(baseline),
                    SANS,
                    svg::n(sizes.suffix_fs),
                    theme.muted,
                    svg::esc(suffix),
                )
            }
        }
        InlineStatKind::Comments(value) => {
            let icon_y = y + (row_h - sizes.icon_size) / 2.0;
            let icon = svg::stroke_icon("comment", x, icon_y, sizes.icon_size, &theme.accent, 2.0);
            let tx = x + sizes.icon_size + sizes.icon_gap;
            format!(
                r##"{icon}<text x="{}" y="{}" font-family="{}" font-size="{}"><tspan font-weight="700" fill="{}">{}</tspan><tspan dx="4" font-weight="500" fill="{}">comments</tspan></text>"##,
                svg::n(tx),
                svg::n(baseline),
                SANS,
                svg::n(sizes.value_fs),
                theme.fg,
                svg::esc(value),
                theme.muted,
            )
        }
        InlineStatKind::Updated(date) => {
            let icon_y = y + (row_h - sizes.icon_size) / 2.0;
            let icon = svg::stroke_icon("calendar", x, icon_y, sizes.icon_size, &theme.accent, 2.0);
            let tx = x + sizes.icon_size + sizes.icon_gap;
            format!(
                r##"{icon}<text x="{}" y="{}" font-family="{}" font-size="{}"><tspan font-weight="500" fill="{}">Updated</tspan><tspan dx="3.5" font-weight="600" font-size="{}" fill="{}">{}</tspan></text>"##,
                svg::n(tx),
                svg::n(baseline),
                SANS,
                svg::n(sizes.suffix_fs),
                theme.muted,
                svg::n(sizes.suffix_fs + 0.8),
                theme.fg,
                svg::esc(date),
            )
        }
    }
}

pub fn icon_group(icon_svg: String) -> String {
    format!(r##"<g class="ac-float">{icon_svg}</g>"##)
}

pub fn finalize(
    width: f64,
    height: f64,
    ctx: &CardContext,
    mut defs: String,
    body: String,
) -> String {
    if ctx.options.animated {
        defs.push_str(
            r##"<style>@keyframes acFloat{0%,100%{transform:translateY(0)}50%{transform:translateY(-3px)}}@keyframes acPulse{0%,100%{opacity:1}50%{opacity:.55}}@keyframes acBlink{0%,45%{opacity:1}50%,100%{opacity:0}}.ac-float{animation:acFloat 4s ease-in-out infinite}.ac-glow{animation:acPulse 5s ease-in-out infinite}.ac-blink{animation:acBlink 1.1s steps(1,end) infinite}@media (prefers-reduced-motion:reduce){.ac-float,.ac-glow,.ac-blink{animation:none}}</style>"##,
        );
    }
    let (out_w, out_h) = match ctx.options.width {
        Some(target_w) => {
            let scale = target_w as f64 / width;
            (target_w as f64, (height * scale * 100.0).round() / 100.0)
        }
        None => (width, height),
    };
    let title = format!("{} — Acode plugin card", ctx.name());
    let desc = format!(
        "{} by {} · {} downloads · {}",
        ctx.name(),
        ctx.author().unwrap_or("unknown author"),
        ctx.downloads_str(),
        ctx.thumb_url()
    );
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}" role="img" aria-label="{}">
<title>{}</title>
<desc>{}</desc>
<defs>{}</defs>
{}
</svg>"##,
        svg::n(out_w),
        svg::n(out_h),
        svg::n(width),
        svg::n(height),
        svg::esc(&format!("{} plugin card", ctx.name())),
        svg::esc(&title),
        svg::esc(&desc),
        defs,
        body,
    )
}

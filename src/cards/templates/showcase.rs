use crate::cards::svg::{self, MONO, SANS};
use crate::cards::templates::shared::{
    self, CardContext, InlineStatSizes, append_pills, build_inline_stats, icon_group, keyword_chip,
    meta_pills, render_inline_stat,
};
use crate::cards::theme::blend;

// ---------------------------------------------------------------------------
// Banner (1200x630)
// ---------------------------------------------------------------------------

struct BannerStat {
    label: &'static str,
    value: String,
    icon: &'static str,
    solid: bool,
    value_fs: f64,
    width: f64,
}

pub fn render_banner(ctx: &CardContext) -> (f64, f64, String, String) {
    let theme = ctx.theme;
    let f = ctx.features();
    let w = 1200.0_f64;
    let h = 630.0_f64;
    let pad = 64.0_f64;
    let right = w - pad;
    let inner_w = right - pad;
    let top = 52.0_f64;
    let has_icon = f.icon;
    let icon_size = 144.0_f64;
    let text_x = if has_icon {
        pad + icon_size + 38.0
    } else {
        72.0
    };
    let max_w = right - text_x;
    let mut defs = String::new();

    let mut brand_svg = String::new();
    let mut brand_w = 0.0_f64;
    if f.branding {
        let (s, bw) = svg::brand_pill(right, 50.0, theme);
        brand_svg = s;
        brand_w = bw;
    }

    let name_max_w = if f.branding {
        (max_w - brand_w - 20.0).max(200.0)
    } else {
        max_w
    };
    let name_size = svg::fit_font_size(
        ctx.name(),
        name_max_w,
        &[64.0, 56.0, 48.0, 42.0, 36.0, 30.0],
        true,
        false,
    );
    let name_text = svg::truncate_text(ctx.name(), name_max_w, name_size, true, false);
    let name_h = name_size * 1.14;

    let pills = meta_pills(ctx, false);
    let has_author = f.author && ctx.author().is_some();
    let verified = f.verified && ctx.verified() && has_author;
    let mut meta_svg = String::new();
    let meta_row_h = 34.0_f64;
    if has_author || !pills.is_empty() {
        let author_fs = 21.0_f64;
        let mut cursor_x = text_x;
        if has_author {
            let budget = if pills.is_empty() {
                max_w
            } else {
                (max_w * 0.5).max(180.0)
            };
            let budget = (budget - if verified { 30.0 } else { 0.0 }).max(80.0);
            let raw = format!("by {}", ctx.author().unwrap_or(""));
            let shown = svg::truncate_text(&raw, budget, author_fs, false, false);
            meta_svg.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="500" fill="{}">{}</text>"##,
                svg::n(text_x),
                svg::n(meta_row_h / 2.0 + author_fs * 0.36),
                SANS,
                svg::n(author_fs),
                theme.muted,
                svg::esc(&shown),
            ));
            cursor_x += svg::text_width(&shown, author_fs, false, false);
            if verified {
                meta_svg.push_str(&svg::verified_badge(
                    cursor_x + 8.0,
                    (meta_row_h - 22.0) / 2.0,
                    22.0,
                    &theme.accent,
                ));
                cursor_x += 8.0 + 22.0;
            }
            cursor_x += 18.0;
        }
        append_pills(
            &mut meta_svg,
            cursor_x,
            right,
            (meta_row_h - 32.0) / 2.0,
            32.0,
            14.0,
            13.0,
            10.0,
            &pills,
        );
    }
    let meta_h = if meta_svg.is_empty() { 0.0 } else { meta_row_h };
    let text_block_h = name_h + if meta_h > 0.0 { 10.0 + meta_h } else { 0.0 };
    let text_top = top
        + if has_icon {
            ((icon_size - text_block_h) / 2.0).max(0.0)
        } else {
            0.0
        };
    let header_bottom = (top + if has_icon { icon_size } else { 0.0 })
        .max(text_top + text_block_h)
        .max(if has_icon { 0.0 } else { top });

    let mut content = String::new();
    content.push_str(&format!(
        r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
        svg::n(text_x),
        svg::n(text_top + name_size * 0.95),
        SANS,
        svg::n(name_size),
        theme.fg,
        svg::esc(&name_text),
    ));
    if !meta_svg.is_empty() {
        content.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(text_top + name_h + 10.0),
            meta_svg
        ));
    }

    let mut cursor = header_bottom + 26.0;
    let mut any = false;
    if f.description && !ctx.description.is_empty() {
        let lines = svg::wrap_text(&ctx.description, inner_w, 21.0, 4, false, false);
        if !lines.is_empty() {
            let color = blend(&theme.fg, &theme.bg, 0.12);
            for (i, line) in lines.iter().enumerate() {
                content.push_str(&format!(
                    r##"<text x="{}" y="{}" font-family="{}" font-size="21" fill="{}">{}</text>"##,
                    svg::n(pad),
                    svg::n(cursor + 19.0 + i as f64 * 32.0),
                    SANS,
                    color,
                    svg::esc(line),
                ));
            }
            cursor += lines.len() as f64 * 32.0;
            any = true;
        }
    }
    if f.keywords && !ctx.keywords.is_empty() {
        if any {
            cursor += 22.0;
        }
        let chips = shared::layout_keyword_chips(&ctx.keywords, inner_w, 13.5, 12.0, 10, "#");
        if !chips.is_empty() {
            let mut x = pad;
            for (label, width) in &chips {
                content.push_str(&keyword_chip(x, cursor, label, 13.5, 34.0, 12.0, theme));
                x += width + 8.0;
            }
        }
    }

    // Anchored stat blocks
    let mut stats: Vec<BannerStat> = Vec::new();
    let val_fs = 26.0_f64;
    let label_fs = 11.5_f64;
    let icon_box = 44.0_f64;
    let icon_gap = 14.0_f64;
    if f.stats {
        let value = ctx.downloads_str();
        let label = "DOWNLOADS";
        let width = icon_box
            + icon_gap
            + svg::text_width(&value, val_fs, true, false)
                .max(svg::text_width(label, label_fs, true, false) + label.len() as f64 * 0.8);
        stats.push(BannerStat {
            label,
            value,
            icon: "download",
            solid: false,
            value_fs: val_fs,
            width,
        });

        let (value, label) = match ctx.rating_stars {
            Some(stars) => (format!("{stars:.1} / 5"), "RATING"),
            None => ("Unrated".to_string(), "RATING"),
        };
        let width = icon_box
            + icon_gap
            + svg::text_width(&value, val_fs, true, false)
                .max(svg::text_width(label, label_fs, true, false) + label.len() as f64 * 0.8);
        stats.push(BannerStat {
            label,
            value,
            icon: "star",
            solid: true,
            value_fs: val_fs,
            width,
        });
    }
    if f.comments {
        let value = ctx.comments_str();
        let label = "COMMENTS";
        let width = icon_box
            + icon_gap
            + svg::text_width(&value, val_fs, true, false)
                .max(svg::text_width(label, label_fs, true, false) + label.len() as f64 * 0.8);
        stats.push(BannerStat {
            label,
            value,
            icon: "comment",
            solid: false,
            value_fs: val_fs,
            width,
        });
    }
    if f.updated {
        if let Some(date) = ctx.updated_str() {
            let value = date.to_string();
            let label = "UPDATED";
            let width = icon_box
                + icon_gap
                + svg::text_width(&value, 21.0, true, false)
                    .max(svg::text_width(label, label_fs, true, false) + label.len() as f64 * 0.8);
            stats.push(BannerStat {
                label,
                value,
                icon: "calendar",
                solid: false,
                value_fs: 21.0,
                width,
            });
        }
    }

    if !stats.is_empty() {
        let stats_top = if f.branding { 520.0 } else { 532.0 };
        content.push_str(&svg::divider_line(pad, right, stats_top - 22.0, theme));
        let gap = 38.0_f64;
        let mut x = pad;
        for stat in &stats {
            if x + stat.width > right + 0.5 && x > pad {
                break;
            }
            let tint = blend(&theme.bg, &theme.accent, 0.16);
            content.push_str(&format!(
                r##"<rect x="{}" y="{}" width="{}" height="{}" rx="12" fill="{}"/>"##,
                svg::n(x),
                svg::n(stats_top),
                svg::n(icon_box),
                svg::n(icon_box),
                tint,
            ));
            let icon_color = if stat.icon == "star" {
                theme.star.as_str()
            } else {
                theme.accent.as_str()
            };
            if stat.solid {
                content.push_str(&svg::solid_icon(
                    "star",
                    x + 11.0,
                    stats_top + 11.0,
                    22.0,
                    icon_color,
                ));
            } else {
                content.push_str(&svg::stroke_icon(
                    stat.icon,
                    x + 11.0,
                    stats_top + 11.0,
                    22.0,
                    icon_color,
                    2.0,
                ));
            }
            content.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
                svg::n(x + icon_box + icon_gap),
                svg::n(stats_top + 21.0),
                SANS,
                svg::n(stat.value_fs),
                theme.fg,
                svg::esc(&stat.value),
            ));
            content.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="600" letter-spacing="0.8" fill="{}">{}</text>"##,
                svg::n(x + icon_box + icon_gap),
                svg::n(stats_top + 40.0),
                SANS,
                svg::n(label_fs),
                theme.muted,
                stat.label,
            ));
            x += stat.width + gap;
        }
    }

    if f.branding {
        content.push_str(&format!(
            r##"<text x="{}" y="606" text-anchor="end" font-family="{}" font-size="13" fill="{}">acode.app/plugin/{}</text>"##,
            svg::n(right),
            MONO,
            theme.muted,
            svg::esc(ctx.id()),
        ));
    }

    let bg = svg::background(w, h, ctx.options.radius, theme, &mut defs, None);
    let mut body = String::new();
    body.push_str(&bg);
    if !brand_svg.is_empty() {
        body.push_str(&brand_svg);
    }
    body.push_str(&content);
    if has_icon {
        let icon = svg::icon_block(
            pad,
            top,
            icon_size,
            30.0,
            ctx.icon_uri,
            ctx.name(),
            theme,
            &mut defs,
        );
        body.push_str(&icon_group(icon));
    }
    (w, h, defs, body)
}

// ---------------------------------------------------------------------------
// Tile
// ---------------------------------------------------------------------------

fn tile_keyword_rows(
    keywords: &[String],
    max_w: f64,
    fs: f64,
    pad: f64,
    max_rows: usize,
) -> Vec<Vec<(String, f64)>> {
    let gap = 6.0_f64;
    let mut rows: Vec<Vec<(String, f64)>> = Vec::new();
    let mut idx = 0usize;
    while idx < keywords.len() && rows.len() < max_rows {
        let mut row: Vec<(String, f64)> = Vec::new();
        let mut used = 0.0_f64;
        while idx < keywords.len() {
            let label = format!("#{}", keywords[idx]);
            let w = svg::chip_width(&label, fs, pad, false, false);
            let need = if row.is_empty() { w } else { used + gap + w };
            if need > max_w && !row.is_empty() {
                break;
            }
            row.push((label, w));
            used = need;
            idx += 1;
            if row.len() >= 8 {
                break;
            }
        }
        if row.is_empty() {
            break;
        }
        rows.push(row);
    }
    if idx < keywords.len() {
        let remaining = keywords.len() - idx;
        let label = format!("+{remaining}");
        let w = svg::chip_width(&label, fs, pad, false, false);
        if let Some(last) = rows.last_mut() {
            loop {
                let used: f64 = last.iter().map(|(_, w)| *w).sum::<f64>()
                    + gap * last.len().saturating_sub(1) as f64;
                if last.is_empty() || used + gap + w <= max_w {
                    break;
                }
                last.pop();
            }
            last.push((label, w));
        } else {
            rows.push(vec![(label, w)]);
        }
    }
    rows
}

pub fn render_tile(ctx: &CardContext) -> (f64, f64, String, String) {
    let theme = ctx.theme;
    let f = ctx.features();
    let w = 440.0_f64;
    let cx = w / 2.0;
    let pad = 28.0_f64;
    let max_w = w - pad * 2.0;
    let top = 28.0_f64;
    let bottom = 24.0_f64;
    let mut defs = String::new();

    let mut content = String::new();
    let mut y = top;
    let mut bottom_edge;

    if f.icon {
        let icon_size = 96.0_f64;
        let icon_x = cx - icon_size / 2.0;
        let icon = svg::icon_block(
            icon_x,
            top,
            icon_size,
            24.0,
            ctx.icon_uri,
            ctx.name(),
            theme,
            &mut defs,
        );
        content.push_str(&icon_group(icon));
        bottom_edge = top + icon_size;
        y = bottom_edge + 16.0;
    }

    // Name
    let name_size = svg::fit_font_size(ctx.name(), max_w, &[27.0, 23.0, 20.0, 17.0], true, false);
    let name_text = svg::truncate_text(ctx.name(), max_w, name_size, true, false);
    let name_h = name_size * 1.16;
    content.push_str(&format!(
        r##"<text x="{}" y="{}" text-anchor="middle" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
        svg::n(cx),
        svg::n(y + name_size * 0.96),
        SANS,
        svg::n(name_size),
        theme.fg,
        svg::esc(&name_text),
    ));
    bottom_edge = y + name_h;
    y = bottom_edge + 6.0;

    // Author
    if f.author {
        if let Some(author) = ctx.author() {
            let verified = f.verified && ctx.verified();
            let author_fs = 14.0_f64;
            let reserve = if verified { 20.0 } else { 0.0 };
            let raw = format!("by {author}");
            let shown = svg::truncate_text(&raw, max_w - reserve, author_fs, false, false);
            let tw = svg::text_width(&shown, author_fs, false, false);
            let total = tw + if verified { 5.0 + 15.0 } else { 0.0 };
            let start_x = cx - total / 2.0;
            let row_h = 20.0_f64;
            content.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="500" fill="{}">{}</text>"##,
                svg::n(start_x),
                svg::n(y + 14.5),
                SANS,
                svg::n(author_fs),
                theme.muted,
                svg::esc(&shown),
            ));
            if verified {
                content.push_str(&svg::verified_badge(
                    start_x + tw + 5.0,
                    y + (row_h - 15.0) / 2.0,
                    15.0,
                    &theme.accent,
                ));
            }
            bottom_edge = y + row_h;
            y = bottom_edge + 7.0;
        }
    }

    // Meta pills centered
    let pills = meta_pills(ctx, false);
    if !pills.is_empty() {
        let pill_fs = 10.5_f64;
        let pill_h = 24.0_f64;
        let pill_pad = 8.5_f64;
        let gap = 6.0_f64;
        let mut sized: Vec<(&crate::cards::templates::shared::PillSpec, f64)> = pills
            .iter()
            .map(|p| (p, svg::chip_width(&p.text, pill_fs, pill_pad, true, false)))
            .collect();
        let total_of = |list: &[(&crate::cards::templates::shared::PillSpec, f64)]| -> f64 {
            list.iter().map(|(_, w)| *w).sum::<f64>() + gap * list.len().saturating_sub(1) as f64
        };
        while total_of(&sized) > max_w && sized.len() > 1 {
            sized.pop();
        }
        let total = total_of(&sized);
        if total <= max_w {
            let mut x = cx - total / 2.0;
            for (pill, pw) in &sized {
                content.push_str(&svg::chip(
                    x, y, &pill.text, pill_fs, pill_h, pill_pad, &pill.fill, &pill.fg, true, false,
                    None,
                ));
                x += *pw + gap;
            }
            bottom_edge = y + pill_h;
            y = bottom_edge + 8.0;
        }
    }

    // Description
    if f.description && !ctx.description.is_empty() {
        let lines = svg::wrap_text(&ctx.description, w - 64.0, 13.0, 2, false, false);
        if !lines.is_empty() {
            for (i, line) in lines.iter().enumerate() {
                content.push_str(&format!(
                    r##"<text x="{}" y="{}" text-anchor="middle" font-family="{}" font-size="13" fill="{}">{}</text>"##,
                    svg::n(cx),
                    svg::n(y + 14.0 + i as f64 * 19.0),
                    SANS,
                    theme.muted,
                    svg::esc(line),
                ));
            }
            bottom_edge = y + lines.len() as f64 * 19.0;
            y = bottom_edge + 8.0;
        }
    }

    // Keywords (up to 2 centered rows)
    if f.keywords && !ctx.keywords.is_empty() {
        let kw_fs = 10.5_f64;
        let kw_h = 23.0_f64;
        let kw_pad = 8.0_f64;
        let gap = 6.0_f64;
        let rows = tile_keyword_rows(&ctx.keywords, max_w, kw_fs, kw_pad, 2);
        if !rows.is_empty() {
            let mut row_y = y;
            for row in &rows {
                let row_w: f64 = row.iter().map(|(_, w)| *w).sum::<f64>()
                    + gap * row.len().saturating_sub(1) as f64;
                let mut x = cx - row_w / 2.0;
                for (label, width) in row {
                    content.push_str(&keyword_chip(x, row_y, label, kw_fs, kw_h, kw_pad, theme));
                    x += *width + gap;
                }
                bottom_edge = row_y + kw_h;
                row_y = bottom_edge + 6.0;
            }
            y = bottom_edge + 8.0;
        }
    }

    // Inline stats centered
    let sizes = InlineStatSizes {
        value_fs: 13.5,
        suffix_fs: 12.0,
        star_size: 12.0,
        star_gap: 2.0,
        icon_size: 15.0,
        icon_gap: 6.0,
    };
    let mut stats = build_inline_stats(ctx, sizes);
    let stat_gap = 14.0_f64;
    let total_of = |items: &[shared::InlineStat]| -> f64 {
        items.iter().map(|i| i.width).sum::<f64>() + stat_gap * items.len().saturating_sub(1) as f64
    };
    while total_of(&stats) > max_w && stats.len() > 1 {
        stats.pop();
    }
    if !stats.is_empty() {
        let total = total_of(&stats);
        if total <= max_w + 0.5 {
            let mut x = cx - total / 2.0;
            for item in &stats {
                content.push_str(&render_inline_stat(
                    item, x, y, 26.0, sizes, theme, &mut defs,
                ));
                x += item.width + stat_gap;
            }
            bottom_edge = y + 26.0;
            y = bottom_edge + 8.0;
        }
    }

    // Branding
    if f.branding {
        content.push_str(&format!(
            r##"<text x="{}" y="{}" text-anchor="middle" font-family="{}" font-size="10.5" font-weight="600" letter-spacing="1.2" fill="{}" fill-opacity="0.85">ACODE.APP</text>"##,
            svg::n(cx),
            svg::n(y + 9.0),
            SANS,
            theme.muted,
        ));
        bottom_edge = y + 14.0;
    }

    let height = bottom_edge + bottom;
    let bg = svg::background(w, height, ctx.options.radius, theme, &mut defs, None);
    let body = format!("{bg}{content}");
    (w, height, defs, body)
}

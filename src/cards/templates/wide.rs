use crate::cards::svg::{self, SANS};
use crate::cards::templates::shared::{
    self, CardContext, InlineStatSizes, append_pills, build_inline_stats, icon_group, keyword_chip,
    meta_pills, render_inline_stat,
};

// ---------------------------------------------------------------------------
// Hero
// ---------------------------------------------------------------------------

pub fn render_hero(ctx: &CardContext) -> (f64, f64, String, String) {
    let theme = ctx.theme;
    let f = ctx.features();
    let w = 900.0_f64;
    let right = w - 36.0;
    let has_icon = f.icon;
    let icon_size = 116.0_f64;
    let text_x = if has_icon {
        36.0 + icon_size + 30.0
    } else {
        40.0
    };
    let max_w = right - text_x;
    let mut defs = String::new();

    let mut brand_svg = String::new();
    let mut brand_w = 0.0_f64;
    if f.branding {
        let (s, bw) = svg::brand_pill(right, 24.0, theme);
        brand_svg = s;
        brand_w = bw;
    }

    let name_max_w = if f.branding {
        (max_w - brand_w - 16.0).max(140.0)
    } else {
        max_w
    };
    let name_size = svg::fit_font_size(
        ctx.name(),
        name_max_w,
        &[40.0, 36.0, 32.0, 28.0, 24.0],
        true,
        false,
    );
    let name_text = svg::truncate_text(ctx.name(), name_max_w, name_size, true, false);
    let name_h = name_size * 1.18;

    // Meta row
    let pills = meta_pills(ctx, false);
    let has_author = f.author && ctx.author().is_some();
    let verified = f.verified && ctx.verified() && has_author;
    let mut meta_svg = String::new();
    let meta_h;
    if has_author || !pills.is_empty() {
        meta_h = 26.0;
        let author_fs = 16.0;
        let mut cursor_x = text_x;
        if has_author {
            let budget = if pills.is_empty() {
                max_w
            } else {
                (max_w * 0.55).max(140.0)
            };
            let budget = (budget - if verified { 22.0 } else { 0.0 }).max(60.0);
            let raw = format!("by {}", ctx.author().unwrap_or(""));
            let shown = svg::truncate_text(&raw, budget, author_fs, false, false);
            meta_svg.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="500" fill="{}">{}</text>"##,
                svg::n(text_x),
                svg::n(9.0 + author_fs * 0.42 + 6.0),
                SANS,
                svg::n(author_fs),
                theme.muted,
                svg::esc(&shown),
            ));
            cursor_x += svg::text_width(&shown, author_fs, false, false);
            if verified {
                meta_svg.push_str(&svg::verified_badge(
                    cursor_x + 6.0,
                    5.0,
                    16.0,
                    &theme.accent,
                ));
                cursor_x += 6.0 + 16.0;
            }
            cursor_x += 14.0;
        }
        append_pills(
            &mut meta_svg,
            cursor_x,
            right,
            1.0,
            24.0,
            11.5,
            9.0,
            8.0,
            &pills,
        );
    } else {
        meta_h = 0.0;
    }

    // Description
    let desc_lines = if f.description && !ctx.description.is_empty() {
        svg::wrap_text(&ctx.description, max_w, 15.5, 2, false, false)
    } else {
        Vec::new()
    };

    // Keywords
    let kw_chips = if f.keywords && !ctx.keywords.is_empty() {
        shared::layout_keyword_chips(&ctx.keywords, max_w, 11.5, 9.0, 7, "#")
    } else {
        Vec::new()
    };

    // Stats
    let stat_sizes = InlineStatSizes {
        value_fs: 15.5,
        suffix_fs: 13.5,
        star_size: 14.0,
        star_gap: 3.0,
        icon_size: 17.0,
        icon_gap: 7.0,
    };
    let stat_items = build_inline_stats(ctx, stat_sizes);
    let mut stats_svg = String::new();
    let mut stat_x = text_x;
    let stat_gap = 22.0;
    for item in &stat_items {
        if !stats_svg.is_empty() && stat_x + item.width > right + 0.5 {
            break;
        }
        stats_svg.push_str(&render_inline_stat(
            item, stat_x, 0.0, 30.0, stat_sizes, theme, &mut defs,
        ));
        stat_x += item.width + stat_gap;
    }

    // Assemble vertical stack relative to y=0
    let mut stack = String::new();
    let mut cursor_y = 0.0_f64;
    stack.push_str(&format!(
        r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
        svg::n(text_x),
        svg::n(name_size * 0.96),
        SANS,
        svg::n(name_size),
        theme.fg,
        svg::esc(&name_text),
    ));
    cursor_y += name_h;

    if !meta_svg.is_empty() {
        cursor_y += 8.0;
        stack.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(cursor_y),
            meta_svg
        ));
        cursor_y += meta_h;
    }
    if !desc_lines.is_empty() {
        cursor_y += 12.0;
        let mut desc_svg = String::new();
        for (i, line) in desc_lines.iter().enumerate() {
            desc_svg.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="15.5" fill="{}">{}</text>"##,
                svg::n(text_x),
                svg::n(16.5 + i as f64 * 22.0),
                SANS,
                theme.muted,
                svg::esc(line),
            ));
        }
        stack.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(cursor_y),
            desc_svg
        ));
        cursor_y += desc_lines.len() as f64 * 22.0;
    }
    if !kw_chips.is_empty() {
        cursor_y += 13.0;
        let mut kw_svg = String::new();
        let mut x = text_x;
        for (label, width) in &kw_chips {
            kw_svg.push_str(&keyword_chip(x, 0.0, label, 11.5, 26.0, 9.0, theme));
            x += width + 6.0;
        }
        stack.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(cursor_y),
            kw_svg
        ));
        cursor_y += 26.0;
    }
    if !stats_svg.is_empty() {
        cursor_y += 14.0;
        stack.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(cursor_y),
            stats_svg
        ));
        cursor_y += 30.0;
    }
    let content_h = cursor_y;
    let min_h = if has_icon { icon_size + 46.0 } else { 96.0 };
    let height = (content_h + 30.0 + 28.0).max(min_h);
    let offset = ((height - content_h) / 2.0).max(22.0);

    let bg = svg::background(w, height, ctx.options.radius, theme, &mut defs, None);
    let mut body = String::new();
    body.push_str(&bg);
    if !brand_svg.is_empty() {
        body.push_str(&brand_svg);
    }
    body.push_str(&format!(
        r##"<g transform="translate(0 {})">{}</g>"##,
        svg::n(offset),
        stack
    ));
    if has_icon {
        let icon_y = (height - icon_size) / 2.0;
        let icon = svg::icon_block(
            36.0,
            icon_y,
            icon_size,
            24.0,
            ctx.icon_uri,
            ctx.name(),
            theme,
            &mut defs,
        );
        body.push_str(&icon_group(icon));
    }
    (w, height, defs, body)
}

// ---------------------------------------------------------------------------
// Compact
// ---------------------------------------------------------------------------

pub fn render_compact(ctx: &CardContext) -> (f64, f64, String, String) {
    let theme = ctx.theme;
    let f = ctx.features();
    let w = 640.0_f64;
    let right = w - 24.0;
    let has_icon = f.icon;
    let icon_size = 80.0_f64;
    let text_x = if has_icon {
        24.0 + icon_size + 20.0
    } else {
        28.0
    };
    let max_w = right - text_x;
    let mut defs = String::new();

    let name_size = svg::fit_font_size(ctx.name(), max_w, &[27.0, 24.0, 21.0, 18.5], true, false);
    let name_text = svg::truncate_text(ctx.name(), max_w, name_size, true, false);
    let name_h = name_size * 1.16;

    let pills = meta_pills(ctx, false);
    let has_author = f.author && ctx.author().is_some();
    let verified = f.verified && ctx.verified() && has_author;
    let mut meta_svg = String::new();
    let mut meta_h = 0.0_f64;
    if has_author || !pills.is_empty() {
        meta_h = 22.0;
        let author_fs = 14.5;
        let mut cursor_x = text_x;
        if has_author {
            let budget = if pills.is_empty() {
                max_w
            } else {
                (max_w * 0.5).max(120.0)
            };
            let budget = (budget - if verified { 20.0 } else { 0.0 }).max(50.0);
            let raw = format!("by {}", ctx.author().unwrap_or(""));
            let shown = svg::truncate_text(&raw, budget, author_fs, false, false);
            meta_svg.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="500" fill="{}">{}</text>"##,
                svg::n(text_x),
                svg::n(15.8),
                SANS,
                svg::n(author_fs),
                theme.muted,
                svg::esc(&shown),
            ));
            cursor_x += svg::text_width(&shown, author_fs, false, false);
            if verified {
                meta_svg.push_str(&svg::verified_badge(
                    cursor_x + 5.0,
                    4.0,
                    14.0,
                    &theme.accent,
                ));
                cursor_x += 5.0 + 14.0;
            }
            cursor_x += 10.0;
        }
        append_pills(
            &mut meta_svg,
            cursor_x,
            right,
            0.0,
            22.0,
            10.5,
            8.0,
            6.0,
            &pills,
        );
    }

    let desc_lines = if f.description && !ctx.description.is_empty() {
        svg::wrap_text(&ctx.description, max_w, 13.5, 1, false, false)
    } else {
        Vec::new()
    };
    let kw_chips = if f.keywords && !ctx.keywords.is_empty() {
        shared::layout_keyword_chips(&ctx.keywords, max_w, 10.5, 8.0, 5, "#")
    } else {
        Vec::new()
    };
    let stat_sizes = InlineStatSizes {
        value_fs: 13.5,
        suffix_fs: 12.0,
        star_size: 12.0,
        star_gap: 2.0,
        icon_size: 15.0,
        icon_gap: 6.0,
    };
    let stat_items = build_inline_stats(ctx, stat_sizes);
    let mut stats_svg = String::new();
    let mut stat_x = text_x;
    for item in &stat_items {
        if !stats_svg.is_empty() && stat_x + item.width > right + 0.5 {
            break;
        }
        stats_svg.push_str(&render_inline_stat(
            item, stat_x, 0.0, 24.0, stat_sizes, theme, &mut defs,
        ));
        stat_x += item.width + 16.0;
    }

    let mut stack = String::new();
    let mut cursor_y = 0.0_f64;
    stack.push_str(&format!(
        r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
        svg::n(text_x),
        svg::n(name_size * 0.96),
        SANS,
        svg::n(name_size),
        theme.fg,
        svg::esc(&name_text),
    ));
    cursor_y += name_h;
    if !meta_svg.is_empty() {
        cursor_y += 4.0;
        stack.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(cursor_y),
            meta_svg
        ));
        cursor_y += meta_h;
    }
    if !desc_lines.is_empty() {
        cursor_y += 6.0;
        stack.push_str(&format!(
            r##"<g transform="translate(0 {})"><text x="{}" y="13" font-family="{}" font-size="13.5" fill="{}">{}</text></g>"##,
            svg::n(cursor_y),
            svg::n(text_x),
            SANS,
            theme.muted,
            svg::esc(&desc_lines[0]),
        ));
        cursor_y += 18.0;
    }
    if !kw_chips.is_empty() {
        cursor_y += 7.0;
        let mut kw_svg = String::new();
        let mut x = text_x;
        for (label, width) in &kw_chips {
            kw_svg.push_str(&keyword_chip(x, 0.0, label, 10.5, 22.0, 8.0, theme));
            x += width + 6.0;
        }
        stack.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(cursor_y),
            kw_svg
        ));
        cursor_y += 22.0;
    }
    if !stats_svg.is_empty() {
        cursor_y += 7.0;
        stack.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(cursor_y),
            stats_svg
        ));
        cursor_y += 24.0;
    }

    let content_h = cursor_y;
    let bottom_pad = if f.branding { 26.0 } else { 22.0 };
    let min_h = if has_icon { icon_size + 38.0 } else { 84.0 };
    let height = (content_h + 22.0 + bottom_pad).max(min_h);
    let offset = ((height - content_h) / 2.0).max(16.0);

    let bg = svg::background(w, height, ctx.options.radius, theme, &mut defs, None);
    let mut body = String::new();
    body.push_str(&bg);
    body.push_str(&format!(
        r##"<g transform="translate(0 {})">{}</g>"##,
        svg::n(offset),
        stack
    ));
    if has_icon {
        let icon_y = (height - icon_size) / 2.0;
        let icon = svg::icon_block(
            24.0,
            icon_y,
            icon_size,
            18.0,
            ctx.icon_uri,
            ctx.name(),
            theme,
            &mut defs,
        );
        body.push_str(&icon_group(icon));
    }
    if f.branding {
        body.push_str(&format!(
            r##"<text x="{}" y="{}" text-anchor="end" font-family="{}" font-size="10.5" font-weight="600" letter-spacing="0.8" fill="{}" fill-opacity="0.8">acode.app</text>"##,
            svg::n(w - 22.0),
            svg::n(height - 11.0),
            SANS,
            theme.muted,
        ));
    }
    (w, height, defs, body)
}

// ---------------------------------------------------------------------------
// Minimal
// ---------------------------------------------------------------------------

struct MiniBlock {
    value: String,
    label: &'static str,
    width: f64,
    is_rating: bool,
    small_value: bool,
}

pub fn render_minimal(ctx: &CardContext) -> (f64, f64, String, String) {
    let theme = ctx.theme;
    let f = ctx.features();
    let w = 680.0_f64;
    let pad = 26.0;
    let right = w - pad;
    let has_icon = f.icon;
    let icon_size = 60.0_f64;
    let left_x = if has_icon {
        pad + icon_size + 18.0
    } else {
        28.0
    };
    let mut defs = String::new();

    // Right-hand stat blocks
    let value_fs = 20.0_f64;
    let label_fs = 9.5_f64;
    let mut blocks: Vec<MiniBlock> = Vec::new();
    if f.stats {
        let value = ctx.downloads_str();
        let label = "downloads";
        let width = svg::text_width(&value, value_fs, true, false)
            .max(svg::text_width(label, label_fs, true, false) + 6.0);
        blocks.push(MiniBlock {
            value,
            label,
            width,
            is_rating: false,
            small_value: false,
        });

        let value = svg::rating_number(ctx.rating_stars);
        let label = "rating";
        let width = (13.0 + 5.0 + svg::text_width(&value, value_fs, true, false))
            .max(svg::text_width(label, label_fs, true, false) + 6.0);
        blocks.push(MiniBlock {
            value,
            label,
            width,
            is_rating: true,
            small_value: false,
        });
    }
    if f.comments {
        let value = ctx.comments_str();
        let label = "comments";
        let width = svg::text_width(&value, value_fs, true, false)
            .max(svg::text_width(label, label_fs, true, false) + 6.0);
        blocks.push(MiniBlock {
            value,
            label,
            width,
            is_rating: false,
            small_value: false,
        });
    }
    if f.updated {
        if let Some(date) = ctx.updated_str() {
            let label = "updated";
            let width = svg::text_width(date, 14.0, true, false)
                .max(svg::text_width(label, label_fs, true, false) + 6.0);
            blocks.push(MiniBlock {
                value: date.to_string(),
                label,
                width,
                is_rating: false,
                small_value: true,
            });
        }
    }
    let block_gap = 20.0;
    let mut right_total: f64 = blocks.iter().map(|b| b.width).sum::<f64>()
        + block_gap * blocks.len().saturating_sub(1) as f64;
    let max_right = 330.0_f64;
    while right_total > max_right && blocks.len() > 1 {
        blocks.pop();
        right_total = blocks.iter().map(|b| b.width).sum::<f64>()
            + block_gap * blocks.len().saturating_sub(1) as f64;
    }

    let left_w = (right
        - left_x
        - if blocks.is_empty() {
            0.0
        } else {
            right_total + 26.0
        })
    .max(150.0);

    let name_size = svg::fit_font_size(ctx.name(), left_w, &[27.0, 23.0, 20.0, 17.0], true, false);
    let name_text = svg::truncate_text(ctx.name(), left_w, name_size, true, false);
    let name_h = name_size * 1.16;

    let pills = meta_pills(ctx, false);
    let has_author = f.author && ctx.author().is_some();
    let verified = f.verified && ctx.verified() && has_author;
    let mut meta_svg = String::new();
    let mut meta_h = 0.0_f64;
    if has_author || !pills.is_empty() {
        meta_h = 21.0;
        let author_fs = 13.5;
        let mut cursor_x = left_x;
        if has_author {
            let budget = if pills.is_empty() {
                left_w
            } else {
                (left_w * 0.5).max(100.0)
            };
            let budget = (budget - if verified { 19.0 } else { 0.0 }).max(48.0);
            let raw = format!("by {}", ctx.author().unwrap_or(""));
            let shown = svg::truncate_text(&raw, budget, author_fs, false, false);
            meta_svg.push_str(&format!(
                r##"<text x="{}" y="14.8" font-family="{}" font-size="{}" font-weight="500" fill="{}">{}</text>"##,
                svg::n(left_x),
                SANS,
                svg::n(author_fs),
                theme.muted,
                svg::esc(&shown),
            ));
            cursor_x += svg::text_width(&shown, author_fs, false, false);
            if verified {
                meta_svg.push_str(&svg::verified_badge(
                    cursor_x + 5.0,
                    3.5,
                    14.0,
                    &theme.accent,
                ));
                cursor_x += 5.0 + 14.0;
            }
            cursor_x += 10.0;
        }
        append_pills(
            &mut meta_svg,
            cursor_x,
            right,
            0.0,
            21.0,
            10.0,
            7.5,
            6.0,
            &pills,
        );
    }
    let desc_lines = if f.description && !ctx.description.is_empty() {
        svg::wrap_text(&ctx.description, left_w, 13.0, 2, false, false)
    } else {
        Vec::new()
    };
    let kw_chips = if f.keywords && !ctx.keywords.is_empty() {
        shared::layout_keyword_chips(&ctx.keywords, left_w, 10.0, 7.5, 4, "#")
    } else {
        Vec::new()
    };

    // Build left stack (relative to y=0)
    let mut left_svg = String::new();
    let mut left_h = 0.0_f64;
    left_svg.push_str(&format!(
        r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
        svg::n(left_x),
        svg::n(name_size * 0.96),
        SANS,
        svg::n(name_size),
        theme.fg,
        svg::esc(&name_text),
    ));
    left_h += name_h;
    if !meta_svg.is_empty() {
        left_h += 4.0;
        left_svg.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(left_h),
            meta_svg
        ));
        left_h += meta_h;
    }
    if !desc_lines.is_empty() {
        left_h += 6.0;
        let mut d = String::new();
        for (i, line) in desc_lines.iter().enumerate() {
            d.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="13" fill="{}">{}</text>"##,
                svg::n(left_x),
                svg::n(14.0 + i as f64 * 19.0),
                SANS,
                theme.muted,
                svg::esc(line),
            ));
        }
        left_svg.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(left_h),
            d
        ));
        left_h += desc_lines.len() as f64 * 19.0;
    }
    if !kw_chips.is_empty() {
        left_h += 7.0;
        let mut d = String::new();
        let mut x = left_x;
        for (label, width) in &kw_chips {
            d.push_str(&keyword_chip(x, 0.0, label, 10.0, 22.0, 7.5, theme));
            x += width + 6.0;
        }
        left_svg.push_str(&format!(
            r##"<g transform="translate(0 {})">{}</g>"##,
            svg::n(left_h),
            d
        ));
        left_h += 22.0;
    }

    let right_h = 44.0_f64;
    let row_h = if has_icon {
        icon_size.max(left_h).max(right_h)
    } else {
        left_h.max(right_h)
    };
    let top = 22.0;
    let bottom = if f.branding { 26.0 } else { 22.0 };
    let height = top + row_h + bottom;

    let bg = svg::background(w, height, ctx.options.radius, theme, &mut defs, None);
    let mut body = String::new();
    body.push_str(&bg);

    let left_y = top + (row_h - left_h) / 2.0;
    body.push_str(&format!(
        r##"<g transform="translate(0 {})">{}</g>"##,
        svg::n(left_y),
        left_svg
    ));
    if has_icon {
        let icon_y = top + (row_h - icon_size) / 2.0;
        let icon = svg::icon_block(
            pad,
            icon_y,
            icon_size,
            16.0,
            ctx.icon_uri,
            ctx.name(),
            theme,
            &mut defs,
        );
        body.push_str(&icon_group(icon));
    }
    if !blocks.is_empty() {
        let right_y = top + (row_h - right_h) / 2.0;
        let mut x = right - right_total;
        for block in &blocks {
            if block.is_rating {
                body.push_str(&svg::solid_icon(
                    "star",
                    x,
                    right_y + 3.0,
                    13.0,
                    &theme.star,
                ));
                body.push_str(&format!(
                    r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
                    svg::n(x + 18.0),
                    svg::n(right_y + 19.0),
                    SANS,
                    svg::n(value_fs),
                    theme.fg,
                    svg::esc(&block.value),
                ));
            } else {
                let fs = if block.small_value { 14.0 } else { value_fs };
                body.push_str(&format!(
                    r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
                    svg::n(x),
                    svg::n(right_y + 19.0),
                    SANS,
                    svg::n(fs),
                    theme.fg,
                    svg::esc(&block.value),
                ));
            }
            body.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="600" letter-spacing="0.7" fill="{}">{}</text>"##,
                svg::n(x),
                svg::n(right_y + 38.0),
                SANS,
                svg::n(label_fs),
                theme.muted,
                svg::esc(&block.label.to_uppercase()),
            ));
            x += block.width + block_gap;
        }
    }
    if f.branding {
        body.push_str(&format!(
            r##"<text x="{}" y="{}" text-anchor="end" font-family="{}" font-size="10.5" font-weight="600" letter-spacing="0.9" fill="{}" fill-opacity="0.8">acode.app</text>"##,
            svg::n(right),
            svg::n(height - 10.0),
            SANS,
            theme.muted,
        ));
    }
    (w, height, defs, body)
}

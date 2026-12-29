use crate::cards::svg::{self, MONO, SANS};
use crate::cards::templates::shared::{self, CardContext, append_pills, icon_group, meta_pills};
use crate::cards::theme::blend;

// ---------------------------------------------------------------------------
// Stats dashboard
// ---------------------------------------------------------------------------

struct TileSpec {
    label: &'static str,
    value: String,
    sub: String,
    icon: &'static str,
    solid: bool,
}

pub fn render_stats(ctx: &CardContext) -> (f64, f64, String, String) {
    let theme = ctx.theme;
    let f = ctx.features();
    let w = 760.0_f64;
    let pad = 28.0_f64;
    let right = w - pad;
    let inner_w = right - pad;
    let top = 28.0_f64;
    let bottom = 26.0_f64;
    let has_icon = f.icon;
    let icon_size = 68.0_f64;
    let text_x = if has_icon {
        pad + icon_size + 18.0
    } else {
        pad
    };
    let mut defs = String::new();

    let mut brand_svg = String::new();
    let mut brand_w = 0.0_f64;
    if f.branding {
        let (s, bw) = svg::brand_pill(right, 24.0, theme);
        brand_svg = s;
        brand_w = bw;
    }

    let name_max_w = if f.branding {
        (right - text_x - brand_w - 16.0).max(140.0)
    } else {
        right - text_x
    };
    let name_size = svg::fit_font_size(
        ctx.name(),
        name_max_w,
        &[30.0, 26.0, 23.0, 20.0],
        true,
        false,
    );
    let name_text = svg::truncate_text(ctx.name(), name_max_w, name_size, true, false);
    let name_h = name_size * 1.16;

    let pills = meta_pills(ctx, false);
    let has_author = f.author && ctx.author().is_some();
    let verified = f.verified && ctx.verified() && has_author;
    let mut meta_svg = String::new();
    let mut meta_h = 0.0_f64;
    if has_author || !pills.is_empty() {
        meta_h = 24.0;
        let author_fs = 15.0;
        let full_meta_w = right - text_x;
        let mut cursor_x = 0.0_f64;
        if has_author {
            let budget = if pills.is_empty() {
                full_meta_w
            } else {
                (full_meta_w * 0.45).max(120.0)
            };
            let budget = (budget - if verified { 21.0 } else { 0.0 }).max(50.0);
            let raw = format!("by {}", ctx.author().unwrap_or(""));
            let shown = svg::truncate_text(&raw, budget, author_fs, false, false);
            meta_svg.push_str(&format!(
                r##"<text x="0" y="{}" font-family="{}" font-size="{}" font-weight="500" fill="{}">{}</text>"##,
                svg::n(24.0 / 2.0 + author_fs * 0.36),
                SANS,
                svg::n(author_fs),
                theme.muted,
                svg::esc(&shown),
            ));
            cursor_x += svg::text_width(&shown, author_fs, false, false);
            if verified {
                meta_svg.push_str(&svg::verified_badge(
                    cursor_x + 6.0,
                    4.0,
                    15.0,
                    &theme.accent,
                ));
                cursor_x += 6.0 + 15.0;
            }
            cursor_x += 12.0;
        }
        append_pills(
            &mut meta_svg,
            cursor_x,
            full_meta_w,
            0.0,
            24.0,
            11.0,
            8.5,
            7.0,
            &pills,
        );
    }

    let text_block_h = name_h
        + if meta_svg.is_empty() {
            0.0
        } else {
            6.0 + meta_h
        };
    let header_h = if has_icon {
        icon_size.max(text_block_h)
    } else {
        text_block_h
    };
    let text_y = top + (header_h - text_block_h) / 2.0;
    let meta_abs_y = text_y + name_h + 6.0;

    let mut content = String::new();
    content.push_str(&format!(
        r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="700" fill="{}">{}</text>"##,
        svg::n(text_x),
        svg::n(text_y + name_size * 0.96),
        SANS,
        svg::n(name_size),
        theme.fg,
        svg::esc(&name_text),
    ));
    if !meta_svg.is_empty() {
        content.push_str(&format!(
            r##"<g transform="translate({} {})">{}</g>"##,
            svg::n(text_x),
            svg::n(meta_abs_y),
            meta_svg
        ));
    }

    let mut icon_svg = String::new();
    if has_icon {
        let icon_y = top + (header_h - icon_size) / 2.0;
        icon_svg = icon_group(svg::icon_block(
            pad,
            icon_y,
            icon_size,
            18.0,
            ctx.icon_uri,
            ctx.name(),
            theme,
            &mut defs,
        ));
    }

    let mut cursor = top + header_h + 16.0;
    content.push_str(&svg::divider_line(pad, right, cursor, theme));
    cursor += 18.0;
    let mut any_after = false;

    // Optional description
    if f.description && !ctx.description.is_empty() {
        let lines = svg::wrap_text(&ctx.description, inner_w, 14.5, 2, false, false);
        if !lines.is_empty() {
            for (i, line) in lines.iter().enumerate() {
                content.push_str(&format!(
                    r##"<text x="{}" y="{}" font-family="{}" font-size="14.5" fill="{}">{}</text>"##,
                    svg::n(pad),
                    svg::n(cursor + 14.0 + i as f64 * 21.0),
                    SANS,
                    theme.muted,
                    svg::esc(line),
                ));
            }
            cursor += lines.len() as f64 * 21.0;
            any_after = true;
        }
    }

    // Optional keywords
    if f.keywords && !ctx.keywords.is_empty() {
        if any_after {
            cursor += 14.0;
        }
        let chips = shared::layout_keyword_chips(&ctx.keywords, inner_w, 11.0, 8.0, 8, "#");
        if !chips.is_empty() {
            let mut x = pad;
            for (label, width) in &chips {
                content.push_str(&shared::keyword_chip(
                    x, cursor, label, 11.0, 24.0, 8.0, theme,
                ));
                x += width + 6.0;
            }
            cursor += 24.0;
            any_after = true;
        }
    }

    // Metric tiles
    let mut tiles: Vec<TileSpec> = Vec::new();
    if f.stats {
        tiles.push(TileSpec {
            label: "DOWNLOADS",
            value: ctx.downloads_str(),
            sub: "total downloads".to_string(),
            icon: "download",
            solid: false,
        });
        let (rating_val, rating_sub) = match (ctx.rating_stars, ctx.rating_percent) {
            (Some(stars), pct) => (
                format!("{stars:.1} / 5"),
                pct.map(|p| format!("{p}% approval"))
                    .unwrap_or_else(|| "rated by users".to_string()),
            ),
            _ => ("—".to_string(), "No ratings yet".to_string()),
        };
        tiles.push(TileSpec {
            label: "RATING",
            value: rating_val,
            sub: rating_sub,
            icon: "star",
            solid: true,
        });
        let votes_sub = format!(
            "{} up · {} down",
            svg::format_count(ctx.votes_up, ctx.options.numbers),
            svg::format_count(ctx.votes_down, ctx.options.numbers)
        );
        tiles.push(TileSpec {
            label: "VOTES",
            value: ctx.votes_str(),
            sub: votes_sub,
            icon: "vote",
            solid: false,
        });
    }
    if f.comments {
        tiles.push(TileSpec {
            label: "COMMENTS",
            value: ctx.comments_str(),
            sub: "community reviews".to_string(),
            icon: "comment",
            solid: false,
        });
    }

    if !tiles.is_empty() {
        if any_after {
            cursor += 14.0;
        }
        let n = tiles.len();
        let gap = 12.0_f64;
        let tile_w = ((inner_w - gap * (n.saturating_sub(1)) as f64) / n as f64).min(232.0);
        let tile_h = 92.0_f64;
        for (i, tile) in tiles.iter().enumerate() {
            let tx = pad + i as f64 * (tile_w + gap);
            let ty = cursor;
            content.push_str(&format!(
                r##"<rect x="{}" y="{}" width="{}" height="{}" rx="14" fill="{}" stroke="{}" stroke-width="1"/>"##,
                svg::n(tx),
                svg::n(ty),
                svg::n(tile_w),
                svg::n(tile_h),
                theme.surface,
                theme.border,
            ));
            let icon_color = if tile.icon == "star" {
                theme.star.as_str()
            } else {
                theme.accent.as_str()
            };
            if tile.solid {
                content.push_str(&svg::solid_icon(
                    "star",
                    tx + 14.0,
                    ty + 14.0,
                    15.0,
                    icon_color,
                ));
            } else {
                content.push_str(&svg::stroke_icon(
                    tile.icon,
                    tx + 14.0,
                    ty + 14.0,
                    15.0,
                    icon_color,
                    2.0,
                ));
            }
            content.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="10.5" font-weight="600" letter-spacing="0.7" fill="{}">{}</text>"##,
                svg::n(tx + 36.0),
                svg::n(ty + 25.5),
                SANS,
                theme.muted,
                tile.label,
            ));
            let value = svg::truncate_text(&tile.value, tile_w - 28.0, 26.0, true, false);
            content.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="26" font-weight="700" fill="{}">{}</text>"##,
                svg::n(tx + 14.0),
                svg::n(ty + 59.0),
                SANS,
                theme.fg,
                svg::esc(&value),
            ));
            let sub = svg::truncate_text(&tile.sub, tile_w - 28.0, 11.0, false, false);
            content.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="11" fill="{}">{}</text>"##,
                svg::n(tx + 14.0),
                svg::n(ty + 78.0),
                SANS,
                theme.muted,
                svg::esc(&sub),
            ));
        }
        cursor += tile_h;
        any_after = true;
    }

    // Approval bar
    if f.stats {
        if let (Some(percent), true) = (ctx.rating_percent, !tiles.is_empty()) {
            cursor += 16.0;
            let left_text = "Approval rating";
            content.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="11.5" font-weight="600" fill="{}">{}</text>"##,
                svg::n(pad),
                svg::n(cursor + 10.0),
                SANS,
                theme.muted,
                left_text,
            ));
            let right_text = format!(
                "{}%  ·  {} upvotes / {} downvotes",
                percent,
                svg::format_count(ctx.votes_up, ctx.options.numbers),
                svg::format_count(ctx.votes_down, ctx.options.numbers)
            );
            content.push_str(&format!(
                r##"<text x="{}" y="{}" text-anchor="end" font-family="{}" font-size="11.5" fill="{}">{}</text>"##,
                svg::n(right),
                svg::n(cursor + 10.0),
                SANS,
                theme.muted,
                svg::esc(&right_text),
            ));
            let bar_y = cursor + 17.0;
            let track = blend(&theme.bg, &theme.fg, 0.12);
            content.push_str(&format!(
                r##"<rect x="{}" y="{}" width="{}" height="8" rx="4" fill="{}"/>"##,
                svg::n(pad),
                svg::n(bar_y),
                svg::n(inner_w),
                track,
            ));
            let fill_w = (inner_w * (percent.min(100) as f64 / 100.0)).max(0.0);
            if fill_w > 0.0 {
                defs.push_str(&format!(
                    r##"<linearGradient id="acBarGrad" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient>"##,
                    theme.accent, theme.accent2
                ));
                content.push_str(&format!(
                    r##"<rect x="{}" y="{}" width="{}" height="8" rx="4" fill="url(#acBarGrad)"/>"##,
                    svg::n(pad),
                    svg::n(bar_y),
                    svg::n(fill_w),
                ));
            }
            cursor += 25.0;
            any_after = true;
        }
    }

    // Updated footer
    if f.updated {
        if let Some(date) = ctx.updated_str() {
            if any_after {
                cursor += 14.0;
            }
            content.push_str(&svg::stroke_icon(
                "clock",
                pad,
                cursor + 1.0,
                15.0,
                &theme.accent,
                2.0,
            ));
            content.push_str(&format!(
                r##"<text x="{}" y="{}" font-family="{}" font-size="12.5"><tspan font-weight="500" fill="{}">Updated</tspan><tspan dx="3.5" font-weight="600" fill="{}">{}</tspan></text>"##,
                svg::n(pad + 21.0),
                svg::n(cursor + 13.0),
                SANS,
                theme.muted,
                theme.fg,
                svg::esc(date),
            ));
            cursor += 20.0;
        }
    }

    let height = cursor + bottom;
    let bg = svg::background(w, height, ctx.options.radius, theme, &mut defs, None);
    let mut body = String::new();
    body.push_str(&bg);
    if !brand_svg.is_empty() {
        body.push_str(&brand_svg);
    }
    body.push_str(&content);
    body.push_str(&icon_svg);
    (w, height, defs, body)
}

// ---------------------------------------------------------------------------
// Terminal
// ---------------------------------------------------------------------------

pub fn render_terminal(ctx: &CardContext) -> (f64, f64, String, String) {
    let theme = ctx.theme;
    let f = ctx.features();
    let w = 760.0_f64;
    let title_h = 42.0_f64;
    let body_x = 26.0_f64;
    let body_top = title_h + 18.0;
    let right = w - 26.0;
    let mut defs = String::new();

    let fs = 13.5_f64;
    let line_h = 21.0_f64;
    let char_w = fs * 0.602;
    let key_chars = 10usize;
    let value_x = body_x + (key_chars as f64 + 2.0) * char_w;

    let has_icon = f.icon;
    let icon_size = 54.0_f64;
    let icon_x = w - 26.0 - icon_size;
    let max_x = if has_icon { icon_x - 18.0 } else { right };
    let value_max_w = (max_x - value_x).max(80.0);

    // Window chrome
    let mut chrome = String::new();
    chrome.push_str(&format!(
        r##"<g clip-path="url(#acCard)"><rect width="{}" height="{}" fill="{}"/><line x1="0" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="1"/></g>"##,
        svg::n(w),
        svg::n(title_h),
        theme.terminal_bar,
        svg::n(title_h),
        svg::n(w),
        svg::n(title_h),
        theme.border,
    ));
    for (i, color) in ["#ff5f57", "#febc2e", "#28c840"].iter().enumerate() {
        chrome.push_str(&format!(
            r##"<circle cx="{}" cy="21" r="6" fill="{}"/>"##,
            svg::n(22.0 + i as f64 * 20.0),
            color,
        ));
    }
    let brand_reserve = if f.branding { 86.0 } else { 20.0 };
    let title_max_w = (right - brand_reserve - 84.0).max(80.0);
    let title_raw = format!("acode-plugins :: {}", ctx.id());
    let title = svg::truncate_text(&title_raw, title_max_w, 12.0, false, true);
    chrome.push_str(&format!(
        r##"<text x="84" y="25.5" font-family="{}" font-size="12" fill="{}">{}</text>"##,
        MONO,
        theme.muted,
        svg::esc(&title),
    ));
    if f.branding {
        chrome.push_str(&format!(
            r##"<text x="{}" y="25.5" text-anchor="end" font-family="{}" font-size="11" fill="{}">acode.app</text>"##,
            svg::n(right),
            MONO,
            theme.muted,
        ));
    }

    // Prompt line
    let mut content = String::new();
    let prompt_prefix = "$ acode plugin info ";
    let prompt_budget = (max_x - body_x - text_width_mono(" ▌", fs)).max(60.0);
    let prefix_w = text_width_mono(prompt_prefix, fs);
    let id_shown = svg::truncate_text(
        ctx.id(),
        (prompt_budget - prefix_w).max(40.0),
        fs,
        false,
        true,
    );
    content.push_str(&format!(
        r##"<text x="{}" y="{}" font-family="{}" font-size="{}" xml:space="preserve"><tspan fill="{}" font-weight="700">$</tspan><tspan fill="{}" font-weight="700"> acode</tspan><tspan fill="{}"> plugin</tspan><tspan fill="{}"> info</tspan><tspan fill="{}"> {}</tspan><tspan fill="{}" class="ac-blink"> ▌</tspan></text>"##,
        svg::n(body_x),
        svg::n(body_top + fs * 0.86),
        MONO,
        svg::n(fs),
        theme.accent,
        theme.fg,
        theme.muted,
        theme.accent2,
        theme.fg,
        svg::esc(&id_shown),
        theme.accent,
    ));

    let mut y = body_top + line_h + 8.0;
    let baseline_off = 13.0_f64;
    let star_full = theme.star.clone();
    let dim = blend(&theme.bg, &theme.fg, 0.3);

    // Each line: key + value spans
    let append_line = |content: &mut String, y: f64, key: &str, value_inner: String| {
        content.push_str(&format!(
            r##"<text x="{}" y="{}" font-family="{}" font-size="{}" font-weight="600" fill="{}">{}</text>"##,
            svg::n(body_x),
            svg::n(y + baseline_off),
            MONO,
            svg::n(fs),
            theme.accent,
            svg::esc(key),
        ));
        content.push_str(&format!(
            r##"<text x="{}" y="{}" font-family="{}" font-size="{}" fill="{}">{}</text>"##,
            svg::n(value_x),
            svg::n(y + baseline_off),
            MONO,
            svg::n(fs),
            theme.fg,
            value_inner,
        ));
    };

    // name
    let name_shown = svg::truncate_text(ctx.name(), value_max_w, fs, true, true);
    append_line(
        &mut content,
        y,
        "name",
        format!(
            r##"<tspan font-weight="700">{}</tspan>"##,
            svg::esc(&name_shown)
        ),
    );
    y += line_h;

    // author
    if f.author {
        if let Some(author) = ctx.author() {
            let verified = f.verified && ctx.verified();
            let reserve = if verified { 16.0 } else { 0.0 };
            let shown = svg::truncate_text(author, value_max_w - reserve, fs, false, true);
            let mut inner = format!(r##"<tspan font-weight="600">{}</tspan>"##, svg::esc(&shown));
            if verified {
                inner.push_str(&format!(
                    r##"<tspan dx="5" fill="{}" font-weight="700">✓</tspan>"##,
                    theme.good
                ));
            }
            append_line(&mut content, y, "author", inner);
            y += line_h;
        }
    }

    if f.version {
        if let Some(v) = ctx.version() {
            append_line(
                &mut content,
                y,
                "version",
                format!(r##"<tspan>{}</tspan>"##, svg::esc(v)),
            );
            y += line_h;
        }
    }

    if f.stats {
        append_line(
            &mut content,
            y,
            "downloads",
            format!(
                r##"<tspan font-weight="700">{}</tspan>"##,
                svg::esc(&ctx.downloads_str())
            ),
        );
        y += line_h;

        if let Some(stars) = ctx.rating_stars {
            let full = (stars + 0.5).floor().clamp(0.0, 5.0) as usize;
            let value_txt = format!("{stars:.2}");
            let value_txt = value_txt
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string();
            let mut inner = format!(
                r##"<tspan fill="{}">{}<tspan fill="{}">{}</tspan></tspan>"##,
                star_full,
                "★".repeat(full),
                dim,
                "☆".repeat(5 - full),
            );
            inner.push_str(&format!(
                r##"<tspan dx="5" font-weight="700">{}</tspan>"##,
                svg::esc(&value_txt)
            ));
            if let Some(p) = ctx.rating_percent {
                let vote_word = if ctx.votes_total == 1 {
                    "vote"
                } else {
                    "votes"
                };
                inner.push_str(&format!(
                    r##"<tspan dx="5" fill="{}">({}%, {} {})</tspan>"##,
                    theme.muted,
                    p,
                    ctx.votes_str(),
                    vote_word
                ));
            }
            append_line(&mut content, y, "rating", inner);
        } else {
            append_line(
                &mut content,
                y,
                "rating",
                format!(r##"<tspan fill="{}">unrated</tspan>"##, theme.muted),
            );
        }
        y += line_h;
    }

    if f.comments {
        append_line(
            &mut content,
            y,
            "comments",
            format!(
                r##"<tspan font-weight="700">{}</tspan><tspan dx="5" fill="{}">comments</tspan>"##,
                svg::esc(&ctx.comments_str()),
                theme.muted
            ),
        );
        y += line_h;
    }

    if f.license {
        if let Some(license) = ctx.license() {
            append_line(
                &mut content,
                y,
                "license",
                format!(r##"<tspan>{}</tspan>"##, svg::esc(license)),
            );
            y += line_h;
        }
    }

    if f.editor {
        if let Some(editor) = ctx.editor() {
            append_line(
                &mut content,
                y,
                "editor",
                format!(r##"<tspan>{}</tspan>"##, svg::esc(&editor)),
            );
            y += line_h;
        }
    }

    if f.price {
        let is_free = ctx.is_free();
        let color = if is_free { &theme.good } else { &theme.star };
        append_line(
            &mut content,
            y,
            "price",
            format!(
                r##"<tspan fill="{}" font-weight="700">{}</tspan>"##,
                color,
                svg::esc(&ctx.price())
            ),
        );
        y += line_h;
    }

    if f.keywords && !ctx.keywords.is_empty() {
        let joined = ctx.keywords.join(", ");
        let lines = svg::wrap_text(&joined, value_max_w, fs, 2, false, true);
        for (i, line) in lines.iter().enumerate() {
            if i == 0 {
                append_line(
                    &mut content,
                    y,
                    "keywords",
                    format!(r##"<tspan>{}</tspan>"##, svg::esc(line)),
                );
            } else {
                content.push_str(&format!(
                    r##"<text x="{}" y="{}" font-family="{}" font-size="{}" fill="{}">{}</text>"##,
                    svg::n(value_x),
                    svg::n(y + baseline_off),
                    MONO,
                    svg::n(fs),
                    theme.fg,
                    svg::esc(line),
                ));
            }
            y += line_h;
        }
    }

    if f.updated {
        if let Some(date) = ctx.updated_str() {
            append_line(
                &mut content,
                y,
                "updated",
                format!(r##"<tspan>{}</tspan>"##, svg::esc(date)),
            );
            y += line_h;
        }
    }

    let height = y + 12.0;
    let bg = svg::background(
        w,
        height,
        ctx.options.radius,
        theme,
        &mut defs,
        Some(&theme.terminal_bg),
    );
    let mut body = String::new();
    body.push_str(&bg);
    body.push_str(&chrome);
    body.push_str(&content);
    if has_icon {
        let icon = svg::icon_block(
            icon_x,
            body_top,
            icon_size,
            13.0,
            ctx.icon_uri,
            ctx.name(),
            theme,
            &mut defs,
        );
        body.push_str(&icon_group(icon));
    }
    (w, height, defs, body)
}

fn text_width_mono(text: &str, size: f64) -> f64 {
    text.chars().count() as f64 * size * 0.602
}

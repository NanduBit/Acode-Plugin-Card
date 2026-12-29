mod data;
mod shared;
mod showcase;
mod wide;

use crate::cards::{CardOptions, Template};
use crate::models::{PluginDetail, PluginStats};

use shared::{CardContext, finalize};

pub fn render_card(
    plugin: &PluginDetail,
    stats: Option<&PluginStats>,
    icon_uri: Option<&str>,
    options: &CardOptions,
) -> String {
    let ctx = CardContext::new(plugin, stats, icon_uri, options);
    let (width, height, defs, body) = match options.template {
        Template::Hero => wide::render_hero(&ctx),
        Template::Compact => wide::render_compact(&ctx),
        Template::Minimal => wide::render_minimal(&ctx),
        Template::Stats => data::render_stats(&ctx),
        Template::Terminal => data::render_terminal(&ctx),
        Template::Banner => showcase::render_banner(&ctx),
        Template::Tile => showcase::render_tile(&ctx),
    };
    finalize(width, height, &ctx, defs, body)
}

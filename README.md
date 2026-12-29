# Acode Plugins API & Card Studio (Rust)

High-speed Rust wrapper API + **SVG plugin card generator** for [acode.app/plugins](https://acode.app/plugins), built with `axum`, `reqwest` (HTTP/2 + connection pooling), and `moka` multi-tier in-memory TTL caching.

Squeezes out **every public data point** exposed by Acode's marketplace:
- Full plugin catalog (including legacy `ace`-only plugins via proper `Referer` handling)
- Plugin details, markdown descriptions, changelogs, parsed keywords & contributors
- Reviews & comments with vote filtering, reply filtering, search, summary stats, and direct comment lookup
- Raw plugin icons (PNG), base64/data-URI icon JSON, OG cards, and SVG badges
- Free plugin `.zip` downloads (without inflating upstream download counters)
- Author profiles, plugins, and aggregate author statistics
- Ecosystem metadata: counts, deep catalog breakdown, top keywords, home spotlight, JSON schema, FAQs, sponsors, team, and server status
- **Embeddable SVG cards** for any plugin: 7 layouts, 16 themes, 13 data toggles, custom colors, ETag/304 caching, and a live interactive studio at `GET /`

See [api.md](./api.md) for full endpoint documentation and upstream analysis.

## Quick Start

```bash
cp .env.example .env
cargo run --release
```

Server starts on `http://localhost:8080` by default.
- **Card Studio homepage:** <http://localhost:8080/>
- JSON discovery index: <http://localhost:8080/api>
- Health & cache stats: <http://localhost:8080/health>

## Plugin Cards (SVG)

Every card is a **self-contained SVG** (inline base64 plugin icon, system fonts, optional CSS animation). The server renders only SVG; the Card Studio homepage lets you preview live, copy Markdown/HTML/BBCode/URL embeds, share the exact customization via URL, and export PNG client-side via canvas.

```bash
# Default hero card
curl -o hero.svg "http://localhost:8080/card/acode.ai.agent"

# Terminal card with exact numbers in Dracula theme
curl -o terminal.svg "http://localhost:8080/card/acode.ai.agent?type=terminal&theme=dracula&numbers=exact"

# Compact light card without branding
curl -o compact.svg "http://localhost:8080/card/acode.ai.agent?type=compact&theme=acode-light&hide=branding"

# Custom colors, width, animation, and download attachment
curl -JO "http://localhost:8080/card/acode.ai.agent?type=tile&accent=%23ff3366&bg=%23001a2b&fg=%23e6f7ff&width=600&animated=1&download=1"
```

Embed in Markdown:

```md
[![Acode AI Agent plugin card](http://localhost:8080/card/acode.ai.agent?type=hero&theme=acode)](https://acode.app/plugin/acode.ai.agent)
```

- **Templates:** `hero`, `compact`, `stats`, `terminal`, `minimal`, `banner` (1200×630), `tile`
- **Themes:** `acode`, `acode-light`, `midnight`, `dracula`, `nord`, `tokyonight`, `catppuccin`, `gruvbox`, `github-dark`, `sunset`, `emerald`, `synthwave`, `mono`, `ocean`, `paper`, `blossom`
- **Feature toggles:** `icon`, `author`, `verified`, `description`, `keywords`, `stats`, `version`, `license`, `editor`, `price`, `comments`, `updated`, `branding` via `show=` / `hide=` or explicit booleans
- **Style:** `numbers=short|exact`, `radius=0–64`, `width=100–4096`, `accent`/`bg`/`fg` hex colors, `animated=1`, `download=1`
- **Metadata:** `GET /api/v1/cards/options` returns templates, theme palettes, feature list, and defaults as JSON

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `HOST` | `0.0.0.0` | Bind address |
| `PORT` | `8080` | Bind port |
| `UPSTREAM_URL` | `https://acode.app` | Upstream Acode origin |
| `CACHE_TTL_SECS` | `120` | TTL for plugin/user/meta JSON cache |
| `COMMENTS_CACHE_TTL_SECS` | `60` | TTL for comments/reviews cache |
| `CATALOG_CACHE_TTL_SECS` | `300` | TTL for full-catalog cache (`/all`, `/keywords`, deep stats) |
| `ASSET_CACHE_TTL_SECS` | `3600` | TTL for cached PNG/SVG binary assets (also plugin icons used in cards) |
| `CARD_CACHE_TTL_SECS` | `300` | TTL for rendered SVG cards + card `Cache-Control` max-age |
| `REQUEST_TIMEOUT_SECS` | `20` | Upstream HTTP request timeout |
| `RUST_LOG` | `acode_plugins_api=info,tower_http=info` | Tracing filter |

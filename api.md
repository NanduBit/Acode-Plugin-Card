# Acode Plugins Wrapper API & Card Studio (`api.md`)

High-speed Rust (`axum` + `reqwest` HTTP/2 + `moka` TTL cache) wrapper around **all public data** served by [acode.app/plugins](https://acode.app/plugins), plus a built-in **SVG plugin card generator** and interactive studio at `GET /`.

Base URL (default): `http://localhost:8080`

---

## Upstream Analysis Summary (`acode.app`)

The wrapper normalizes, enriches, caches, and proxies every public endpoint discovered from `https://acode.app`:

| Upstream Endpoint | Notes / Quirks Handled by This Wrapper |
| --- | --- |
| `GET /api/plugin` | Requires `Referer: https://acode.app/plugins` to include legacy `ace`-only plugins when `supported_editor` is omitted. `keywords` is a JSON-encoded string. `price` is `0` (number) for free plugins and `"1.00"` (string) for paid plugins. Supports `limit=1000` (all 555+ plugins in 1 call). |
| `GET /api/plugin/:id` | Adds `description`, `changelogs`, `contributors` (JSON-encoded string or `null`), `author_email`, `author_github`, `author_website`. |
| `GET /api/plugin/description/:id` | Returns `{ description }` markdown. |
| `GET /api/plugin/check-update/:id/:version` | Returns `{ update, version }`. |
| `GET /api/plugins/count[/{free\|paid}]` | Returns `{ count }`. Respects `X-Build-Flavor: ios`. |
| `GET /api/plugins/home/list` | Top 12 spotlight plugins + total count. |
| `GET /api/plugin/download/:id` | Serves `.zip` for free plugins. Omitting `device` & `package` query params prevents artificially inflating download counts. Paid plugins return HTTP 403 upstream (wrapper returns `402`). |
| `GET /api/plugin-stats/:id` | Public counters + computed `rating` (0–100 or `null`). |
| `GET /api/plugin-stats/:id/{metric}.svg` | SVG badge for `downloads`, `rating`, `version`, `updated`. |
| `GET /plugin-icon/:id` | Raw PNG icon bytes. |
| `GET /og/plugin/:id.png[?v=&r=]` | Generated Open Graph share card PNG. |
| `GET /og/plugins.png` / `/og/default.png` | Directory & default Open Graph PNGs. |
| `GET /api/comments/:pluginId?page=&limit=` | Plugin reviews/comments ordered by `updated_at DESC`. `vote` is `1` (up), `-1` (down), `0` (neutral). `author_reply` is `""` when absent. |
| `GET /api/comments/:commentId?type=comment` | Single comment lookup; additionally returns `flagged_by_author`. |
| `GET /api/user/:id` | Public profile (`id`, `name`, `github`, `website`, `x`, `linkedin`, `verified`, `acode_pro`, `avatar_url`, `created_at`). No email/auth/payment fields. |
| `GET /api/status` | Upstream health `{ status: "ok" }`. |
| `GET /api/server-time` | Upstream UTC SQLite timestamp. |
| `GET /api/telegram-members-count` | Shields-compatible JSON with Telegram member count. |
| `GET /schema/plugin/v0.1.0.json` | Official `plugin.json` JSON Schema. |
| `GET /api/team` | Acode Foundation team members enriched from GitHub. |
| `GET /api/faqs[?platform=&categories=1&id=]` | Public FAQ catalog. |
| `GET /api/sponsors[?scope=active\|expired&page=&limit=]` | Public sponsor list. |
| `GET /api/sponsors/top` | Random titanium sponsor; returns **empty body** when none exist (wrapper normalizes to JSON `null`). |
| `GET /sponsor/image/:filename` | Sponsor logo image. |

> **Intentionally excluded (private / auth / write-only upstream routes):** publishing, updating, deleting, transferring, or scanning plugins; posting/editing/flagging/deleting reviews; purchases/orders/refunds; user earnings/payouts/payment methods; OAuth/login/OTP/API keys; admin routes; and promotions tracking.

### Sorting Algorithms on Upstream `orderBy`
- `popular` — Featured plugins first, then `votes_up` & `downloads` weighted by author verification (`1.25×`) and recency (`1.25×` within 30d, `0.75×` within 180d, `0.25×` older).
- `trending` — Unique installs in the last 7 days weighted by author verification.
- `downloads` — Weighted total downloads descending.
- `rating` — Smoothed approval ratio `(votes_up + 1) / (votes_up + votes_down + 2)` weighted by author verification.
- `updated` — `COALESCE(package_updated_at, created_at)` descending.
- `newest` — `created_at` descending.
- `name` — Alphabetical (`COLLATE NOCASE ASC`).

---

## Response Conventions & Errors

- All JSON responses are UTF-8 and gzip/brotli compressed when accepted. Card endpoints (`/card/{id}` and aliases) return `image/svg+xml` on success; their errors still use the JSON schema below.
- CORS is open (`*`) for `GET`, `HEAD`, `OPTIONS`.
- Polymorphic upstream fields are normalized:
  - `keywords`: always `string[]` (parsed from upstream JSON string).
  - `contributors`: always `Contributor[]` (parsed from upstream JSON string or `null`).
  - `price`: always number (`0` for free plugins); `price_formatted` is e.g. `"$1.00"` or `null`.
  - `is_free`: boolean; `author_verified`, `verified`, `acode_pro`, `has_reply`, `flagged_by_author`: booleans.
  - `rating_percent`: `0..=100` integer or `null` when unrated.
  - `rating_stars`: `0.0..=5.0` float rounded to 2 decimals or `null` when unrated.
- Errors follow a consistent schema:
```json
{
  "error": "Not found",
  "code": "not_found",
  "status": 404
}
```
Error codes: `bad_request` (400), `paid_plugin_required` (402), `forbidden` (403), `not_found` (404), `rate_limited` (429), `upstream_error` (5xx/4xx), `upstream_unreachable` (502), `upstream_invalid_payload` (502).

---

## Configuration (Environment Variables)

| Variable | Default | Description |
| --- | --- | --- |
| `HOST` | `0.0.0.0` | Bind address |
| `PORT` | `8080` | Bind port |
| `UPSTREAM_URL` | `https://acode.app` | Upstream Acode origin |
| `CACHE_TTL_SECS` | `120` | TTL for plugin/user/meta JSON cache |
| `COMMENTS_CACHE_TTL_SECS` | `60` | TTL for comments/reviews cache |
| `CATALOG_CACHE_TTL_SECS` | `300` | TTL for full-catalog cache (`/all`, `/keywords`, deep stats) |
| `ASSET_CACHE_TTL_SECS` | `3600` | TTL for cached PNG/SVG binary assets (and plugin icons embedded in cards) |
| `CARD_CACHE_TTL_SECS` | `300` | TTL for rendered SVG card artifacts and card `Cache-Control` max-age |
| `REQUEST_TIMEOUT_SECS` | `20` | Upstream HTTP request timeout |
| `RUST_LOG` | `acode_plugins_api=info,tower_http=info` | Tracing filter |

---

## Endpoints Reference

### 1. Discovery, Health & Card Studio Homepage

#### `GET /`
Returns the interactive **Acode Plugin Card Studio** HTML page: type a plugin ID, choose a layout/theme/features, tune style and colors, see a live preview, copy Markdown/HTML/BBCode/URL embeds, download the SVG, or export PNG client-side via canvas. Customization state is reflected in the page URL for sharing.

#### `GET /api` or `GET /api/v1`
Returns a JSON discovery document listing all available endpoints (cards, plugins, comments, users, meta, OG).

#### `GET /health`
Returns server status, upstream origin, cache entry counts (including `card_entries`), and configured TTLs (including `cards`).
- Query params: `deep=true` (also pings upstream `/api/status` and reports `upstream_reachable`).

---

### 2. Plugin Cards (SVG)

Generate fast, self-contained, embeddable SVG cards for any plugin. No headless browser or image tooling is required — the Rust server composes vector SVGs directly, embeds the plugin icon as an inline base64 data URI, and caches the final rendered artifact.

#### `GET /card/{id}`
Aliases: `GET /api/v1/cards/{id}` and `GET /api/v1/plugins/{id}/card`

Returns `image/svg+xml; charset=utf-8`. Plugin details, optional stats, and the plugin icon are fetched concurrently upstream (HTTP/2) on cache misses. `{id}` follows the same validation rules as `/api/v1/plugins/{id}`.

| Query Param | Aliases | Default | Values / Description |
| --- | --- | --- | --- |
| `type` | `style`, `layout`, `template` | `hero` | `hero` (`default`/`wide`), `compact` (`badge`/`slim`), `stats` (`analytics`/`stat`), `terminal` (`term`/`cli`/`console`), `minimal` (`clean`/`strip`), `banner` (`og`/`social`), `tile` (`square`/`poster`) |
| `theme` | — | `acode` | Theme ID (see below); aliases: `dark`→`acode`, `light`→`acode-light`, `tokyo-night`→`tokyonight`, `mocha`→`catppuccin`, `github`→`github-dark`, `synth`→`synthwave` |
| `show` | — | template defaults | Comma-separated feature IDs to force-enable (e.g. `show=license,editor`; `all` allowed) |
| `hide` | — | — | Comma-separated feature IDs to force-disable (e.g. `hide=keywords,branding`; `all` allowed) |
| `icon`, `author`, `verified`, `description`, `keywords`, `stats`, `version`, `license`, `editor`, `price`, `comments`, `updated`, `branding` | — | template defaults | Explicit feature flags: `1/0`, `true/false`, `yes/no`, `on/off`. Applied after `show`/`hide`. |
| `numbers` | — | `short` | `short` (`25.2k`) or `exact` (`24,699`); aliases `compact`→`short`, `full`→`exact` |
| `accent`, `bg`, `fg` | — | theme palette | Custom colors as 3- or 6-digit hex (`#3499fe`; URL-encode `#` as `%23`). A custom `bg` automatically derives surfaces, borders, and muted text. |
| `radius` | — | template default | Corner radius `0`–`64` (decimals allowed) |
| `width` | — | native width | Output width in px `100`–`4096`; height scales proportionally |
| `animated` | — | `false` | Adds subtle SVG CSS animation (float/pulse/blink); disabled under `prefers-reduced-motion` |
| `download` | — | `false` | Adds `Content-Disposition: attachment; filename="{id}-{type}-{theme}.svg"` (not part of the cache key) |

**Templates**

| `type` | Base size | Layout |
| --- | --- | --- |
| `hero` | 900 × ~288 | Wide feature card: icon, title, meta pills, description, keyword chips, stats, branding |
| `compact` | 640 × ~142 | Slim one-glance card for READMEs and lists |
| `stats` | 760 × ~360 | Analytics dashboard: metric tiles (downloads, rating, votes, comments), approval bar, updated date |
| `terminal` | 760 × ~350 | Monospace terminal window with prompt line, key/value metadata, icon |
| `minimal` | 680 × ~120 | Clean strip with icon, name/meta, and right-aligned stat blocks |
| `banner` | 1200 × 630 | Fixed Open Graph / social preview banner |
| `tile` | 440 × ~420 | Centered square tile for showcases and grids |

Heights adapt to content and selected features; `banner` keeps its fixed 1200×630 size. Measurements below are nominal — the actual SVG `width`/`height` attributes reflect the rendered layout.

**Features**

`icon`, `author`, `verified`, `description`, `keywords`, `stats` (downloads + rating; the `stats` template also shows votes), `version`, `license`, `editor`, `price`, `comments`, `updated`, `branding`.

Base defaults: `icon`, `author`, `verified`, `stats`, `version`. Each template enables extra defaults:
- `hero`: + `description`, `keywords`, `license`, `editor`, `price`, `comments`, `branding`
- `compact`: + `price`, `branding`
- `stats`: + `license`, `editor`, `price`, `comments`, `updated`, `branding`
- `terminal`: + `keywords`, `license`, `editor`, `price`, `comments`, `updated`
- `minimal`: base only
- `banner`: + `description`, `keywords`, `license`, `editor`, `price`, `comments`, `updated`, `branding`
- `tile`: + `keywords`, `price`, `comments`, `branding`

**Themes**

`acode` (dark, default), `acode-light`, `midnight`, `dracula`, `nord`, `tokyonight`, `catppuccin`, `gruvbox`, `github-dark`, `sunset`, `emerald`, `synthwave`, `mono`, `ocean`, `paper`, `blossom`.

**Response, caching & errors**

- `Content-Type: image/svg+xml; charset=utf-8`, `X-Content-Type-Options: nosniff`
- `ETag` (SHA-256 prefix of the rendered SVG); conditional `If-None-Match` requests return `304 Not Modified`
- `Cache-Control: public, max-age={CARD_CACHE_TTL_SECS}, stale-while-revalidate={2 × CARD_CACHE_TTL_SECS}`
- Rendered SVG + ETag are cached in memory (`cards` cache, default TTL 300s); icon bytes share the `assets` cache
- Invalid type/theme/feature/boolean/radius/width/color values return standard JSON `400 bad_request`; unknown plugin IDs return `404 not_found`
- SVG includes `<title>`, `<desc>`, and `role="img"` for accessibility; icon is an inline `data:image/...;base64,...` URI (falls back to a monogram tile if the icon cannot be fetched)

#### `GET /api/v1/cards/options`
Machine-readable metadata for building customizers (also consumed by the built-in studio at `/`):
```json
{
  "endpoint": "/card/{plugin_id}",
  "formats": ["svg"],
  "numbers": ["short", "exact"],
  "types": [
    {
      "id": "hero",
      "name": "Hero",
      "description": "Wide feature card with icon, description, tags and stats",
      "width": 900,
      "height": 288,
      "radius": 26,
      "defaults": ["icon", "author", "verified", "description", "keywords", "stats", "version", "license", "editor", "price", "comments", "branding"]
    }
  ],
  "themes": [
    {
      "id": "acode", "name": "Acode", "dark": true,
      "bg": "#101011", "bg2": "#15171d", "surface": "#191b21", "border": "#2a2d36",
      "chip": "#1f2530", "fg": "#f1f2f4", "muted": "#9aa2b2",
      "accent": "#3499fe", "accent2": "#5eead4", "star": "#fbb315"
    }
  ],
  "features": [
    { "id": "icon", "name": "Icon", "description": "Embed the plugin icon (self-contained data URI)" }
  ]
}
```

#### Card Examples
```bash
curl -o hero.svg "http://localhost:8080/card/acode.ai.agent"
curl -o terminal.svg "http://localhost:8080/card/acode.ai.agent?type=terminal&theme=dracula&numbers=exact"
curl -o light.svg "http://localhost:8080/card/acode.ai.agent?type=hero&theme=acode-light&hide=keywords&radius=12"
curl -o custom.svg "http://localhost:8080/card/acode.ai.agent?type=tile&accent=%23ff3366&bg=%23001a2b&fg=%23e6f7ff&width=600&animated=1"
curl -JO "http://localhost:8080/card/acode.ai.agent?download=1&type=banner"
```
Markdown embed:
```md
[![Acode AI Agent plugin card](http://localhost:8080/card/acode.ai.agent?type=hero&theme=acode)](https://acode.app/plugin/acode.ai.agent)
```

### 3. Plugins — Catalog & Search

#### `GET /api/v1/plugins`
Search, filter, sort, and paginate plugins from the live catalog. Unlike calling `acode.app` directly, this sends `Referer: https://acode.app/plugins` so `ace`-only plugins are not silently hidden.

| Query Param | Alias | Default | Values / Description |
| --- | --- | --- | --- |
| `q` | `name` | — | Searches name, ID, keywords, and author name. Supports `mode:<query>`. |
| `mode` | — | — | Shorthand for `q=mode:<mode>` file/language mode matching. |
| `order_by` | `orderBy`, `sort` | `popular` | `popular`, `trending`, `downloads`, `rating`, `updated`, `newest`, `name` |
| `page` | — | `1` | 1-indexed page number |
| `limit` | — | `20` | Items per page (`1`–`1000`) |
| `price` | — | `all` | `all`, `free`, `paid` |
| `supported_editor` | `editor` | *(all)* | `all`, `cm`, `ace` |
| `user` | `user_id`, `author_id` | — | Filter by author's numeric user ID |
| `ios` | — | `false` | `true` sends `X-Build-Flavor: ios` (free plugins only) |

**Response shape:**
```json
{
  "pagination": {
    "page": 1,
    "limit": 20,
    "returned": 20,
    "has_more": true
  },
  "data": [
    {
      "id": "acode.ai.agent",
      "sku": "plugin_1189248545n",
      "name": "Acode AI Agent",
      "version": "0.7.0",
      "author": "Acode Foundation",
      "user_id": 53708,
      "author_verified": true,
      "license": "MIT",
      "supported_editor": "cm",
      "min_version_code": 1002,
      "repository": "https://github.com/Acode-Foundation/acode-ai-agent",
      "keywords": ["ai", "agent", "coding", "pi", "openrouter", "claude", "chatgpt", "gemini"],
      "downloads": 24699,
      "votes_up": 6,
      "votes_down": 0,
      "votes_total": 6,
      "rating_percent": 100,
      "rating_stars": 5.0,
      "comment_count": 12,
      "price": 0.0,
      "price_formatted": null,
      "currency": null,
      "currency_symbol": null,
      "is_free": true,
      "owned": true,
      "created_at": "2026-10-10 19:18:29",
      "updated_at": "2026-12-27 11:06:00",
      "package_updated_at": "2026-12-25 11:45:27",
      "icon_url": "https://acode.app/plugin-icon/acode.ai.agent",
      "og_image_url": "https://acode.app/og/plugin/acode.ai.agent.png",
      "store_url": "https://acode.app/plugin/acode.ai.agent",
      "author_profile_url": "https://acode.app/profile/53708",
      "upstream_badges": {
        "downloads": "https://acode.app/api/plugin-stats/acode.ai.agent/downloads.svg",
        "rating": "https://acode.app/api/plugin-stats/acode.ai.agent/rating.svg",
        "version": "https://acode.app/api/plugin-stats/acode.ai.agent/version.svg",
        "updated": "https://acode.app/api/plugin-stats/acode.ai.agent/updated.svg"
      },
      "proxy_links": {
        "detail": "/api/v1/plugins/acode.ai.agent",
        "full": "/api/v1/plugins/acode.ai.agent/full",
        "description": "/api/v1/plugins/acode.ai.agent/description",
        "changelog": "/api/v1/plugins/acode.ai.agent/changelog",
        "contributors": "/api/v1/plugins/acode.ai.agent/contributors",
        "stats": "/api/v1/plugins/acode.ai.agent/stats",
        "comments": "/api/v1/plugins/acode.ai.agent/comments",
        "reviews": "/api/v1/plugins/acode.ai.agent/reviews",
        "icon": "/api/v1/plugins/acode.ai.agent/icon",
        "icon_data": "/api/v1/plugins/acode.ai.agent/icon/data",
        "og_image": "/api/v1/plugins/acode.ai.agent/og",
        "og_data": "/api/v1/plugins/acode.ai.agent/og/data",
        "card": "/card/acode.ai.agent",
        "api_card": "/api/v1/plugins/acode.ai.agent/card",
        "badges": {
          "downloads": "/api/v1/plugins/acode.ai.agent/badge/downloads",
          "rating": "/api/v1/plugins/acode.ai.agent/badge/rating",
          "version": "/api/v1/plugins/acode.ai.agent/badge/version",
          "updated": "/api/v1/plugins/acode.ai.agent/badge/updated"
        },
        "check_update": "/api/v1/plugins/acode.ai.agent/check-update/{version}",
        "download": "/api/v1/plugins/acode.ai.agent/download",
        "author": "/api/v1/users/53708",
        "author_full": "/api/v1/users/53708/full"
      }
    }
  ]
}
```

#### `GET /api/v1/plugins/all`
Returns the **entire** cached catalog (555+ plugins) with fast in-memory filtering and sorting. `pagination.total` contains the exact matched count.

| Query Param | Description |
| --- | --- |
| `q` | Substring match across name, ID, author, and keywords |
| `price` | `all`, `free`, `paid` |
| `supported_editor` (`editor`) | `all`, `cm`, `ace` |
| `keyword` | Exact keyword match (case-insensitive) |
| `license` | Substring license match (e.g. `MIT`, `Proprietary`) |
| `author_verified` | `true` or `false` |
| `order_by` (`orderBy`, `sort`) | `popular`, `trending`, `downloads`, `rating`, `updated`, `newest`, `name` |
| `ios` | `true` for free-only iOS catalog |

#### `GET /api/v1/plugins/count`
Returns marketplace counts.
- Query params: `type=all|free|paid` (default `all` returns `{ total, free, paid }`), `ios=true`.

#### `GET /api/v1/plugins/keywords`
Aggregates every unique keyword across the entire plugin catalog sorted by frequency.
- Query params: `limit` (default `100`, max `2000`), `q` (filter keyword substring), `ios=true`.

#### Shortcut Sort Endpoints
All accept the same query parameters as `GET /api/v1/plugins` (`order_by` is forced):
- `GET /api/v1/plugins/popular`
- `GET /api/v1/plugins/trending`
- `GET /api/v1/plugins/newest`
- `GET /api/v1/plugins/top-rated`
- `GET /api/v1/plugins/most-downloaded`
- `GET /api/v1/plugins/recently-updated`

#### `GET /api/v1/plugins/mode/{mode}`
Returns plugins registered for a given mode/filename/extension pattern (shorthand for `?q=mode:{mode}`).

---

### 4. Single Plugin — Details, Assets, Stats & Reviews

#### `GET /api/v1/plugins/{id}`
Full plugin detail record. Includes all summary fields plus:
- `description` (Markdown string or `null`)
- `changelogs` (Markdown string or `null`)
- `contributors` (parsed array of `{ name, github, role, ... }`)
- `author_email` (string or `null`)
- `author_github` (string or `null`)
- `author_github_url` (`https://github.com/{handle}` or `null`)
- `author_website` (string or `null`)

#### `GET /api/v1/plugins/{id}/full`
**All-in-one aggregated endpoint.** Fetches plugin details, public stats, reviews/comments, author profile, and (optionally) inline base64 icon data and the author's other plugins concurrently over HTTP/2.

| Query Param | Default | Description |
| --- | --- | --- |
| `include_icon` | `false` | Embeds `icon_data` (`content_type`, `size_bytes`, `sha256`, `base64`, `data_uri`) |
| `include_author_plugins` | `false` | Embeds `author_plugins` array |
| `all_comments` | `false` | Fetches all comment pages (up to 10 pages / 2,000 comments) |
| `comments_limit` | `100` | Number of comments to fetch when `all_comments=false` (`1`–`200`) |

**Response shape:**
```json
{
  "plugin": { "...PluginDetail..." },
  "stats": { "...PluginStats | null..." },
  "author": { "...UserProfile | null..." },
  "reviews": {
    "returned": 12,
    "upvotes": 6,
    "downvotes": 0,
    "neutral": 6,
    "with_replies": 2,
    "with_text": 12,
    "approval_percent": 100
  },
  "comments": [ "...CommentItem[]..." ],
  "comments_truncated": false,
  "icon_data": { "...present when include_icon=true..." },
  "author_plugins": [ "...present when include_author_plugins=true..." ]
}
```

#### `GET /api/v1/plugins/{id}/description`
Returns `{ id, description, length }`.

#### `GET /api/v1/plugins/{id}/changelog`
Returns `{ id, version, package_updated_at, changelogs, length }`.

#### `GET /api/v1/plugins/{id}/contributors`
Returns `{ id, count, contributors }`.

#### `GET /api/v1/plugins/{id}/stats`
Returns public stats enriched with `votes_total`, `rating_percent`, `rating_stars`, `store_url`, and `upstream_badges`.

#### `GET /api/v1/plugins/{id}/check-update/{version}`
Checks whether a newer approved version than `{version}` is available.
Returns `{ id, checked_version, latest_version, update_available }`.

#### `GET /api/v1/plugins/{id}/icon`
Proxies the raw `image/png` plugin icon with caching headers (`ETag`, `Last-Modified`, `Cache-Control`, `X-Content-Type-Options: nosniff`).

#### `GET /api/v1/plugins/{id}/icon/data`
Returns the plugin icon encoded for inline embedding (ideal for SVG/HTML plugin cards!).
```json
{
  "id": "acode.ai.agent",
  "content_type": "image/png",
  "size_bytes": 17409,
  "sha256": "...",
  "etag": "W/\"4401-...\"",
  "last_modified": "Fri, 25 Dec 2026 11:45:27 GMT",
  "source_url": "https://acode.app/plugin-icon/acode.ai.agent",
  "base64": "iVBORw0KGgo...",
  "data_uri": "data:image/png;base64,iVBORw0KGgo..."
}
```

#### `GET /api/v1/plugins/{id}/og`
Proxies the Open Graph share card PNG. Optional query params: `v` (release token), `r` (template revision).

#### `GET /api/v1/plugins/{id}/og/data`
Same JSON envelope as `/icon/data`, containing the OG card PNG in base64 and `data_uri`.

#### `GET /api/v1/plugins/{id}/badge/{metric}`
Proxies the official SVG badge (`image/svg+xml`).
- `metric`: `downloads`, `rating`, `version`, or `updated` (optional `.svg` suffix accepted, e.g. `downloads.svg`).

#### `GET /api/v1/plugins/{id}/download`
Streams the plugin `.zip` archive for **free** plugins without incrementing upstream download counters.
- Returns `402 Payment Required` for paid plugins with the store purchase URL.

#### `GET /api/v1/plugins/{id}/comments` (alias: `GET /api/v1/plugins/{id}/reviews`)
Returns paginated reviews/comments for a plugin plus summary statistics.

| Query Param | Default | Description |
| --- | --- | --- |
| `page` | `1` | Page number |
| `limit` | `50` | Items per page (`1`–`200`) |
| `all` | `false` | `true` fetches all comment pages (up to 15 pages / 3,000 comments) |
| `vote` | `all` | Filter by `up` (`1`), `down` (`-1`), `neutral` (`0`), or `all` |
| `has_reply` | — | `true` (only with author replies) or `false` |
| `q` | — | Case-insensitive substring filter over comment text, reviewer name, and author reply |

**Note:** When `vote`, `has_reply`, or `q` filters are applied, `summary` reflects the filtered items.

---

### 5. Comments (Direct Lookup)

#### `GET /api/v1/comments/{comment_id}`
Fetches a single comment by numeric ID. Upstream includes `flagged_by_author` on this endpoint, exposed as a boolean here.
```json
{
  "id": 1375,
  "plugin_id": "acode.ai.agent",
  "user_id": 179668,
  "user_name": "Naresh Mahi",
  "user_github": null,
  "user_github_url": null,
  "user_profile_url": "https://acode.app/profile/179668",
  "comment": "happy",
  "vote": 0,
  "vote_label": "neutral",
  "author_reply": null,
  "has_reply": false,
  "flagged_by_author": false,
  "created_at": "2026-12-27 09:30:53",
  "updated_at": "2026-12-27 09:30:53"
}
```

---

### 6. Authors / Users

#### `GET /api/v1/users/{user_id}`
Public author profile enriched with social profile URLs (`github_url`, `x_url`, `linkedin_url`, `profile_url`, `plugins_url`, `full_url`) and booleans (`verified`, `acode_pro`).

#### `GET /api/v1/users/{user_id}/plugins`
All approved plugins by this author (including legacy `ace`-only plugins) plus aggregate author stats.

#### `GET /api/v1/users/{user_id}/full`
Fetches user profile and all their plugins **concurrently** and returns:
```json
{
  "user": { "...UserProfile..." },
  "stats": {
    "total_plugins": 12,
    "free_plugins": 10,
    "paid_plugins": 2,
    "total_downloads": 540123,
    "total_votes_up": 120,
    "total_votes_down": 5,
    "total_comments": 88,
    "overall_rating_percent": 96,
    "editor_support": { "all": 8, "cm": 4 },
    "top_plugin_id": "acode.plugin.python",
    "top_plugin_name": "Python"
  },
  "plugins": [ "...PluginSummary[]..." ]
}
```

---

### 7. Ecosystem Metadata & Directory Assets

#### `GET /api/v1/meta/status`
Aggregates `/api/status`, `/api/server-time`, and `/api/telegram-members-count` concurrently.

#### `GET /api/v1/meta/stats`
Global marketplace counts (`total`, `free`, `paid`).
- Query params: `ios=true`, `deep=true` (adds full-catalog breakdown: `verified_author_plugins`, `unique_authors`, `total_downloads`, `total_votes_up`, `total_votes_down`, `total_comments`, `by_supported_editor`, `by_license`, and top 50 `top_keywords`).

#### `GET /api/v1/meta/home`
Official home spotlight list (top 12 plugins + total count), enriched with `icon_url`, `store_url`, and proxy links. Accepts `ios=true`.

#### `GET /api/v1/meta/schema`
Official Acode plugin manifest JSON Schema (`plugin.v0.1.0.json`).

#### `GET /api/v1/meta/team`
Acode Foundation team members enriched from GitHub.

#### `GET /api/v1/meta/faqs`
Public FAQ catalog.
- Query params: `platform=android|ios|both`, `categories=true|false` (default `true`), `id=<faq-slug>`.

#### `GET /api/v1/meta/sponsors`
Public sponsors list.
- Query params: `scope=active|expired` (default `active`), `page=1`, `limit=50` (max `200`).

#### `GET /api/v1/meta/sponsors/top`
Random active titanium sponsor, or JSON `null` if none are active.

#### `GET /api/v1/meta/sponsors/image/{filename}`
Proxies sponsor logo image from `/sponsor/image/{filename}`.

#### `GET /api/v1/og/plugins` & `GET /api/v1/og/default`
Proxies the directory and default Open Graph PNGs.

---

## Quick Examples

```bash
# Search plugins and include all editor types
curl "http://localhost:8080/api/v1/plugins?q=python&order_by=downloads&limit=5"

# Fetch EVERYTHING about a plugin (details + stats + author + all reviews + base64 icon)
curl "http://localhost:8080/api/v1/plugins/acode.ai.agent/full?all_comments=true&include_icon=true"

# Fetch only downvoted reviews for a plugin
curl "http://localhost:8080/api/v1/plugins/acode.ai.agent/comments?vote=down&all=true"

# Get icon as inline data URI JSON
curl "http://localhost:8080/api/v1/plugins/acode.ai.agent/icon/data"

# Get author profile + all plugins + aggregate stats
curl "http://localhost:8080/api/v1/users/53708/full"

# Deep marketplace analytics
curl "http://localhost:8080/api/v1/meta/stats?deep=true"

# Generate an SVG card (default hero layout, Acode dark theme)
curl "http://localhost:8080/card/acode.ai.agent" -o card.svg

# Customized terminal card with exact counts, Dracula theme and custom accent
curl "http://localhost:8080/card/acode.ai.agent?type=terminal&theme=dracula&numbers=exact&accent=%23ff3366" -o card.svg

# Discover card templates, themes and features (used by the homepage studio at /)
curl "http://localhost:8080/api/v1/cards/options"
```

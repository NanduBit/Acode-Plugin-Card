# Acode Plugins API (Rust)

High-speed Rust wrapper API for [acode.app/plugins](https://acode.app/plugins) built with `axum`, `reqwest` (HTTP/2 + connection pooling), and `moka` multi-tier in-memory TTL caching.

Squeezes out **every public data point** exposed by Acode's marketplace:
- Full plugin catalog (including legacy `ace`-only plugins via proper `Referer` handling)
- Plugin details, markdown descriptions, changelogs, parsed keywords & contributors
- Reviews & comments with vote filtering, reply filtering, search, summary stats, and direct comment lookup
- Raw plugin icons (PNG), base64/data-URI icon JSON, OG cards, and SVG badges
- Free plugin `.zip` downloads (without inflating upstream download counters)
- Author profiles, plugins, and aggregate author statistics
- Ecosystem metadata: counts, deep catalog breakdown, top keywords, home spotlight, JSON schema, FAQs, sponsors, team, and server status

See [api.md](./api.md) for full endpoint documentation and upstream analysis.

## Quick Start

```bash
cp .env.example .env
cargo run --release
```

Server starts on `http://localhost:8080` by default.

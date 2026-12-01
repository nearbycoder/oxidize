<p align="center">
  <img src="public/logo.png" width="96" height="96" alt="Oxidize logo">
</p>

<h1 align="center">Oxidize</h1>

<p align="center">
  A full-featured <strong>Twitter / X microblogging platform</strong> built end-to-end in <a href="https://laravel.com/rust"><strong>Laravel for Rust</strong></a>.<br>
  Live demo: <a href="https://rust.yeeet.dev"><strong>rust.yeeet.dev</strong></a>
</p>

Pushing the entire Laravel for Rust ecosystem to its limits — complete with image & animated GIF uploads, polls, threads, quote posts, DMs with instant network quick-search, curated lists, social logins, Reverb WebSockets, Durable Workflows, full-text search, dynamically rendered **Open Graph social cards**, a **28-tool Model Context Protocol (MCP) server**, and one-click **Coolify** deployment.

## Preview

![Oxidize Home Timeline](assets/screenshots/home.png)

| Profile & Analytics (`/@ferris`) | Settings & Live MCP Playground (`/settings`) |
| --- | --- |
| ![Oxidize Profile Page](assets/screenshots/profile.png) | ![Oxidize Settings and MCP Playground](assets/screenshots/mcp-playground.png) |

### iPhone / Mobile Experience & DM Quick-Search

| Mobile Timeline & Navigation | New Direct Message Quick-Search |
| :---: | :---: |
| <img src="assets/screenshots/mobile-home.png" width="320" alt="Oxidize iPhone Home"> | <img src="assets/screenshots/mobile-dm.png" width="320" alt="Oxidize iPhone DM Quick-Search"> |

### Dynamic Open Graph Social Graph Cards

Every shared post, user profile, hashtag, and public list renders a custom `1200×630` PNG social preview card directly in Rust (with embedded avatars, attached image/GIF thumbnails, poll bars, quotes, `#hashtag`/`@mention` highlights, and engagement stats):

![Oxidize Dynamic Open Graph Post Card](assets/screenshots/og-post-card.png)

## Performance & Footprint

Compiled with ThinLTO (`54 MB` stripped binary, `35.5 MB` PSS / `16.2 MB` private dirty idle on a 2-vCPU container), epoch-invalidated zero-copy read caches, SQLite WAL tuning, fast Inertia root rendering, and in-memory animated GIF & OG card caching:

![Oxidize Performance Benchmarks](assets/screenshots/benchmarks.png)

## What's Inside (Laravel for Rust Tooling Showcase)

- **Microblogging Core**: `For you` algorithmic feed & `Following` chronological feed, multi-post thread composer with custom accessible dropdowns, replies with reply-policy enforcement (`everyone` / `following` / `mentioned`), reposts, quote posts, likes, private bookmarks, pinned posts, post editing, post & account analytics, sensitive media warnings, rich `#hashtag` / `@mention` / URL parsing & link preview cards.
- **Direct Messages & Quick-Search**: Real-time 1:1 DMs with image & animated GIF attachments, full-screen mobile chat navigation, instant preloaded quick-search across mutuals, following, and followers (`GET /messages/recipients`), plus direct random `@handle` messaging.
- **Dynamic Open Graph Social Cards & Branding**: Pure-Rust `1200×630` PNG renderer (`image` + `ab_glyph` with bundled fonts and Oxidize brand mark) serving `/og/default.png`, `/og/posts/{post}/card.png`, `/og/users/{handle}/card.png`, `/og/hashtags/{tag}/card.png`, and `/og/lists/{user_list}/card.png`, paired with server-rendered per-page Open Graph / Twitter Card `<meta>` tags, multi-size `.ico`/`.png` favicons, iOS `apple-touch-icon.png`, and PWA `site.webmanifest`.
- **Image & Animated GIF Uploads**: Multi-image uploads (up to 4 PNG/JPEG/WebP files) and animated `.gif` uploads with magic-byte verification (`image` crate + `laravel::storage`), automatic dimension extraction, ALT text, lightbox viewer, plus an animated GIF picker (supports Tenor / GIPHY API keys and ships with 6 looping animated GIFs in `public/gifs/` out of the box). Works on `public` disk locally and switches to S3 / R2 / MinIO via `MEDIA_DISK=s3`.
- **Interactive Polls**: 2–4 options, customizable expiration windows, one vote per user, live percentage bars.
- **Social Logins (`laravel::auth::social`)**: Built-in **Google**, **GitHub**, and **Microsoft** OAuth2 plus a custom **`Discord`** `social::Driver` registered via `app.social().extend("discord", ...)`. Supports linking multiple providers to one account in `/settings`.
- **MCP Server (Streamable HTTP + Stdio)**:
  - **Remote HTTP**: `POST /api/mcp` authenticated via SHA-256 hashed Bearer tokens (`ox_...`) using a custom Laravel Rust `RequestGuard`.
  - **Local Stdio**: `laravel mcp:serve --user ferris` (or `--token ox_...`).
  - **28 Tools**, **7 Resources**, **3 Prompts**, plus a **Live MCP Tool Playground** built right into `/settings`.
- **Real-Time & Background Tooling**:
  - **Durable Workflows (`laravel::workflow`)**: Scheduled posts sleep durably via `run.sleep_until(scheduled_at)` across restarts and deploys.
  - **Queues, Events, Listeners & Scheduler**: Hashtag indexing, mention notifications, `PublishScheduledPosts` & `RefreshTrendingTopics` jobs scheduled in `src/console/mod.rs`.
  - **Broadcasting & Reverb WebSockets**: `reverb` feature enabled with private/presence channel auth in `src/routes/channels.rs`, live home timeline banner, and live DMs with `whisper` typing indicators.
  - **Full-Text Search (`laravel::search`)**: `#[model(searchable)]` on `Post` and `User` (works on `database` out of the box; switch to Meilisearch / Typesense / Turbopuffer via `SEARCH_ENGINE`).
  - **Feature Flags (`src/features.rs`)**: `long_form_posts` (4,000 chars for verified users vs. 280), `scheduled_posting`, `gif_uploads`, `mcp_access`.
  - **Frontend**: Inertia v3 + React 19 + TypeScript + Tailwind CSS v4 + Vite Plus with `Lights Out`, `Dim`, and `Light` themes and iPhone-first safe-area responsive navigation.

## Local Development

```bash
# 1. Run migrations & seed rich demo data (@ferris / password)
laravel migrate:fresh --seed

# 2. Start app server, queue worker, and Vite Plus hot reload together
laravel dev

# Optional: run the built-in Reverb WebSocket server in a second terminal
# (set BROADCAST_CONNECTION=reverb in .env first)
laravel reverb:start
```

Visit `http://localhost:8000` and sign in with `@ferris` / `password` (or register / use social login).

## MCP Server Setup

### 1. Remote Streamable HTTP (works with Coolify!)
Generate a token in **Settings → MCP & Tokens** (or run `laravel token:create ferris --name "My Agent"`), then add to your MCP client:

```json
{
  "mcpServers": {
    "oxidize": {
      "url": "https://your-oxidize-domain.com/api/mcp",
      "headers": {
        "Authorization": "Bearer ox_YOUR_TOKEN_HERE"
      }
    }
  }
}
```

### 2. Local Stdio Transport
```json
{
  "mcpServers": {
    "oxidize-local": {
      "command": "laravel",
      "args": ["mcp:serve", "--user", "ferris"]
    }
  }
}
```

## Deploying to Coolify

Oxidize ships with two Coolify-ready options:

1. **Single-Container Dockerfile** (fastest start — uses SQLite on a persistent `/app/storage` volume, or point `DATABASE_URL` at an external Coolify PostgreSQL database):
   - Create a new Coolify Application pointing to this Git repo with Build Pack **Dockerfile**.
   - Expose port `8000`, set healthcheck path `/up`, mount a persistent volume at `/app/storage`, and set `APP_KEY` (generate via `laravel key:generate --show`) + `APP_URL=https://your-domain.com`.
   - Optionally set `SEED_DEMO=true` for initial demo accounts/posts and OAuth `GOOGLE_*` / `GITHUB_*` / `MICROSOFT_*` / `DISCORD_*` env vars (callback URL: `https://your-domain.com/auth/{provider}/callback`).
2. **Full Stack Docker Compose** (`docker-compose.coolify.yml`):
   - Includes Oxidize + PostgreSQL 17 + Redis 7 + dedicated Reverb WebSocket server.

## Testing & Quality Checks

```bash
cargo test                  # End-to-end feature, media, OG cards, social login, and MCP tests
cargo clippy --all-targets  # Rust linting
npm run types:check         # TypeScript typecheck
npm run check               # Vite Plus formatting & lint
npm run build               # Production frontend build
```

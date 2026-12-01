<img src="assets/icon.svg" width="64" height="64" alt="">

# Oxidize

A full-featured **Twitter / X microblogging platform** built end-to-end in **[Laravel for Rust](https://laravel.com/rust)**, pushing the entire Laravel Rust ecosystem to its limits — complete with image & animated GIF uploads, polls, threads, quote posts, DMs, curated lists, social logins, Reverb WebSockets, Durable Workflows, full-text search, a **28-tool Model Context Protocol (MCP) server**, and one-click **Coolify** deployment.

## Preview

![Oxidize Home Timeline](assets/screenshots/home.png)

| Profile & Analytics (`/@ferris`) | Settings & Live MCP Playground (`/settings`) |
| --- | --- |
| ![Oxidize Profile Page](assets/screenshots/profile.png) | ![Oxidize Settings and MCP Playground](assets/screenshots/mcp-playground.png) |

## Performance & Footprint

Compiled with ThinLTO (`54 MB` stripped binary, `35.5 MB` PSS / `16.2 MB` private dirty idle on a 2-vCPU container), epoch-invalidated zero-copy read caches, SQLite WAL tuning, fast Inertia root rendering, and in-memory animated GIF serving:

![Oxidize Performance Benchmarks](assets/screenshots/benchmarks.png)

## What's Inside (Laravel for Rust Tooling Showcase)

- **Microblogging Core**: `For you` algorithmic feed & `Following` chronological feed, multi-post thread composer, replies with reply-policy enforcement (`everyone` / `following` / `mentioned`), reposts, quote posts, likes, private bookmarks, pinned posts, post editing, post & account analytics, sensitive media warnings, rich `#hashtag` / `@mention` / URL parsing & link preview cards.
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
  - **Frontend**: Inertia v3 + React 19 + TypeScript + Tailwind CSS v4 + Vite Plus with `Lights Out`, `Dim`, and `Light` themes.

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
cargo test                  # End-to-end feature, media, social login, and MCP tests
cargo clippy --all-targets  # Rust linting
npm run types:check         # TypeScript typecheck
npm run check               # Vite Plus formatting & lint
npm run build               # Production frontend build
```

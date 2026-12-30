# Getting Started

This guide walks through running `quran-api` locally and verifying your setup.

## Prerequisites

- Rust toolchain supporting edition `2024` (`rustup update stable`)
- Valid Quran Foundation OAuth2 credentials (`QURAN_CLIENT_ID` and `QURAN_CLIENT_SECRET`)
- Optional: Redis 6+ for L2 caching and distributed fixed-window rate limiting

## 1. Configure Environment Variables

Copy the template and populate your credentials:

```bash
cp .env.example .env
```

Minimum required variables:

```env
QURAN_CLIENT_ID=your_client_id
QURAN_CLIENT_SECRET=your_client_secret
```

Optional overrides for environment selection:

```env
QURAN_API_BASE_URL=https://apis.quran.foundation/content/api/v4
QURAN_OAUTH_BASE_URL=https://oauth2.quran.foundation
QURAN_SEARCH_BASE_URL=https://apis.quran.foundation/search/api/v1
QURAN_REFLECT_BASE_URL=https://apis.quran.foundation/quran-reflect/v1
QURAN_OAUTH_LEGACY_SCOPE=false
PORT=3000
```

If `QURAN_SEARCH_BASE_URL` or `QURAN_REFLECT_BASE_URL` are omitted, they are derived automatically from the origin of `QURAN_API_BASE_URL`.

## 2. Optional Redis Setup

`REDIS_URL` is optional for local development. When omitted (or if Redis is unreachable at startup), `quran-api` continues operating with the bounded L1 in-memory cache and logs a warning for rate limiting.

To enable L2 caching and Redis rate limiting locally:

```env
REDIS_URL=redis://127.0.0.1:6379
```

## 3. Start the Local Server

```bash
cargo run
```

By default, the server listens on `http://127.0.0.1:3000`.

Verify it is up:

```bash
curl "http://127.0.0.1:3000/api/health"
```

Expected response:

```json
{
  "data": {
    "service": "quran-api",
    "status": "ok"
  },
  "request_id": "..."
}
```

Fetch chapters and a verse:

```bash
curl "http://127.0.0.1:3000/api/quran/chapters?language=en"
curl "http://127.0.0.1:3000/api/quran/verses/by_chapter/1?language=en&words=true&translations=131&page=1&per_page=7"
```

## 4. Run Automated Checks

All standard tests run against a mocked local upstream server and do not require live Quran Foundation credentials:

```bash
cargo fmt --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## 5. Run Optional Live Integration Test

To test against the real Quran Foundation API using credentials configured in your environment or `.env`:

```bash
cargo test --test live_integration -- --ignored
```

## Next Steps

- Understand how requests move through the system in [Architecture](./architecture.md).
- Configure OAuth2 scopes accurately in [Authentication and Scopes](./authentication-and-scopes.md).
- Browse all endpoints in [API Reference](./api-reference.md).

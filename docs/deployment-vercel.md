# Vercel Deployment

`quran-api` deploys natively to Vercel using `vercel_runtime = "2"` with no Node.js or Next.js wrapper.

## Serverless Entry Points

`Cargo.toml` defines two Vercel binaries:

- `api/health.rs` -> `/health` and `/api/health`
- `api/index.rs` -> catch-all router for `/`, `/api`, and `/api/*`

`api/index.rs` initializes the shared Axum `Router` once per warm instance using `tokio::sync::OnceCell`, reusing the same connection pool, per-scope OAuth2 token cache, and L1 in-memory cache across invocations.

## Why Not 70+ Separate `[[bin]]` Functions?

- Vercel Hobby plans cap the number of serverless functions per deployment.
- Compiling 70+ binaries individually with `lto = "fat"` and `codegen-units = 1` severely inflates build times and cold-start footprints.
- Routing through `api/index.rs` keeps every route in its own dedicated source file under `src/routes/` while deploying as two fast, warm-friendly functions.

## Routing Configuration (`vercel.json`)

```json
{
  "$schema": "https://openapi.vercel.sh/vercel.json",
  "rewrites": [
    { "source": "/api/health", "destination": "/api/health" },
    { "source": "/health", "destination": "/api/health" },
    { "source": "/api/(.*)", "destination": "/api/index" },
    { "source": "/api", "destination": "/api/index" },
    { "source": "/", "destination": "/api/index" }
  ]
}
```

Dynamic path segments and query parameters are preserved automatically when forwarded to `api/index`.

## Environment Variables

Configure these in Vercel Project Settings -> Environment Variables:

- `QURAN_CLIENT_ID` (required)
- `QURAN_CLIENT_SECRET` (required)
- `QURAN_API_BASE_URL` (optional; defaults to production Content API v4)
- `QURAN_OAUTH_BASE_URL` (optional; defaults to `https://oauth2.quran.foundation`)
- `QURAN_SEARCH_BASE_URL` (optional; derived from `QURAN_API_BASE_URL` origin)
- `QURAN_REFLECT_BASE_URL` (optional; derived from `QURAN_API_BASE_URL` origin)
- `QURAN_OAUTH_LEGACY_SCOPE` (optional; set `true` for legacy `scope=content` credentials)
- `REDIS_URL` (optional; omit to run L1-only mode)
- `REDIS_CONNECT_TIMEOUT_MS` (optional; default `1500`)
- `REDIS_OPERATION_TIMEOUT_MS` (optional; default `800`)
- `REDIS_COOLDOWN_SECONDS` (optional; default `30`)
- `OAUTH_TIMEOUT_SECONDS` (optional; default `8`)
- `HTTP_TIMEOUT_SECONDS` (optional; default `12`)
- `HTTP_CONNECT_TIMEOUT_SECONDS` (optional; default `4`)
- `HTTP_TOTAL_BUDGET_SECONDS` (optional; default `25`)

## Deploy

```bash
vercel --prod
```

## Post-Deploy Smoke Checks

```bash
curl "https://<your-deployment>.vercel.app/api/health"
curl "https://<your-deployment>.vercel.app/api/ready"
curl "https://<your-deployment>.vercel.app/api/quran/chapters?language=en"
curl "https://<your-deployment>.vercel.app/api/quran/verses/by_chapter/1?per_page=1"
curl "https://<your-deployment>.vercel.app/api/search?q=mercy"
```

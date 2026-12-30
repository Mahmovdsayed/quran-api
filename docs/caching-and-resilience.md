# Caching and Resilience

`quran-api` is designed for low latency and high throughput while protecting upstream Quran Foundation APIs from unnecessary traffic.

## Two-Tier Cache Architecture

Every cacheable read goes through `TieredCache` (`src/infrastructure/cache.rs`):

1. **L1 (`MemoryCache`)**: Process-local bounded in-memory cache (`L1_CACHE_MAX_ENTRIES`, default `2048`). Zero network overhead.
2. **L2 (`RedisCache` backed by `SharedRedis`)**: Strictly optional shared Redis cache (active when `REDIS_URL` is configured and reachable). Populates L1 for 60 seconds on an L2 hit.
3. **Upstream fetch**: Executed only when both L1 and L2 miss.

## Strictly Optional Redis (`SharedRedis`)

`SharedRedis` (`src/infrastructure/redis_client.rs`) owns a single shared `ConnectionManager` reused by both `RedisCache` and `RateLimiter` (never creating duplicate Redis connections):

- **Missing `REDIS_URL`**: Initializes in `disabled` mode (L1 only) with zero network calls.
- **Startup timeout/failure**: `REDIS_CONNECT_TIMEOUT_MS` (default `1500ms`) bounds connection setup. Failures log a warning and fall back to L1 without failing startup.
- **Operation timeout**: Every Redis read, write, delete, and rate-limit script is wrapped in `tokio::time::timeout` with `REDIS_OPERATION_TIMEOUT_MS` (default `800ms`).
- **Circuit-breaker cooldown**: On any runtime Redis error or timeout, Redis is bypassed for `REDIS_COOLDOWN_SECONDS` (default `30s`) while requests keep serving from L1. After the cooldown elapses, the next operation probes Redis again for automatic recovery without restarting.
- **Write/read safety**: Redis read failures return a cache miss; Redis write failures never fail successful API requests.

| Configuration | Expected Behavior |
| --- | --- |
| No `REDIS_URL` | L1 cache only (`cache_mode: l1_only`) |
| Redis available | L1 + L2 Redis (`cache_mode: l1_l2_redis`) |
| Redis unavailable at startup | L1 only (no startup failure) |
| Redis disconnects at runtime | Cooldown bypass, continue using L1 (`cache_mode: l1_fallback_redis_degraded`) |
| Redis read failure | Graceful fallback to L1/upstream |
| Redis write failure | Continue serving successful response |
| Redis rate-limit failure | Bypass distributed limit, never hang request |

## Cache Profiles and TTLs

| Profile | Environment Variable | Default TTL | Used For |
| --- | --- | --- | --- |
| `CacheProfile::Metadata` | `CACHE_METADATA_TTL_SECONDS` | `3600`s (1h) | Chapters, chapter info, Quran text/scripts, juzs, translations, tafsirs, resource catalogs, reciters, Qira'at readers, QuranicAudio metadata |
| `CacheProfile::Audio` | `CACHE_AUDIO_TTL_SECONDS` | `900`s (15m) | Audio file metadata, URLs, timing lookups, and timestamp ranges |
| `CacheProfile::Default` | `CACHE_TTL_SECONDS` | `300`s (5m) | Verses, related content, hadith, answers, Qira'at verse/chapter matrices, Quran Reflect |
| `CacheProfile::Search` | `CACHE_SEARCH_TTL_SECONDS` | `60`s (1m) | Search API query responses |
| `CacheProfile::None` | none | uncached | `/api/quran/verses/random` |

## Cache Key Design

Keys are constructed as:

```text
quran-api:v1:{namespace}:{path}{canonical_query_string}
```

- `namespace` is `content`, `search`, or `reflect`.
- `canonical_query_string` is built from a `BTreeMap` of allowlisted, trimmed query parameters, URL-encoded and sorted alphabetically.

Example:

```text
quran-api:v1:content:verses/by_chapter/1?language=en&page=1&per_page=7
```

## Request Coalescing (`SingleFlight`)

Under high concurrency, multiple simultaneous requests for the same uncached key could trigger a cache stampede. `SingleFlight` (`src/infrastructure/singleflight.rs`) ensures only one leader task hits upstream while followers wait on a `tokio::sync::Notify`:

- Once the leader populates L1/L2, followers wake up and read the cached value.
- A `FlightGuard` drop implementation guarantees waiters are notified even if the leader is cancelled or panics.
- Errors are never cached.

## What Is Never Cached

- HTTP error responses (`400`, `401`, `403`, `404`, `429`, `5xx`).
- Network failures or JSON decoding failures.
- Random verse responses (`/api/quran/verses/random`).
- Audio binary files (only URLs, metadata, and timing segments are returned and cached).

## Retries, Backoff, and Total Request Budget

`QuranFoundationClient` applies bounded retries (`HTTP_MAX_RETRIES`, default `2`, capped at `5`) inside a hard per-request execution budget (`HTTP_TOTAL_BUDGET_SECONDS`, default `25s`):

- Retries trigger on: HTTP `429`, HTTP `5xx`, connect errors, and request timeouts.
- Each attempt is capped to `min(remaining_budget, HTTP_TIMEOUT_SECONDS)`.
- Each sleep is capped to the remaining execution budget minus `200ms`; if the budget is exhausted, retries stop immediately and return `503 SERVICE_UNAVAILABLE`.
- Does **not** retry on `400`, `403`, `404`, or JSON decode errors.
- `401` is handled separately by invalidating the rejected token and retrying once.
- When `429` includes a numeric `Retry-After` header, that delay is respected (capped at `10` seconds and the remaining budget).
- Otherwise delay uses exponential backoff (`120ms * 2^attempt`) plus `0..79ms` jitter, capped at `4000ms`.

## HTTP Connection Pooling

`reqwest::Client` is instantiated once per server/serverless instance with:

- `pool_max_idle_per_host(32)`
- `connect_timeout`: `HTTP_CONNECT_TIMEOUT_SECONDS` (default `4`s)
- `timeout`: `HTTP_TIMEOUT_SECONDS` (default `12`s)

## Rate Limiting

`RateLimiter` (`src/infrastructure/rate_limit.rs`) provides a Redis-backed fixed-window counter using an atomic Lua script:

```lua
local count = redis.call('INCR', KEYS[1])
if count == 1 then redis.call('EXPIRE', KEYS[1], ARGV[1]) end
return count
```

Keys are namespaced as `quran-api:v1:ratelimit:{identity}:{bucket}` and controlled by `RATE_LIMIT_MAX_REQUESTS` (default `120`) and `RATE_LIMIT_WINDOW_SECONDS` (default `60`).

> Note: `RateLimiter` is initialized into `AppState` whenever `REDIS_URL` is configured and reachable. Route handlers do not currently reject per-client traffic unless you attach a middleware calling `state.rate_limiter.check(...)`.

# Caching and Resilience

`quran-api` is designed for low latency and high throughput while protecting upstream Quran Foundation APIs from unnecessary traffic.

## Two-Tier Cache Architecture

Every cacheable read goes through `TieredCache` (`src/infrastructure/cache.rs`):

1. **L1 (`MemoryCache`)**: Process-local bounded in-memory cache (`L1_CACHE_MAX_ENTRIES`, default `2048`). Zero network overhead.
2. **L2 (`RedisCache`)**: Optional shared Redis cache (active when `REDIS_URL` is configured). Populates L1 for 60 seconds on an L2 hit.
3. **Upstream fetch**: Executed only when both L1 and L2 miss.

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

## Retries and Backoff

`QuranFoundationClient` applies bounded retries (`HTTP_MAX_RETRIES`, default `2`, capped at `5`):

- Retries trigger on: HTTP `429`, HTTP `5xx`, connect errors, and request timeouts.
- Does **not** retry on `400`, `403`, `404`, or JSON decode errors.
- `401` is handled separately by invalidating the token and retrying once.
- When `429` includes a numeric `Retry-After` header, that delay is respected (capped at `10` seconds).
- Otherwise delay uses exponential backoff (`120ms * 2^attempt`) plus `0..79ms` jitter, capped at `4000ms`.

## HTTP Connection Pooling

`reqwest::Client` is instantiated once per server/serverless instance with:

- `pool_max_idle_per_host(32)`
- `connect_timeout`: `HTTP_CONNECT_TIMEOUT_SECONDS` (default `5`s)
- `timeout`: `HTTP_TIMEOUT_SECONDS` (default `15`s)

## Rate Limiting

`RateLimiter` (`src/infrastructure/rate_limit.rs`) provides a Redis-backed fixed-window counter using an atomic Lua script:

```lua
local count = redis.call('INCR', KEYS[1])
if count == 1 then redis.call('EXPIRE', KEYS[1], ARGV[1]) end
return count
```

Keys are namespaced as `quran-api:v1:ratelimit:{identity}:{bucket}` and controlled by `RATE_LIMIT_MAX_REQUESTS` (default `120`) and `RATE_LIMIT_WINDOW_SECONDS` (default `60`).

> Note: `RateLimiter` is initialized into `AppState` whenever `REDIS_URL` is configured and reachable. Route handlers do not currently reject per-client traffic unless you attach a middleware calling `state.rate_limiter.check(...)`.

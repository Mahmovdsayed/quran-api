# Architecture

`quran-api` is organized as a layered Rust library crate (`src/`) consumed by two thin runtime entry points: a local Axum server (`src/main.rs`) and Vercel serverless binaries (`api/index.rs` and `api/health.rs`).

## High-Level System Flow

```mermaid
flowchart LR
    Client["Client (Web / Mobile / Service)"] --> Entry["Axum Server or Vercel Runtime"]
    Entry --> Router["Shared Router (src/routes/mod.rs)"]
    Router --> Handler["Dedicated Route Handler"]
    Handler --> Validate["Query Filtering & Validation"]
    Validate --> Provider["QuranFoundationProvider"]
    Provider --> Cache["TieredCache (L1 Memory + L2 Redis + SingleFlight)"]
    Cache -->|Miss| ClientHTTP["QuranFoundationClient (reqwest pool + retries)"]
    ClientHTTP --> OAuth["TokenManager (per-scope OAuth2 cache)"]
    OAuth --> AuthServer["Quran Foundation OAuth2"]
    ClientHTTP --> Upstream["Quran Foundation APIs (Content / Search / Reflect)"]
```

## Request Lifecycle

```mermaid
sequenceDiagram
    participant C as Client
    participant H as Route Handler
    participant P as QuranFoundationProvider
    participant T as TieredCache
    participant S as SingleFlight
    participant U as Quran Foundation Upstream

    C->>H: GET /api/quran/chapters?language=en
    H->>H: Filter allowed query params & validate
    alt Invalid input
        H-->>C: 400 BAD_REQUEST + request_id
    else Valid input
        H->>P: get_content("chapters", query, scope, Metadata)
        P->>T: Check L1 memory cache, then L2 Redis
        alt Cache hit
            T-->>P: Cached JSON Value
            P-->>H: Ok(Value)
            H-->>C: 200 { data, request_id }
        else Cache miss
            T->>S: Enter flight for cache key
            S->>U: GET with x-auth-token & x-client-id
            U-->>S: 200 JSON (or 401 -> refresh once & retry)
            S->>T: Store in L1 + L2 (only on success)
            S-->>P: Ok(Value)
            P-->>H: Ok(Value)
            H-->>C: 200 { data, request_id }
        end
    end
```

## Layer Responsibilities

### `src/core/`

- `config.rs`: Reads and validates environment variables into `Config`, deriving default Search and Quran Reflect base URLs from the origin of `QURAN_API_BASE_URL`.
- `error.rs`: Defines `ApiError` and centralizes HTTP status code, public error code, and safe public message mapping.
- `http_mapping.rs`: Converts `ApiError` + `request_id` into `ErrorResponse`.
- `http_response.rs`: Provides `ApiResult<T>`, `ok_response`, and `err_response` used by route handlers.
- `request.rs`: Provides `QueryParams` (`BTreeMap<String, String>` for deterministic cache keys), `filter_query`, `build_query_string`, and domain validators (`validate_chapter_number`, `validate_verse_key`, `validate_pagination`, `validate_language`, `validate_timestamp_ms`, `validate_id_string`).
- `response.rs`: Defines `ApiResponse<T>`, `ErrorResponse`, and `ErrorBody`.

### `src/domain/`

- `models.rs`: Strongly typed structs for `Chapter`, `ChapterInfo`, `TranslatedName`, `Verse`, `Word`, `WordText`, `Translation`, `Tafsir`, `Juz`, `Language`, `Footnote`, `Page<T>`, `Pagination`, and `PaginatedVerses`.
- `audio.rs`: Strongly typed audio structs keeping chapter-recitation timing segments (`ChapterTimingSegment`, `ChapterVerseTimestamp`, `ChapterAudioFile`) separate from ayah-recitation timing segments (`AyahTimingSegment`, `AyahAudioFile`), plus `ChapterReciter`, `Recitation`, and `QuranicAudioQari`.
- `scopes.rs`: `OAuthScope` enum supporting both granular scopes and legacy `content` mode.

### `src/infrastructure/`

- `memory_cache.rs`: Bounded L1 in-memory TTL cache using `RwLock<HashMap<...>>`. Evicts expired entries first, then the oldest entry when at capacity.
- `singleflight.rs`: Per-key coalescing using `Arc<Notify>` and a `Drop` guard (`FlightGuard`) so cancelled or panicking leaders never leave followers hanging.
- `cache.rs`: `RedisCache` (L2 JSON cache backed by `SharedRedis`) and `TieredCache` (L1 + L2 + `SingleFlight`).
- `redis_client.rs`: Single shared, strictly optional `SharedRedis` connection manager with startup/operation timeouts and cooldown circuit breaker for L1 fallback and recovery.
- `rate_limit.rs`: Atomic fixed-window Redis rate limiter backed by a Lua `INCR`/`EXPIRE` script sharing `SharedRedis` (never hangs when Redis is unavailable).
- `observability.rs`: Initializes structured JSON tracing (`tracing_subscriber`) and generates UUID v4 request IDs.

### `src/providers/`

- `mod.rs`: Provider-independent `QuranProvider` trait exposing `chapters` and `verse`.
- `quran_foundation/oauth.rs`: `TokenManager` managing per-scope OAuth2 client-credentials tokens.
- `quran_foundation/client.rs`: Pooled `reqwest::Client` wrapper with retries, exponential backoff with jitter, `Retry-After` support, 401 refresh-once, and upstream error message extraction.
- `quran_foundation/adapter.rs`: `QuranFoundationProvider` tying together `QuranFoundationClient`, `TieredCache`, and `CacheProfile` TTLs.

### `src/routes/`

- `common.rs`: Defines `AppState`, allowed query-parameter allowlists per endpoint family, and shared `proxy_content`, `proxy_search`, and `proxy_reflect` functions.
- Dedicated handler files grouped under `src/routes/quran/`, `src/routes/audio/`, and `src/routes/search/`, plus `index.rs` and `health.rs`.
- `mod.rs`: Registers every route onto the shared Axum `Router`.

### Entry Points

- `src/main.rs`: Local HTTP server bound to `127.0.0.1:{PORT}`.
- `api/index.rs`: Vercel serverless catch-all binary using `tokio::sync::OnceCell` to initialize the shared `Router` once per warm instance.
- `api/health.rs`: Dedicated lightweight Vercel binary for `/health` and `/api/health`.

## Why Deterministic `BTreeMap` Query Params Matter

`QueryParams` is defined as `BTreeMap<String, String>`. Regardless of the order in which a client passes `?per_page=10&page=1` vs `?page=1&per_page=10`, `build_query_string` produces the exact same canonical query string. This maximizes cache hit rates across both L1 and L2 caches.

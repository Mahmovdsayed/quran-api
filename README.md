# quran-api

A high-performance, production-oriented Rust API proxy for the Quran Foundation Content API v4, Audio and QuranicAudio APIs, Related Content APIs (Related Verses, Footnotes, Hadith, Answers, Qira'at, Quran Reflect), and Search API v1.

Runs from a single shared Rust codebase as both a local Axum HTTP server and a Vercel serverless deployment.

## Table of Contents

- [Key Capabilities](#key-capabilities)
- [Architecture](#architecture)
- [Environment Variables](#environment-variables)
- [OAuth2 Authentication and Scopes](#oauth2-authentication-and-scopes)
- [Caching and Resilience](#caching-and-resilience)
- [Response and Error Format](#response-and-error-format)
- [Complete Route Reference](#complete-route-reference)
  - [System](#system)
  - [Chapters](#chapters)
  - [Verses](#verses)
  - [Quran Text and Scripts](#quran-text-and-scripts)
  - [Divisions, Translations, and Tafsirs](#divisions-translations-and-tafsirs)
  - [Resources](#resources)
  - [Audio and Recitations](#audio-and-recitations)
  - [Chapter Reciters and Timestamps](#chapter-reciters-and-timestamps)
  - [QuranicAudio](#quranicaudio)
  - [Related Content](#related-content)
  - [Qira'at](#qiraat)
  - [Quran Reflect](#quran-reflect)
  - [Search](#search)
- [Audio Integration Notes](#audio-integration-notes)
- [Examples](#examples)
- [Local Development and Testing](#local-development-and-testing)
- [Vercel Deployment](#vercel-deployment)
- [API Coverage Matrix](#api-coverage-matrix)

## Key Capabilities

- Full Rust proxy coverage for Quran Foundation Content API v4, Audio/QuranicAudio APIs, Related Content APIs, and Search API v1.
- One dedicated handler file per route under `src/routes/`.
- Zero upstream field loss: extensible models use `#[serde(flatten)]` and proxy handlers return exact upstream JSON structures.
- Strict input validation on division bounds, verse keys, pagination limits, language codes, identifiers, and timestamps before calling upstream.
- Per-scope OAuth2 client-credentials token management with in-memory caching, concurrent lock safety, proactive refresh, and single automatic retry on `401`.
- Separate data structures for chapter-recitation timing segments and ayah-recitation timing segments.
- L1 bounded in-memory TTL cache plus strictly optional, shared L2 Redis cache (`SharedRedis`) with runtime cooldown fallback and `SingleFlight` request coalescing.
- Pooled `reqwest` HTTP client with bounded retries, exponential backoff with jitter, `Retry-After` handling, and a hard per-request execution budget.
- Optional Redis-backed atomic Lua fixed-window rate limiter sharing the same connection manager as the cache (never blocks or hangs requests when Redis is unavailable).
- Non-blocking `/api/health` (independent of Redis, OAuth, and external APIs) and `/api/ready` readiness reporting.
- Structured JSON tracing with per-request UUID correlation IDs and zero credential or token logging.

## Architecture

```text
quran-api/
├── api/
│   ├── health.rs                  # Vercel binary for /health and /api/health
│   └── index.rs                   # Vercel catch-all binary reusing the shared Axum router
├── src/
│   ├── core/
│   │   ├── config.rs              # Environment configuration and defaults
│   │   ├── error.rs               # ApiError enum and HTTP status/code mapping
│   │   ├── http_mapping.rs        # Public error JSON payload builder
│   │   ├── http_response.rs       # Shared Axum response helpers
│   │   ├── request.rs             # Query filtering, serialization, and validation
│   │   └── response.rs            # ApiResponse and ErrorResponse envelopes
│   ├── domain/
│   │   ├── audio.rs               # Separate chapter and ayah audio/segment models
│   │   ├── models.rs              # Chapter, Verse, Word, Translation, Tafsir, Juz, Language, Footnote
│   │   └── scopes.rs              # Granular and legacy OAuth2 scope enum
│   ├── infrastructure/
│   │   ├── cache.rs               # L2 RedisCache and L1+L2 TieredCache
│   │   ├── memory_cache.rs        # Bounded L1 in-memory TTL cache
│   │   ├── observability.rs       # JSON tracing init and request ID generator
│   │   ├── rate_limit.rs          # Atomic Redis Lua fixed-window rate limiter
│   │   └── singleflight.rs        # In-flight request coalescing
│   ├── providers/
│   │   ├── mod.rs                 # QuranProvider trait
│   │   └── quran_foundation/
│   │       ├── adapter.rs         # QuranFoundationProvider (HTTP + TieredCache)
│   │       ├── client.rs          # Pooled HTTP client, retries, status mapping
│   │       └── oauth.rs           # Per-scope OAuth2 TokenManager
│   ├── routes/
│   │   ├── audio/                 # Recitations, chapter reciters, timestamps, QuranicAudio
│   │   ├── quran/                 # Chapters, verses, scripts, juzs, translations, tafsirs, resources, related content
│   │   ├── search/                # Search API v1
│   │   ├── common.rs              # Shared AppState, allowed query lists, proxy helpers
│   │   ├── health.rs              # Local /health and /api/health handler
│   │   ├── index.rs               # / and /api metadata index handler
│   │   └── mod.rs                 # Shared Axum router registration
│   ├── lib.rs
│   └── main.rs                    # Local Axum server entrypoint
├── tests/
│   ├── cache_and_oauth.rs         # Memory cache, error non-caching, mocked OAuth + route tests
│   ├── domain_models.rs           # Domain model serialization tests
│   ├── live_integration.rs        # Optional ignored test for live Quran Foundation credentials
│   └── validation_and_errors.rs   # Validation, query string, error mapping, and scope tests
├── API_COVERAGE.md
├── Cargo.toml
└── vercel.json
```

### Vercel Runtime Architecture

Vercel's Rust runtime compiles each `[[bin]]` entry under `api/` into an individual serverless function. Declaring 70+ separate binaries would exceed Hobby plan function limits and multiply build times under `lto = "fat"`. Keeping each route in its own dedicated module under `src/routes/` and dispatching through `api/index.rs` (plus `api/health.rs`) avoids function-count limits, shares one warm connection pool and L1 cache per instance, and guarantees identical behavior locally and on Vercel.

## Environment Variables

Copy `.env.example` to `.env` for local development. Set the same variables in Vercel Project Settings for production deployments.

| Variable | Default | Required | Description |
| --- | --- | --- | --- |
| `QURAN_API_BASE_URL` | `https://apis.quran.foundation/content/api/v4` | No | Quran Foundation Content API base URL (production or pre-live). |
| `QURAN_OAUTH_BASE_URL` | `https://oauth2.quran.foundation` | No | OAuth2 authorization server base URL. |
| `QURAN_SEARCH_BASE_URL` | `<origin>/search/api/v1` | No | Search API base URL derived from `QURAN_API_BASE_URL` origin if omitted. |
| `QURAN_REFLECT_BASE_URL` | `<origin>/quran-reflect/v1` | No | Quran Reflect API base URL derived from `QURAN_API_BASE_URL` origin if omitted. |
| `QURAN_CLIENT_ID` | none | Yes | Quran Foundation OAuth2 client ID. |
| `QURAN_CLIENT_SECRET` | none | Yes | Quran Foundation OAuth2 client secret. |
| `QURAN_OAUTH_LEGACY_SCOPE` | `false` | No | Set to `true` for legacy credentials that require `scope=content`. |
| `REDIS_URL` | none | No | Optional Redis connection URL enabling shared L2 caching and distributed rate limiting. Omit for L1-only mode. |
| `REDIS_CONNECT_TIMEOUT_MS` | `1500` | No | Max time in ms to wait for initial Redis connection before falling back to L1. |
| `REDIS_OPERATION_TIMEOUT_MS` | `800` | No | Max time in ms per Redis read/write/delete/rate-limit operation. |
| `REDIS_COOLDOWN_SECONDS` | `30` | No | Seconds to bypass Redis after a runtime failure before probing recovery. |
| `CACHE_TTL_SECONDS` | `300` | No | Default cache TTL for verses and related content. |
| `CACHE_METADATA_TTL_SECONDS` | `3600` | No | Cache TTL for chapters, scripts, resources, and reciter metadata. |
| `CACHE_AUDIO_TTL_SECONDS` | `900` | No | Cache TTL for audio metadata, URLs, and timing lookups. |
| `CACHE_SEARCH_TTL_SECONDS` | `60` | No | Cache TTL for search query results. |
| `L1_CACHE_MAX_ENTRIES` | `2048` | No | Maximum number of cached items in the L1 in-memory cache. |
| `OAUTH_TIMEOUT_SECONDS` | `8` | No | Explicit timeout for OAuth2 token acquisition requests. |
| `HTTP_TIMEOUT_SECONDS` | `12` | No | Per-attempt upstream HTTP request timeout. |
| `HTTP_CONNECT_TIMEOUT_SECONDS` | `4` | No | Upstream TCP/TLS connection timeout. |
| `HTTP_TOTAL_BUDGET_SECONDS` | `25` | No | Hard total execution budget across retries and backoff for a single upstream call. |
| `HTTP_MAX_RETRIES` | `2` | No | Bounded retry count for `429`, `5xx`, and connect/timeout failures. |
| `RATE_LIMIT_MAX_REQUESTS` | `120` | No | Maximum requests per window when Redis is configured. |
| `RATE_LIMIT_WINDOW_SECONDS` | `60` | No | Rate-limit window length in seconds. |
| `PORT` | `3000` | No | Local Axum server bind port. |

Environment note: The Quran Foundation pre-live Content API contains only Surah Al-Fatihah (`1`) and Surah Al-Baqarah (`2`). Use production credentials and base URLs for the complete 114-surah dataset.

## OAuth2 Authentication and Scopes

Clients of `quran-api` never send Quran Foundation credentials. The server handles OAuth2 client-credentials authentication transparently:

1. Requests tokens from `POST {QURAN_OAUTH_BASE_URL}/oauth2/token` using HTTP Basic auth (`QURAN_CLIENT_ID` / `QURAN_CLIENT_SECRET`) and `grant_type=client_credentials`.
2. Requests only the scope required for the endpoint being called.
3. Caches tokens in memory per scope until 60 seconds prior to expiration under a mutex so concurrent requests do not trigger duplicate token exchanges.
4. Invalidates the rejected token and retries once automatically on an upstream `401`.
5. Never logs or returns client secrets or access tokens.

| Scope (Granular) | Legacy Mode (`QURAN_OAUTH_LEGACY_SCOPE=true`) | Used By |
| --- | --- | --- |
| `content.quran.read` | `content` | Chapters, verses, scripts, juzs, related verses |
| `content.translations.read` | `content` | Translations, translation resources, footnotes |
| `content.tafsirs.read` | `content` | Tafsirs, tafsir resources |
| `content.audio.read` | `content` | Recitations, chapter reciters, timestamps, QuranicAudio |
| `content.hadith.read` | `content` | Hadith references, hadiths by ayah, hadith counts |
| `content.answers.read` | `content` | Answers by ayah, answer thread by ID, answer counts |
| `content.metadata.read` | `content` | Languages, chapter infos, verse media |
| `qiraat.read` | `qiraat.read` | Qira'at readers, verses, chapters, junctures (production only) |
| `post.read` | `post.read` | Quran Reflect posts feed and post details |
| `search` | `search` | Search API v1 |

## Caching and Resilience

- **Cache hierarchy**: Reads check L1 in-memory cache first, then L2 Redis (if configured), then upstream Quran Foundation.
- **Key format**: Keys are namespaced as `quran-api:v1:{namespace}:{path_and_sorted_query}`, guaranteeing that every relevant query parameter participates in the key.
- **Stampede protection**: Concurrent misses for the same key share a single upstream fetch via `SingleFlight`.
- **Negative caching disabled**: Errors, `401`, `403`, `404`, and `429` responses are never stored in cache.
- **Random verse excluded**: `/api/quran/verses/random` bypasses caching completely.
- **Retries**: Transient `429`, `5xx`, connect, and timeout errors retry up to `HTTP_MAX_RETRIES` times with exponential backoff and jitter, honoring `Retry-After` (capped at 10s).
- **Audio binaries not proxied**: Only audio metadata, URLs, and timing segments are returned and cached.

## Response and Error Format

### Success Envelope

Every successful endpoint returns the upstream JSON payload preserved under `data` along with a generated `request_id`:

```json
{
  "data": { ... },
  "request_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

### Error Envelope

All errors follow a consistent structure:

```json
{
  "error": {
    "code": "BAD_REQUEST",
    "message": "chapter_number must be between 1 and 114"
  },
  "request_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

| HTTP Status | Error Code | Trigger |
| --- | --- | --- |
| `400` | `BAD_REQUEST` | Invalid path/query parameter, missing required field, invalid verse key, out-of-range division |
| `401` | `UNAUTHORIZED` | Upstream rejected OAuth credentials or refreshed token |
| `403` | `INSUFFICIENT_SCOPE` | Client credentials lack the required OAuth2 scope (common for Qira'at or Quran Reflect) |
| `404` | `NOT_FOUND` | Requested upstream resource does not exist |
| `429` | `RATE_LIMITED` | Local Redis rate limit or upstream rate limit exceeded |
| `502` | `UPSTREAM_ERROR` | Upstream network failure or unexpected status |
| `502` | `UPSTREAM_INVALID_RESPONSE` | Upstream returned non-JSON or malformed payload |
| `503` | `SERVICE_UNAVAILABLE` | Missing configuration or upstream 5xx outage |
| `500` | `INTERNAL_ERROR` | Unexpected internal error |

## Complete Route Reference

All routes use `GET`.

### System

| Route | Description | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/` | API metadata and route index | none | none |
| `/api` | API metadata and route index | none | none |
| `/health` | Service health check (independent of Redis, OAuth, and external APIs) | none | none |
| `/api/health` | Service health check (independent of Redis, OAuth, and external APIs) | none | none |
| `/ready` | Readiness status including `cache_mode` and Redis dependency state | none | none |
| `/api/ready` | Readiness status including `cache_mode` and Redis dependency state | none | none |

### Chapters

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/quran/chapters` | `/chapters` | `language` | `content.quran.read` |
| `/api/quran/chapters/{id}` | `/chapters/{id}` | `language` | `content.quran.read` |
| `/api/quran/chapters/{id}/info` | `/chapters/{id}/info` | `language` | `content.quran.read` |

Path constraints: `id` in `1..=114`.

### Verses

Shared verse query parameters: `language`, `words`, `translations`, `audio`, `tafsirs`, `word_fields`, `translation_fields`, `tafsir_fields`, `fields`, `page`, `per_page` (`1..=50`), `mushaf`, `filter_page_words`, `filter_juz_words`, `filter_hizb_words`, `from`, `to`.

| Route | Upstream | Validation | Scope |
| --- | --- | --- | --- |
| `/api/quran/verses/by_chapter/{chapter_number}` | `/verses/by_chapter/{chapter_number}` | `chapter_number` in `1..=114`, `per_page` in `1..=50` | `content.quran.read` |
| `/api/quran/verses/by_key/{verse_key}` | `/verses/by_key/{verse_key}` | `verse_key` format `chapter:verse` (`1..=114:>=1`) | `content.quran.read` |
| `/api/quran/verses/{verse_key}` | `/verses/by_key/{verse_key}` | `verse_key` format `chapter:verse` (`1..=114:>=1`) | `content.quran.read` |
| `/api/quran/verses/by_page/{page_number}` | `/verses/by_page/{page_number}` | `page_number` in `1..=604`, `per_page` in `1..=50` | `content.quran.read` |
| `/api/quran/verses/by_juz/{juz_number}` | `/verses/by_juz/{juz_number}` | `juz_number` in `1..=30`, `per_page` in `1..=50` | `content.quran.read` |
| `/api/quran/verses/by_hizb/{hizb_number}` | `/verses/by_hizb/{hizb_number}` | `hizb_number` in `1..=60`, `per_page` in `1..=50` | `content.quran.read` |
| `/api/quran/verses/by_rub_el_hizb/{rub_el_hizb_number}` | `/verses/by_rub/{rub_el_hizb_number}` | `rub_el_hizb_number` in `1..=240`, `per_page` in `1..=50` | `content.quran.read` |
| `/api/quran/verses/by_ruku/{ruku_number}` | `/verses/by_ruku/{ruku_number}` | `ruku_number` in `1..=558`, `per_page` in `1..=50` | `content.quran.read` |
| `/api/quran/verses/by_manzil/{manzil_number}` | `/verses/by_manzil/{manzil_number}` | `manzil_number` in `1..=7`, `per_page` in `1..=50` | `content.quran.read` |
| `/api/quran/verses/by_range` | `/verses/by_range` | Required `from` and `to` verse keys, `per_page` in `1..=50` | `content.quran.read` |
| `/api/quran/verses/random` | `/verses/random` | Uncached; accepts verse query parameters | `content.quran.read` |

### Quran Text and Scripts

Shared script query parameters: `chapter_number`, `juz_number`, `page_number`, `hizb_number`, `rub_el_hizb_number`, `ruku_number`, `manzil_number`, `verse_key`, `fields`, `mushaf`.

| Route | Upstream | Scope |
| --- | --- | --- |
| `/api/quran/verses/uthmani` | `/quran/verses/uthmani` | `content.quran.read` |
| `/api/quran/verses/uthmani_simple` | `/quran/verses/uthmani_simple` | `content.quran.read` |
| `/api/quran/verses/uthmani_tajweed` | `/quran/verses/uthmani_tajweed` | `content.quran.read` |
| `/api/quran/verses/imlaei` | `/quran/verses/imlaei` | `content.quran.read` |
| `/api/quran/verses/imlaei_simple` | `/quran/verses/imlaei_simple` | `content.quran.read` |
| `/api/quran/verses/indopak` | `/quran/verses/indopak` | `content.quran.read` |
| `/api/quran/verses/indopak_nastaleeq` | `/quran/verses/indopak_nastaleeq` | `content.quran.read` |
| `/api/quran/verses/qpc_hafs` | `/quran/verses/qpc_hafs` | `content.quran.read` |
| `/api/quran/verses/code_v1` | `/quran/verses/code_v1` | `content.quran.read` |
| `/api/quran/verses/code_v2` | `/quran/verses/code_v2` | `content.quran.read` |

### Divisions, Translations, and Tafsirs

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/quran/juzs` | `/juzs` | `mushaf`, `mushaf_id` | `content.quran.read` |
| `/api/quran/translations/{translation_id}` | `/quran/translations/{translation_id}` | `chapter_number`, `juz_number`, `page_number`, `hizb_number`, `rub_el_hizb_number`, `ruku_number`, `manzil_number`, `verse_key`, `fields`, `foot_notes`, `mushaf`, `page`, `per_page` | `content.translations.read` |
| `/api/quran/tafsirs/{tafsir_id}` | `/quran/tafsirs/{tafsir_id}` | `chapter_number`, `juz_number`, `page_number`, `hizb_number`, `rub_el_hizb_number`, `ruku_number`, `manzil_number`, `verse_key`, `fields`, `mushaf`, `words`, `page`, `per_page` | `content.tafsirs.read` |

### Resources

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/quran/resources/translations` | `/resources/translations` | `language` | `content.translations.read` |
| `/api/quran/resources/translations/{translation_id}/info` | `/resources/translations/{translation_id}/info` | `language` | `content.translations.read` |
| `/api/quran/resources/tafsirs` | `/resources/tafsirs` | `language` | `content.tafsirs.read` |
| `/api/quran/resources/tafsirs/{tafsir_id}/info` | `/resources/tafsirs/{tafsir_id}/info` | `language` | `content.tafsirs.read` |
| `/api/quran/resources/recitations` | `/resources/recitations` | `language` | `content.audio.read` |
| `/api/quran/resources/recitations/{recitation_id}/info` | `/resources/recitations/{recitation_id}/info` | `language` | `content.audio.read` |
| `/api/quran/resources/recitation_styles` | `/resources/recitation_styles` | none | `content.audio.read` |
| `/api/quran/resources/chapter_reciters` | `/resources/chapter_reciters` | `language` | `content.audio.read` |
| `/api/quran/resources/languages` | `/resources/languages` | `language` | `content.metadata.read` |
| `/api/quran/resources/mushafs` | `/resources/mushafs` | `language` | `content.metadata.read` |
| `/api/quran/resources/chapter_infos` | `/resources/chapter_infos` | `language` | `content.metadata.read` |
| `/api/quran/resources/verse_media` | `/resources/verse_media` | none | `content.metadata.read` |

### Audio and Recitations

Shared ayah-recitation query parameters: `chapter_number`, `juz_number`, `page_number`, `hizb_number`, `rub_el_hizb_number`, `ruku_number`, `manzil_number`, `verse_key`, `fields`, `page`, `per_page` (`1..=50`).

| Route | Upstream | Validation / Notes | Scope |
| --- | --- | --- | --- |
| `/api/audio/recitations` | `/resources/recitations` | `language` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}` | `/recitations/{recitation_id}` | `recitation_id > 0` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/info` | `/resources/recitations/{recitation_id}/info` | `recitation_id > 0`, `language` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/by_chapter/{chapter_number}` | `/recitations/{recitation_id}/by_chapter/{chapter_number}` | `chapter_number` in `1..=114` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/by_ayah/{verse_key}` | `/recitations/{recitation_id}/by_ayah/{verse_key}` | `verse_key` format `chapter:verse` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/by_juz/{juz_number}` | `/recitations/{recitation_id}/by_juz/{juz_number}` | `juz_number` in `1..=30` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/by_page/{page_number}` | `/recitations/{recitation_id}/by_page/{page_number}` | `page_number` in `1..=604` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/by_hizb/{hizb_number}` | `/recitations/{recitation_id}/by_hizb/{hizb_number}` | `hizb_number` in `1..=60` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/by_rub_el_hizb/{rub_el_hizb_number}` | `/recitations/{recitation_id}/by_rub_el_hizb/{rub_el_hizb_number}` | `rub_el_hizb_number` in `1..=240` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/by_ruku/{ruku_number}` | `/recitations/{recitation_id}/by_ruku/{ruku_number}` | `ruku_number` in `1..=558` | `content.audio.read` |
| `/api/audio/recitations/{recitation_id}/by_manzil/{manzil_number}` | `/recitations/{recitation_id}/by_manzil/{manzil_number}` | `manzil_number` in `1..=7` | `content.audio.read` |

### Chapter Reciters and Timestamps

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/audio/chapter_reciters` | `/resources/chapter_reciters` | `language` | `content.audio.read` |
| `/api/audio/chapter_recitations/{reciter_id}` | `/chapter_recitations/{reciter_id}` | `language` | `content.audio.read` |
| `/api/audio/chapter_recitations/{reciter_id}/{chapter_number}` | `/chapter_recitations/{reciter_id}/{chapter_number}` | `segments` | `content.audio.read` |
| `/api/audio/reciters/{reciter_id}/lookup` | `/audio/reciters/{reciter_id}/lookup` | `chapter_number` (required, `1..=114`), `timestamp` (required, ms), `segments` | `content.audio.read` |
| `/api/audio/reciters/{reciter_id}/timestamp` | `/audio/reciters/{reciter_id}/timestamp` | `chapter_number`, `verse_key`, `word_key`, `from`, `to`, `segments` | `content.audio.read` |

### QuranicAudio

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/audio/quranic_audio/qaris` | `/audio/qaris` | `section_id`, `home`, `language`, `page`, `per_page` | `content.audio.read` |
| `/api/audio/quranic_audio/qaris/{id}` | `/audio/qaris/{id}` | none | `content.audio.read` |
| `/api/audio/quranic_audio/qaris/{id}/audio_files` | `/audio/qaris/{id}/audio_files` | none | `content.audio.read` |
| `/api/audio/quranic_audio/qaris/{id}/related` | `/audio/qaris/{id}/related` | none | `content.audio.read` |
| `/api/audio/quranic_audio/sections` | `/audio/sections` | none | `content.audio.read` |
| `/api/audio/quranic_audio/surahs` | `/audio/surahs` | none | `content.audio.read` |
| `/api/audio/quranic_audio/surahs/{id}` | `/audio/surahs/{id}` | none (`id` in `1..=114`) | `content.audio.read` |

### Related Content

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/quran/related_verses/{verse_key}` | `/verses/{verse_key}/related_verses` | `language`, `page`, `per_page` (`1..=50`) | `content.quran.read` |
| `/api/quran/footnotes/{footnote_id}` | `/foot_notes/{footnote_id}` | none | `content.translations.read` |
| `/api/quran/hadith/references/{verse_key}` | `/hadith/references/by_ayah/{verse_key}` | `language`, `page`, `limit` | `content.hadith.read` |
| `/api/quran/hadith/by_ayah/{verse_key}` | `/hadith/by_ayah/{verse_key}` | `language`, `page`, `limit` | `content.hadith.read` |
| `/api/quran/hadith/count` | `/hadith/count` | `from` (required), `to` (required), `language` | `content.hadith.read` |
| `/api/quran/answers/by_ayah/{verse_key}` | `/answers/by_ayah/{verse_key}` | `language`, `page`, `page_size`, `per_page` | `content.answers.read` |
| `/api/quran/answers/count` | `/answers/count` | `from` (required), `to` (required), `language` | `content.answers.read` |
| `/api/quran/answers/{question_id}` | `/answers/{question_id}` | `language` | `content.answers.read` |

### Qira'at

Production only upstream. Requires the `qiraat.read` OAuth2 scope.

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/quran/qiraat/readers` | `/qiraat/readers` | `language`, `include`, `page`, `per_page` | `qiraat.read` |
| `/api/quran/qiraat/verses/{verse_key}` | `/qiraat/verses/{verse_key}` | `language`, `readers`, `include`, `include_transmitters`, `text_field` | `qiraat.read` |
| `/api/quran/qiraat/chapters/{chapter_number}` | `/qiraat/chapters/{chapter_number}` | `language`, `page`, `per_page` (`1..=100`), `readers`, `include`, `text_field` | `qiraat.read` |
| `/api/quran/qiraat/junctures/{juncture_id}` | `/qiraat/junctures/{juncture_id}` | `language`, `include`, `text_field` | `qiraat.read` |

### Quran Reflect

Requires the `post.read` OAuth2 scope.

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/quran/quran_reflect/posts` | Quran Reflect `/posts/feed` | `page`, `per_page`, `limit`, `tab`, `language`, `languages`, `filter[...]` (e.g. `filter[postTypeIds]`, `filter[strictLanguages]`, `filter[references][0][...]`), `include`, `sort` | `post.read` |
| `/api/quran/quran_reflect/posts/{post_id}` | Quran Reflect `/posts/{post_id}` | `include`, `language` | `post.read` |

### Search

| Route | Upstream | Query Parameters | Scope |
| --- | --- | --- | --- |
| `/api/search` | Search API `/search` | `q` (required; alias `query` supported), `size`, `per_page` (`1..=50`), `page`, `language`, `translations`, `filter_chapter`, `filter_juz`, `filter_page`, `filter_hizb`, `mode` | `search` |

## Audio Integration Notes

- **ID namespaces are distinct**: `recitation_id` (from `/api/audio/recitations`) is for ayah-by-ayah recitations and is not interchangeable with `reciter_id` (from `/api/audio/chapter_reciters`), which is used for full-chapter audio and QuranicAudio endpoints.
- **URL preservation**: Returned audio URLs are forwarded verbatim from Quran Foundation. Relative ayah asset paths resolve against `https://verses.quran.foundation/`; protocol-relative URLs (`//...`) should be prefixed with `https:` by clients.
- **Timing segment formats**: Chapter-recitation timing segments (`ChapterVerseTimestamp` / `ChapterTimingSegment`) and ayah-recitation timing segments (`AyahAudioFile` / `AyahTimingSegment`) are modeled separately because their upstream schemas differ.

## Examples

```bash
curl "http://localhost:3000/api/health"

curl "http://localhost:3000/api/quran/chapters?language=en"

curl "http://localhost:3000/api/quran/chapters/1/info?language=en"

curl "http://localhost:3000/api/quran/verses/by_chapter/1?language=en&words=true&translations=131&page=1&per_page=7"

curl "http://localhost:3000/api/quran/verses/by_range?from=2:255&to=2:257&translations=131"

curl "http://localhost:3000/api/quran/verses/uthmani_tajweed?chapter_number=1"

curl "http://localhost:3000/api/quran/translations/131?chapter_number=1&foot_notes=true"

curl "http://localhost:3000/api/quran/tafsirs/169?chapter_number=1"

curl "http://localhost:3000/api/quran/hadith/by_ayah/12:12?language=en&page=1&limit=5"

curl "http://localhost:3000/api/quran/answers/by_ayah/1:1?language=en&page=1&page_size=2"

curl "http://localhost:3000/api/audio/chapter_reciters?language=en"

curl "http://localhost:3000/api/audio/chapter_recitations/7/1?segments=true"

curl "http://localhost:3000/api/audio/reciters/7/lookup?chapter_number=1&timestamp=5000&segments=true"

curl "http://localhost:3000/api/audio/recitations/7/by_ayah/1:1?fields=segments,duration"

curl "http://localhost:3000/api/audio/quranic_audio/qaris"

curl "http://localhost:3000/api/search?q=mercy&language=en&page=1&size=10"
```

Example chapter audio response:

```json
{
  "data": {
    "audio_file": {
      "id": 1,
      "chapter_id": 1,
      "audio_url": "https://download.quranicaudio.com/qdc/mishari_al_afasy/murattal/1.mp3",
      "timestamps": [
        {
          "verse_key": "1:1",
          "timestamp_from": 0,
          "timestamp_to": 5000
        }
      ]
    }
  },
  "request_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

## Local Development and Testing

```bash
cp .env.example .env
cargo run
```

Quality checks and automated tests (no live Quran Foundation credentials required):

```bash
cargo fmt --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

Optional live integration test (requires valid Quran Foundation credentials in `.env` or environment):

```bash
cargo test --test live_integration -- --ignored
```

## Vercel Deployment

1. Add the required environment variables (`QURAN_CLIENT_ID`, `QURAN_CLIENT_SECRET`, and optional overrides such as `QURAN_API_BASE_URL`, `QURAN_OAUTH_BASE_URL`, `REDIS_URL`, `QURAN_OAUTH_LEGACY_SCOPE`) in Vercel Project Settings.
2. Deploy:

```bash
vercel --prod
```

`vercel.json` routes `/health` and `/api/health` to `api/health.rs` and rewrites `/`, `/api`, and `/api/*` to `api/index.rs`.

## Developer Documentation

Full developer documentation is available in [`docs/`](./docs/index.md):

- [Getting Started](./docs/getting-started.md)
- [Architecture](./docs/architecture.md)
- [Authentication and Scopes](./docs/authentication-and-scopes.md)
- [Caching and Resilience](./docs/caching-and-resilience.md)
- [Error Handling](./docs/error-handling.md)
- [API Reference](./docs/api-reference.md)
- [Audio Guide](./docs/audio-guide.md)
- [Vercel Deployment](./docs/deployment-vercel.md)
- [Extending quran-api](./docs/extending.md)

## API Coverage Matrix

See [API_COVERAGE.md](./API_COVERAGE.md) for the exact mapping between every documented upstream endpoint, its local route, required OAuth2 scope, and dedicated handler file.

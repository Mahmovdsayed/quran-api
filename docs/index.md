# Developer Documentation

Welcome to the developer documentation for `quran-api`, a Rust API proxy for the Quran Foundation Content API v4, Audio and QuranicAudio APIs, Related Content APIs, and Search API v1.

## Documentation Map

| Guide | Purpose |
| --- | --- |
| [Getting Started](./getting-started.md) | Prerequisites, environment setup, running locally, and running tests |
| [Architecture](./architecture.md) | Module layout, request lifecycle, and Vercel runtime design |
| [Authentication and Scopes](./authentication-and-scopes.md) | OAuth2 client-credentials flow, token caching, and scope mapping |
| [Caching and Resilience](./caching-and-resilience.md) | L1/L2 caching, request coalescing, retries, and rate limiting |
| [Error Handling](./error-handling.md) | Response envelopes, error codes, validation rules, and troubleshooting |
| [API Reference](./api-reference.md) | Complete specification of all routes, parameters, scopes, and examples |
| [Audio Guide](./audio-guide.md) | Integrating ayah-by-ayah recitations, chapter audio, timings, and QuranicAudio |
| [Vercel Deployment](./deployment-vercel.md) | Deploying, configuring rewrites, and verifying production |
| [Extending quran-api](./extending.md) | Adding new routes, implementing providers, and contribution rules |

## Core Design Guarantees

- **Single shared codebase**: Local Axum execution (`src/main.rs`) and Vercel serverless execution (`api/index.rs`) run the exact same router from `src/routes/mod.rs`.
- **Zero credential exposure**: Clients never supply Quran Foundation credentials. Tokens and secrets are never logged or returned.
- **Exact upstream fidelity**: Proxy handlers return upstream JSON payloads under `data` without stripping fields. Domain structs use `#[serde(flatten)]` to retain extensible upstream properties.
- **Dedicated file per route**: Every HTTP endpoint lives in its own handler file under `src/routes/`.
- **Strict edge validation**: Path bounds, verse keys, pagination caps, language codes, identifiers, and timestamps are validated before hitting upstream.
- **Separate audio timing models**: Chapter-recitation timing segments and ayah-recitation timing segments are kept in distinct structs matching their distinct upstream formats.

## Pre-live vs Production Environments

The Quran Foundation **pre-live** Content API contains only Surah Al-Fatihah (`1`) and Surah Al-Baqarah (`2`). Missing chapters or `404` responses for chapters `3..=114` in pre-live are expected environment behavior. Configure production base URLs and credentials for the full 114-surah dataset and for **Qira'at** endpoints (which are production-only).

## Quick Links

- Project overview: [README.md](../README.md)
- Endpoint-to-file verification matrix: [API_COVERAGE.md](../API_COVERAGE.md)
- Environment template: [.env.example](../.env.example)

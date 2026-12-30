# Extending quran-api

Follow these conventions when adding routes, models, or upstream providers.

## Adding a New Route

1. Create a dedicated handler file under the matching directory in `src/routes/`:
   - Quran endpoints: `src/routes/quran/<category>/<route>.rs`
   - Audio endpoints: `src/routes/audio/<category>/<route>.rs`
   - Search endpoints: `src/routes/search/<route>.rs`
2. Export the module in its parent `mod.rs`.
3. Filter query parameters with `filter_query` using an explicit allowlist.
4. Validate path and query inputs using helpers from `src/core/request.rs` before calling upstream.
5. Call `proxy_content`, `proxy_search`, or `proxy_reflect` with the narrowest `OAuthScope` and appropriate `CacheProfile`.
6. Register the route in `build_router` inside `src/routes/mod.rs`.
7. Add the route to `API_COVERAGE.md` and `docs/api-reference.md`.
8. Add unit or mocked integration tests in `tests/`.

Minimal handler template:

```rust
use crate::{
    core::{
        http_response::{ApiResult, err_response},
        request::{QueryParams, filter_query, validate_language},
    },
    domain::scopes::OAuthScope,
    infrastructure::observability::new_request_id,
    providers::quran_foundation::adapter::CacheProfile,
    routes::common::{AppState, LANGUAGE_QUERY_PARAMS, proxy_content},
};
use axum::extract::{Query, State};
use serde_json::Value;

pub async fn handler(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> ApiResult<Value> {
    let filtered = filter_query(&params, LANGUAGE_QUERY_PARAMS);
    if let Err(error) = validate_language(&filtered) {
        return Err(err_response(error, new_request_id()));
    }
    proxy_content(
        &state,
        "chapters",
        &filtered,
        OAuthScope::ContentQuranRead,
        CacheProfile::Metadata,
    )
    .await
}
```

## Implementing a Custom Provider

Application services depend on the `QuranProvider` trait (`src/providers/mod.rs`). To integrate another Quran data source, implement `QuranProvider` for your adapter type and pass it into `QuranService::new(adapter)`.

## Code Quality Conventions

- No `unwrap()` or `expect()` in production request paths.
- No comments, TODOs, or placeholder handlers in `.rs` files.
- Preserve extensible upstream fields with `#[serde(flatten)]`.
- Keep chapter-recitation and ayah-recitation audio timing structures separate.
- Never log secrets, tokens, or raw authorization headers.
- Do not cache errors, `401`, or `403` responses.

## Pre-Commit Verification

```bash
cargo fmt --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

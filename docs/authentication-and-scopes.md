# Authentication and Scopes

`quran-api` acts as a confidential OAuth2 client on behalf of downstream callers. Consumers of `quran-api` never need Quran Foundation credentials.

## OAuth2 Token Flow

1. A route invokes `QuranFoundationProvider` with the single `OAuthScope` required for that upstream endpoint.
2. `TokenManager` (`src/providers/quran_foundation/oauth.rs`) checks its in-memory per-scope cache under a `tokio::sync::RwLock` (read lock only on cache hits).
3. If a non-expired token exists for that scope, it is returned immediately.
4. On a cache miss, the read lock is released and a per-scope `SingleFlight` coordinates token acquisition so concurrent requests do not hold the cache lock during network I/O or trigger duplicate token exchanges.
5. The leader executes with an explicit timeout (`OAUTH_TIMEOUT_SECONDS`, default `8s`):
   - `POST {QURAN_OAUTH_BASE_URL}/oauth2/token`
   - Authorization: HTTP Basic (`QURAN_CLIENT_ID`, `QURAN_CLIENT_SECRET`)
   - Form body: `grant_type=client_credentials&scope={scope}`
6. Token request timeouts return `503 SERVICE_UNAVAILABLE` rather than hanging.
7. The returned token is cached for `expires_in.saturating_sub(60).max(1)` seconds so tokens refresh before expiry.
8. Every upstream API request attaches:
   - `x-auth-token: {access_token}`
   - `x-client-id: {QURAN_CLIENT_ID}`
   - `accept: application/json`

## Automatic 401 Refresh

If an upstream endpoint returns `401 Unauthorized`:

1. `QuranFoundationClient` invalidates only the exact rejected token (preventing a race where another task already refreshed it).
2. A fresh token is acquired from the OAuth2 endpoint.
3. The original request is retried **once**.
4. If the retry also fails with `401`, `ApiError::Unauthorized` is returned to the caller as HTTP `401`.

## Scope Mapping

Set `QURAN_OAUTH_LEGACY_SCOPE=false` (default) for newer credentials issued with granular scopes. Set `QURAN_OAUTH_LEGACY_SCOPE=true` for legacy credentials that use the umbrella `content` scope.

| Enum Variant | Granular Scope | Legacy Scope | Routes |
| --- | --- | --- | --- |
| `OAuthScope::ContentQuranRead` | `content.quran.read` | `content` | Chapters, verses, text/scripts, juzs, related verses |
| `OAuthScope::ContentTranslationsRead` | `content.translations.read` | `content` | Translations, translation info, footnotes |
| `OAuthScope::ContentTafsirsRead` | `content.tafsirs.read` | `content` | Tafsirs, tafsir info |
| `OAuthScope::ContentAudioRead` | `content.audio.read` | `content` | Recitations, chapter reciters, timestamps, QuranicAudio |
| `OAuthScope::ContentHadithRead` | `content.hadith.read` | `content` | Hadith references, hadith by ayah, hadith count |
| `OAuthScope::ContentAnswersRead` | `content.answers.read` | `content` | Answers by ayah, answer thread by ID, answer count |
| `OAuthScope::ContentMetadataRead` | `content.metadata.read` | `content` | Languages, chapter infos, verse media |
| `OAuthScope::QiraatRead` | `qiraat.read` | `qiraat.read` | Qira'at readers, verses, chapters, junctures |
| `OAuthScope::QuranReflectRead` | `quran_reflect.read` | `quran_reflect.read` | Quran Reflect posts and post details |
| `OAuthScope::Search` | `search` | `search` | Search API |

## Handling Insufficient Scopes

Not every Quran Foundation credential is approved for every scope (for example `qiraat.read` or `quran_reflect.read`). When either the OAuth2 token endpoint or an upstream endpoint rejects a request with `403 Forbidden`:

- `quran-api` does not retry or cache the rejection.
- It returns HTTP `403` with error code `INSUFFICIENT_SCOPE`.

```json
{
  "error": {
    "code": "INSUFFICIENT_SCOPE",
    "message": "Client credentials are not authorized for scope 'qiraat.read'"
  },
  "request_id": "..."
}
```

## Security Guarantees

- `QURAN_CLIENT_SECRET` is never sent in `x-auth-token` or any upstream API request header.
- Neither client secrets nor OAuth access tokens are written to logs or returned in JSON responses.
- Upstream error payloads are parsed only for safe message fields (`message`, `error`, `error_description`, `detail`).

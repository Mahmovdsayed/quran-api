# Error Handling

Every endpoint in `quran-api` returns a predictable JSON envelope for both successes and errors, tagged with a UUID v4 `request_id` for log correlation.

## Success Envelope

```json
{
  "data": {},
  "request_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

Upstream response payloads are preserved verbatim under `data`.

## Error Envelope

```json
{
  "error": {
    "code": "BAD_REQUEST",
    "message": "chapter_number must be between 1 and 114"
  },
  "request_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

## HTTP Status and Error Code Table

| HTTP Status | `error.code` | Cause |
| --- | --- | --- |
| `400` | `BAD_REQUEST` | Invalid path parameter, missing required query parameter, invalid `verse_key`, out-of-bounds division, invalid `language`, or upstream `400` |
| `401` | `UNAUTHORIZED` | OAuth2 credentials rejected or upstream still returned `401` after token refresh retry |
| `403` | `INSUFFICIENT_SCOPE` | OAuth2 token lacks the required scope (commonly `qiraat.read` or `quran_reflect.read`) |
| `404` | `NOT_FOUND` | Requested upstream resource does not exist (also occurs for chapters `3..=114` in pre-live) |
| `422` | `UNPROCESSABLE_ENTITY` | Upstream returned HTTP `422` |
| `429` | `RATE_LIMITED` | Upstream or local rate limit exceeded |
| `502` | `UPSTREAM_ERROR` | Upstream network failure or unexpected HTTP status |
| `502` | `UPSTREAM_INVALID_RESPONSE` | Upstream returned malformed or non-JSON body |
| `503` | `SERVICE_UNAVAILABLE` | Missing required config or upstream `5xx` error |
| `500` | `INTERNAL_ERROR` | Unexpected internal error |

## Input Validation Rules

Validation runs before any cache lookup or upstream call:

| Field / Parameter | Rule |
| --- | --- |
| `chapter_number` / chapter `id` | `1..=114` |
| `page_number` | `1..=604` |
| `juz_number` | `1..=30` |
| `hizb_number` | `1..=60` |
| `rub_el_hizb_number` | `1..=240` |
| `ruku_number` | `1..=558` |
| `manzil_number` | `1..=7` |
| `verse_key` (`from`, `to`) | Format `chapter:verse` with chapter in `1..=114` and verse `>= 1` |
| `page`, `limit` | Positive integer (`>= 1`) |
| `per_page` | `1..=50` (`1..=5` on `/api/quran/hadith/by_ayah/{verse_key}`) |
| `language` | 1..16 ASCII alphanumeric characters, `-`, or `_` |
| `timestamp` | Non-negative integer (milliseconds) |
| `recitation_id`, `reciter_id`, `translation_id`, `tafsir_id`, `footnote_id`, `juncture_id`, `qari_id` | Positive integer (`>= 1`) |
| `question_id`, `post_id` | 1..64 ASCII alphanumeric characters, `-`, `_`, or `:` |

## Troubleshooting

- **`403 INSUFFICIENT_SCOPE` on Qira'at or Quran Reflect**: Confirm your Quran Foundation client is approved for `qiraat.read` or `quran_reflect.read` in the developer console, and note that Qira'at is production-only.
- **`401 UNAUTHORIZED` on all content endpoints**: Verify `QURAN_CLIENT_ID`, `QURAN_CLIENT_SECRET`, and `QURAN_OAUTH_BASE_URL`. If your app uses legacy credentials, set `QURAN_OAUTH_LEGACY_SCOPE=true`.
- **`404 NOT_FOUND` on chapters 3..114**: Check whether `QURAN_API_BASE_URL` points to the pre-live environment, which only contains chapters 1 and 2.
- **`503 SERVICE_UNAVAILABLE` at startup**: Ensure `QURAN_CLIENT_ID` and `QURAN_CLIENT_SECRET` are set.

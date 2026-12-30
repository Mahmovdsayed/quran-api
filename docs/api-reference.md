# API Reference

All endpoints accept `GET` and return the standard `{ "data": ..., "request_id": "..." }` envelope on success or `{ "error": { "code": "...", "message": "..." }, "request_id": "..." }` on failure.

## Query Allowlists

Each endpoint family forwards only documented allowlisted query parameters (trimmed and sorted canonically for caching):

- **Verse parameters**: `language`, `words`, `translations`, `audio`, `tafsirs`, `word_fields`, `translation_fields`, `tafsir_fields`, `fields`, `page`, `per_page`, `mushaf`, `filter_page_words`, `filter_juz_words`, `filter_hizb_words`, `from`, `to`
- **Script parameters**: `chapter_number`, `juz_number`, `page_number`, `hizb_number`, `rub_el_hizb_number`, `ruku_number`, `manzil_number`, `verse_key`, `fields`, `mushaf`
- **Translation parameters**: script parameters + `foot_notes`, `page`, `per_page`
- **Tafsir parameters**: script parameters + `mushaf`, `words`, `page`, `per_page`
- **Ayah-recitation parameters**: script parameters + `page`, `per_page`
- **Search parameters**: `q`, `query` (aliased to `q`), `size`, `per_page`, `page`, `language`, `translations`, `filter_chapter`, `filter_juz`, `filter_page`, `filter_hizb`, `mode`

## System

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /` | local | none | none |
| `GET /api` | local | none | none |
| `GET /health` | local (independent of Redis/OAuth) | none | none |
| `GET /api/health` | local (independent of Redis/OAuth) | none | none |
| `GET /ready` | local readiness (`cache_mode`, `dependencies.redis`) | none | none |
| `GET /api/ready` | local readiness (`cache_mode`, `dependencies.redis`) | none | none |

## Chapters

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/quran/chapters` | `/chapters` | `language` | `content.quran.read` |
| `GET /api/quran/chapters/{id}` | `/chapters/{id}` | `language` | `content.quran.read` |
| `GET /api/quran/chapters/{id}/info` | `/chapters/{id}/info` | `language` | `content.quran.read` |

```bash
curl "http://localhost:3000/api/quran/chapters?language=en"
curl "http://localhost:3000/api/quran/chapters/1?language=en"
curl "http://localhost:3000/api/quran/chapters/1/info?language=en"
```

## Verses

| Route | Upstream | Validation | Scope |
| --- | --- | --- | --- |
| `GET /api/quran/verses/by_chapter/{chapter_number}` | `/verses/by_chapter/{chapter_number}` | `chapter_number`: `1..=114`, `per_page`: `1..=50` | `content.quran.read` |
| `GET /api/quran/verses/by_key/{verse_key}` | `/verses/by_key/{verse_key}` | `verse_key`: `chapter:verse` | `content.quran.read` |
| `GET /api/quran/verses/{verse_key}` | `/verses/by_key/{verse_key}` | `verse_key`: `chapter:verse` | `content.quran.read` |
| `GET /api/quran/verses/by_page/{page_number}` | `/verses/by_page/{page_number}` | `page_number`: `1..=604`, `per_page`: `1..=50` | `content.quran.read` |
| `GET /api/quran/verses/by_juz/{juz_number}` | `/verses/by_juz/{juz_number}` | `juz_number`: `1..=30`, `per_page`: `1..=50` | `content.quran.read` |
| `GET /api/quran/verses/by_hizb/{hizb_number}` | `/verses/by_hizb/{hizb_number}` | `hizb_number`: `1..=60`, `per_page`: `1..=50` | `content.quran.read` |
| `GET /api/quran/verses/by_rub_el_hizb/{rub_el_hizb_number}` | `/verses/by_rub/{rub_el_hizb_number}` | `rub_el_hizb_number`: `1..=240`, `per_page`: `1..=50` | `content.quran.read` |
| `GET /api/quran/verses/by_ruku/{ruku_number}` | `/verses/by_ruku/{ruku_number}` | `ruku_number`: `1..=558`, `per_page`: `1..=50` | `content.quran.read` |
| `GET /api/quran/verses/by_manzil/{manzil_number}` | `/verses/by_manzil/{manzil_number}` | `manzil_number`: `1..=7`, `per_page`: `1..=50` | `content.quran.read` |
| `GET /api/quran/verses/by_range` | `/verses/by_range` | required `from`, `to` verse keys; `per_page`: `1..=50` | `content.quran.read` |
| `GET /api/quran/verses/random` | `/verses/random` | uncached | `content.quran.read` |

```bash
curl "http://localhost:3000/api/quran/verses/by_chapter/1?language=en&words=true&translations=131&page=1&per_page=7"
curl "http://localhost:3000/api/quran/verses/by_key/2:255?fields=text_uthmani,text_indopak_nastaleeq"
curl "http://localhost:3000/api/quran/verses/by_range?from=2:255&to=2:257&translations=131"
```

## Quran Text and Scripts

All script routes accept the script parameter allowlist and use `content.quran.read` with `CacheProfile::Metadata`:

| Route | Upstream |
| --- | --- |
| `GET /api/quran/verses/uthmani` | `/quran/verses/uthmani` |
| `GET /api/quran/verses/uthmani_simple` | `/quran/verses/uthmani_simple` |
| `GET /api/quran/verses/uthmani_tajweed` | `/quran/verses/uthmani_tajweed` |
| `GET /api/quran/verses/imlaei` | `/quran/verses/imlaei` |
| `GET /api/quran/verses/imlaei_simple` | `/quran/verses/imlaei_simple` |
| `GET /api/quran/verses/indopak` | `/quran/verses/indopak` |
| `GET /api/quran/verses/indopak_nastaleeq` | `/quran/verses/indopak_nastaleeq` |
| `GET /api/quran/verses/qpc_hafs` | `/quran/verses/qpc_hafs` |
| `GET /api/quran/verses/code_v1` | `/quran/verses/code_v1` |
| `GET /api/quran/verses/code_v2` | `/quran/verses/code_v2` |

```bash
curl "http://localhost:3000/api/quran/verses/uthmani_tajweed?chapter_number=1"
```

## Divisions, Translations, and Tafsirs

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/quran/juzs` | `/juzs` | `mushaf`, `mushaf_id` | `content.quran.read` |
| `GET /api/quran/translations/{translation_id}` | `/quran/translations/{translation_id}` | translation allowlist | `content.translations.read` |
| `GET /api/quran/tafsirs/{tafsir_id}` | `/quran/tafsirs/{tafsir_id}` | tafsir allowlist | `content.tafsirs.read` |

```bash
curl "http://localhost:3000/api/quran/juzs?mushaf=1"
curl "http://localhost:3000/api/quran/translations/131?chapter_number=1&foot_notes=true"
curl "http://localhost:3000/api/quran/tafsirs/169?chapter_number=1"
```

## Resources

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/quran/resources/translations` | `/resources/translations` | `language` | `content.translations.read` |
| `GET /api/quran/resources/translations/{translation_id}/info` | `/resources/translations/{translation_id}/info` | `language` | `content.translations.read` |
| `GET /api/quran/resources/tafsirs` | `/resources/tafsirs` | `language` | `content.tafsirs.read` |
| `GET /api/quran/resources/tafsirs/{tafsir_id}/info` | `/resources/tafsirs/{tafsir_id}/info` | `language` | `content.tafsirs.read` |
| `GET /api/quran/resources/recitations` | `/resources/recitations` | `language` | `content.audio.read` |
| `GET /api/quran/resources/recitations/{recitation_id}/info` | `/resources/recitations/{recitation_id}/info` | `language` | `content.audio.read` |
| `GET /api/quran/resources/recitation_styles` | `/resources/recitation_styles` | none | `content.audio.read` |
| `GET /api/quran/resources/chapter_reciters` | `/resources/chapter_reciters` | `language` | `content.audio.read` |
| `GET /api/quran/resources/languages` | `/resources/languages` | `language` | `content.metadata.read` |
| `GET /api/quran/resources/mushafs` | `/resources/mushafs` | `language` | `content.metadata.read` |
| `GET /api/quran/resources/chapter_infos` | `/resources/chapter_infos` | `language` | `content.metadata.read` |
| `GET /api/quran/resources/verse_media` | `/resources/verse_media` | none | `content.metadata.read` |

## Audio and Recitations

All routes below use `content.audio.read`. See [Audio Guide](./audio-guide.md) for ID-space and URL resolution details.

| Route | Upstream | Validation |
| --- | --- | --- |
| `GET /api/audio/recitations` | `/resources/recitations` | `language` |
| `GET /api/audio/recitations/{recitation_id}` | `/recitations/{recitation_id}` | `recitation_id >= 1` |
| `GET /api/audio/recitations/{recitation_id}/info` | `/resources/recitations/{recitation_id}/info` | `recitation_id >= 1`, `language` |
| `GET /api/audio/recitations/{recitation_id}/by_chapter/{chapter_number}` | `/recitations/{recitation_id}/by_chapter/{chapter_number}` | `chapter_number`: `1..=114` |
| `GET /api/audio/recitations/{recitation_id}/by_ayah/{verse_key}` | `/recitations/{recitation_id}/by_ayah/{verse_key}` | `verse_key`: `chapter:verse` |
| `GET /api/audio/recitations/{recitation_id}/by_juz/{juz_number}` | `/recitations/{recitation_id}/by_juz/{juz_number}` | `juz_number`: `1..=30` |
| `GET /api/audio/recitations/{recitation_id}/by_page/{page_number}` | `/recitations/{recitation_id}/by_page/{page_number}` | `page_number`: `1..=604` |
| `GET /api/audio/recitations/{recitation_id}/by_hizb/{hizb_number}` | `/recitations/{recitation_id}/by_hizb/{hizb_number}` | `hizb_number`: `1..=60` |
| `GET /api/audio/recitations/{recitation_id}/by_rub_el_hizb/{rub_el_hizb_number}` | `/recitations/{recitation_id}/by_rub_el_hizb/{rub_el_hizb_number}` | `rub_el_hizb_number`: `1..=240` |
| `GET /api/audio/recitations/{recitation_id}/by_ruku/{ruku_number}` | `/recitations/{recitation_id}/by_ruku/{ruku_number}` | `ruku_number`: `1..=558` |
| `GET /api/audio/recitations/{recitation_id}/by_manzil/{manzil_number}` | `/recitations/{recitation_id}/by_manzil/{manzil_number}` | `manzil_number`: `1..=7` |

## Chapter Reciters and Timestamps

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/audio/chapter_reciters` | `/resources/chapter_reciters` | `language` | `content.audio.read` |
| `GET /api/audio/chapter_recitations/{reciter_id}` | `/chapter_recitations/{reciter_id}` | `language` | `content.audio.read` |
| `GET /api/audio/chapter_recitations/{reciter_id}/{chapter_number}` | `/chapter_recitations/{reciter_id}/{chapter_number}` | `segments` | `content.audio.read` |
| `GET /api/audio/reciters/{reciter_id}/lookup` | `/audio/reciters/{reciter_id}/lookup` | `chapter_number` (required), `timestamp` (required, ms), `segments` | `content.audio.read` |
| `GET /api/audio/reciters/{reciter_id}/timestamp` | `/audio/reciters/{reciter_id}/timestamp` | `chapter_number`, `verse_key`, `word_key`, `from`, `to`, `segments` | `content.audio.read` |

## QuranicAudio

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/audio/quranic_audio/qaris` | `/audio/qaris` | `section_id`, `home`, `language`, `page`, `per_page` | `content.audio.read` |
| `GET /api/audio/quranic_audio/qaris/{id}` | `/audio/qaris/{id}` | none | `content.audio.read` |
| `GET /api/audio/quranic_audio/qaris/{id}/audio_files` | `/audio/qaris/{id}/audio_files` | none | `content.audio.read` |
| `GET /api/audio/quranic_audio/qaris/{id}/related` | `/audio/qaris/{id}/related` | none | `content.audio.read` |
| `GET /api/audio/quranic_audio/sections` | `/audio/sections` | none | `content.audio.read` |
| `GET /api/audio/quranic_audio/surahs` | `/audio/surahs` | none | `content.audio.read` |
| `GET /api/audio/quranic_audio/surahs/{id}` | `/audio/surahs/{id}` | none (`id`: `1..=114`) | `content.audio.read` |

## Related Content

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/quran/related_verses/{verse_key}` | `/verses/{verse_key}/related_verses` | `language`, `page`, `per_page` | `content.quran.read` |
| `GET /api/quran/footnotes/{footnote_id}` | `/foot_notes/{footnote_id}` | none | `content.translations.read` |
| `GET /api/quran/hadith/references/{verse_key}` | `/hadith/references/by_ayah/{verse_key}` | `language`, `page`, `limit` | `content.hadith.read` |
| `GET /api/quran/hadith/by_ayah/{verse_key}` | `/hadith/by_ayah/{verse_key}` | `language`, `page`, `limit` (`1..=5`) | `content.hadith.read` |
| `GET /api/quran/hadith/count` | `/hadith/count` | `from` (required), `to` (required), `language` | `content.hadith.read` |
| `GET /api/quran/answers/by_ayah/{verse_key}` | `/answers/by_ayah/{verse_key}` | `language`, `page`, `page_size`, `per_page` | `content.answers.read` |
| `GET /api/quran/answers/count` | `/answers/count` | `from` (required), `to` (required), `language` | `content.answers.read` |
| `GET /api/quran/answers/{question_id}` | `/answers/{question_id}` | `language` | `content.answers.read` |

## Qira'at

Production only upstream.

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/quran/qiraat/readers` | `/qiraat/readers` | `language`, `include`, `page`, `per_page` | `qiraat.read` |
| `GET /api/quran/qiraat/verses/{verse_key}` | `/qiraat/verses/{verse_key}` | `language`, `readers`, `include`, `include_transmitters`, `text_field` | `qiraat.read` |
| `GET /api/quran/qiraat/chapters/{chapter_number}` | `/qiraat/chapters/{chapter_number}` | `language`, `page`, `per_page` (`1..=100`), `readers`, `include`, `text_field` | `qiraat.read` |
| `GET /api/quran/qiraat/junctures/{juncture_id}` | `/qiraat/junctures/{juncture_id}` | `language`, `include`, `text_field` | `qiraat.read` |

## Quran Reflect

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/quran/quran_reflect/posts` | Quran Reflect `/posts/feed` | `page`, `per_page`, `limit`, `tab`, `language`, `languages`, `filter[...]` (e.g. `filter[postTypeIds]`, `filter[strictLanguages]`, `filter[references][0][...]`), `include`, `sort` | `post.read` |
| `GET /api/quran/quran_reflect/posts/{post_id}` | Quran Reflect `/posts/{post_id}` | `include`, `language` | `post.read` |

## Search

| Route | Upstream | Query | Scope |
| --- | --- | --- | --- |
| `GET /api/search` | Search API `/search` | `q` (required; `query` accepted as alias), `size`, `per_page`, `page`, `language`, `translations`, `filter_chapter`, `filter_juz`, `filter_page`, `filter_hizb`, `mode` | `search` |

```bash
curl "http://localhost:3000/api/search?q=mercy&language=en&page=1&size=10"
```

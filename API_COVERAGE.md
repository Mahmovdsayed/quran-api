# API Coverage Matrix

Every documented Quran Foundation Content API v4 and Search API v1 endpoint mapped to its local route, dedicated handler file, and required OAuth2 scope.

## System

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/` , `/api` | GET | local | none | `src/routes/index.rs` |
| `/health` , `/api/health` | GET | local | none | `src/routes/health.rs` (and `api/health.rs` on Vercel) |
| `/ready` , `/api/ready` | GET | local | none | `src/routes/ready.rs` |

## A. Quran Chapters

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/api/quran/chapters` | GET | `/chapters` | `content.quran.read` | `src/routes/quran/chapters/index.rs` |
| `/api/quran/chapters/{id}` | GET | `/chapters/{id}` | `content.quran.read` | `src/routes/quran/chapters/by_id.rs` |
| `/api/quran/chapters/{id}/info` | GET | `/chapters/{id}/info` | `content.quran.read` | `src/routes/quran/chapters/info.rs` |

## B. Quran Verses

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/api/quran/verses/by_chapter/{chapter_number}` | GET | `/verses/by_chapter/{chapter_number}` | `content.quran.read` | `src/routes/quran/verses/by_chapter.rs` |
| `/api/quran/verses/{verse_key}` , `/api/quran/verses/by_key/{verse_key}` | GET | `/verses/by_key/{verse_key}` | `content.quran.read` | `src/routes/quran/verses/by_key.rs` |
| `/api/quran/verses/by_page/{page_number}` | GET | `/verses/by_page/{page_number}` | `content.quran.read` | `src/routes/quran/verses/by_page.rs` |
| `/api/quran/verses/by_juz/{juz_number}` | GET | `/verses/by_juz/{juz_number}` | `content.quran.read` | `src/routes/quran/verses/by_juz.rs` |
| `/api/quran/verses/by_hizb/{hizb_number}` | GET | `/verses/by_hizb/{hizb_number}` | `content.quran.read` | `src/routes/quran/verses/by_hizb.rs` |
| `/api/quran/verses/by_rub_el_hizb/{rub_el_hizb_number}` | GET | `/verses/by_rub/{rub_el_hizb_number}` | `content.quran.read` | `src/routes/quran/verses/by_rub_el_hizb.rs` |
| `/api/quran/verses/by_ruku/{ruku_number}` | GET | `/verses/by_ruku/{ruku_number}` | `content.quran.read` | `src/routes/quran/verses/by_ruku.rs` |
| `/api/quran/verses/by_manzil/{manzil_number}` | GET | `/verses/by_manzil/{manzil_number}` | `content.quran.read` | `src/routes/quran/verses/by_manzil.rs` |
| `/api/quran/verses/by_range` | GET | `/verses/by_range` | `content.quran.read` | `src/routes/quran/verses/by_range.rs` |
| `/api/quran/verses/random` | GET | `/verses/random` | `content.quran.read` | `src/routes/quran/verses/random.rs` |

## C. Quran Text & Scripts

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/api/quran/verses/uthmani` | GET | `/quran/verses/uthmani` | `content.quran.read` | `src/routes/quran/text/uthmani.rs` |
| `/api/quran/verses/uthmani_simple` | GET | `/quran/verses/uthmani_simple` | `content.quran.read` | `src/routes/quran/text/uthmani_simple.rs` |
| `/api/quran/verses/uthmani_tajweed` | GET | `/quran/verses/uthmani_tajweed` | `content.quran.read` | `src/routes/quran/text/uthmani_tajweed.rs` |
| `/api/quran/verses/imlaei` | GET | `/quran/verses/imlaei` | `content.quran.read` | `src/routes/quran/text/imlaei.rs` |
| `/api/quran/verses/imlaei_simple` | GET | `/quran/verses/imlaei_simple` | `content.quran.read` | `src/routes/quran/text/imlaei_simple.rs` |
| `/api/quran/verses/indopak` | GET | `/quran/verses/indopak` | `content.quran.read` | `src/routes/quran/text/indopak.rs` |
| `/api/quran/verses/indopak_nastaleeq` | GET | `/quran/verses/indopak_nastaleeq` | `content.quran.read` | `src/routes/quran/text/indopak_nastaleeq.rs` |
| `/api/quran/verses/qpc_hafs` | GET | `/quran/verses/qpc_hafs` | `content.quran.read` | `src/routes/quran/text/qpc_hafs.rs` |
| `/api/quran/verses/code_v1` | GET | `/quran/verses/code_v1` | `content.quran.read` | `src/routes/quran/text/code_v1.rs` |
| `/api/quran/verses/code_v2` | GET | `/quran/verses/code_v2` | `content.quran.read` | `src/routes/quran/text/code_v2.rs` |

## D. Divisions, Translations & Tafsirs

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/api/quran/juzs` | GET | `/juzs` | `content.quran.read` | `src/routes/quran/juzs/index.rs` |
| `/api/quran/translations/{translation_id}` | GET | `/quran/translations/{translation_id}` | `content.translations.read` | `src/routes/quran/translations/by_id.rs` |
| `/api/quran/tafsirs/{tafsir_id}` | GET | `/quran/tafsirs/{tafsir_id}` | `content.tafsirs.read` | `src/routes/quran/tafsirs/by_id.rs` |

## E. Resources

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/api/quran/resources/translations` | GET | `/resources/translations` | `content.translations.read` | `src/routes/quran/resources/translations.rs` |
| `/api/quran/resources/translations/{translation_id}/info` | GET | `/resources/translations/{translation_id}/info` | `content.translations.read` | `src/routes/quran/resources/translation_info.rs` |
| `/api/quran/resources/tafsirs` | GET | `/resources/tafsirs` | `content.tafsirs.read` | `src/routes/quran/resources/tafsirs.rs` |
| `/api/quran/resources/tafsirs/{tafsir_id}/info` | GET | `/resources/tafsirs/{tafsir_id}/info` | `content.tafsirs.read` | `src/routes/quran/resources/tafsir_info.rs` |
| `/api/quran/resources/recitations` | GET | `/resources/recitations` | `content.audio.read` | `src/routes/quran/resources/recitations.rs` |
| `/api/quran/resources/recitations/{recitation_id}/info` | GET | `/resources/recitations/{recitation_id}/info` | `content.audio.read` | `src/routes/quran/resources/recitation_info.rs` |
| `/api/quran/resources/recitation_styles` | GET | `/resources/recitation_styles` | `content.audio.read` | `src/routes/quran/resources/recitation_styles.rs` |
| `/api/quran/resources/chapter_reciters` | GET | `/resources/chapter_reciters` | `content.audio.read` | `src/routes/quran/resources/chapter_reciters.rs` |
| `/api/quran/resources/languages` | GET | `/resources/languages` | `content.metadata.read` | `src/routes/quran/resources/languages.rs` |
| `/api/quran/resources/mushafs` | GET | `/resources/mushafs` | `content.metadata.read` | `src/routes/quran/resources/mushafs.rs` |
| `/api/quran/resources/chapter_infos` | GET | `/resources/chapter_infos` | `content.metadata.read` | `src/routes/quran/resources/chapter_infos.rs` |
| `/api/quran/resources/verse_media` | GET | `/resources/verse_media` | `content.metadata.read` | `src/routes/quran/resources/verse_media.rs` |

## F. Audio & Recitations

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/api/audio/recitations` | GET | `/resources/recitations` | `content.audio.read` | `src/routes/audio/recitations/index.rs` |
| `/api/audio/recitations/{recitation_id}` | GET | `/recitations/{recitation_id}` | `content.audio.read` | `src/routes/audio/recitations/by_id.rs` |
| `/api/audio/recitations/{recitation_id}/info` | GET | `/resources/recitations/{recitation_id}/info` | `content.audio.read` | `src/routes/audio/recitations/info.rs` |
| `/api/audio/recitations/{recitation_id}/by_chapter/{chapter_number}` | GET | `/recitations/{recitation_id}/by_chapter/{chapter_number}` | `content.audio.read` | `src/routes/audio/recitations/by_chapter.rs` |
| `/api/audio/recitations/{recitation_id}/by_ayah/{verse_key}` | GET | `/recitations/{recitation_id}/by_ayah/{verse_key}` | `content.audio.read` | `src/routes/audio/recitations/by_ayah.rs` |
| `/api/audio/recitations/{recitation_id}/by_juz/{juz_number}` | GET | `/recitations/{recitation_id}/by_juz/{juz_number}` | `content.audio.read` | `src/routes/audio/recitations/by_juz.rs` |
| `/api/audio/recitations/{recitation_id}/by_page/{page_number}` | GET | `/recitations/{recitation_id}/by_page/{page_number}` | `content.audio.read` | `src/routes/audio/recitations/by_page.rs` |
| `/api/audio/recitations/{recitation_id}/by_hizb/{hizb_number}` | GET | `/recitations/{recitation_id}/by_hizb/{hizb_number}` | `content.audio.read` | `src/routes/audio/recitations/by_hizb.rs` |
| `/api/audio/recitations/{recitation_id}/by_rub_el_hizb/{rub_el_hizb_number}` | GET | `/recitations/{recitation_id}/by_rub_el_hizb/{rub_el_hizb_number}` | `content.audio.read` | `src/routes/audio/recitations/by_rub_el_hizb.rs` |
| `/api/audio/recitations/{recitation_id}/by_ruku/{ruku_number}` | GET | `/recitations/{recitation_id}/by_ruku/{ruku_number}` | `content.audio.read` | `src/routes/audio/recitations/by_ruku.rs` |
| `/api/audio/recitations/{recitation_id}/by_manzil/{manzil_number}` | GET | `/recitations/{recitation_id}/by_manzil/{manzil_number}` | `content.audio.read` | `src/routes/audio/recitations/by_manzil.rs` |
| `/api/audio/chapter_reciters` | GET | `/resources/chapter_reciters` | `content.audio.read` | `src/routes/audio/chapter_reciters/index.rs` |
| `/api/audio/chapter_recitations/{reciter_id}` | GET | `/chapter_recitations/{reciter_id}` | `content.audio.read` | `src/routes/audio/chapter_reciters/audio_files.rs` |
| `/api/audio/chapter_recitations/{reciter_id}/{chapter_number}` | GET | `/chapter_recitations/{reciter_id}/{chapter_number}` | `content.audio.read` | `src/routes/audio/chapter_reciters/chapter_audio.rs` |
| `/api/audio/reciters/{reciter_id}/lookup` | GET | `/audio/reciters/{reciter_id}/lookup` | `content.audio.read` | `src/routes/audio/timestamps/lookup.rs` |
| `/api/audio/reciters/{reciter_id}/timestamp` | GET | `/audio/reciters/{reciter_id}/timestamp` | `content.audio.read` | `src/routes/audio/timestamps/range.rs` |
| `/api/audio/quranic_audio/qaris` | GET | `/audio/qaris` | `content.audio.read` | `src/routes/audio/quranic_audio/qaris.rs` |
| `/api/audio/quranic_audio/qaris/{id}` | GET | `/audio/qaris/{id}` | `content.audio.read` | `src/routes/audio/quranic_audio/qari_by_id.rs` |
| `/api/audio/quranic_audio/qaris/{id}/audio_files` | GET | `/audio/qaris/{id}/audio_files` | `content.audio.read` | `src/routes/audio/quranic_audio/qari_audio_files.rs` |
| `/api/audio/quranic_audio/qaris/{id}/related` | GET | `/audio/qaris/{id}/related` | `content.audio.read` | `src/routes/audio/quranic_audio/related_qaris.rs` |
| `/api/audio/quranic_audio/sections` | GET | `/audio/sections` | `content.audio.read` | `src/routes/audio/quranic_audio/sections.rs` |
| `/api/audio/quranic_audio/surahs` | GET | `/audio/surahs` | `content.audio.read` | `src/routes/audio/quranic_audio/surahs.rs` |
| `/api/audio/quranic_audio/surahs/{id}` | GET | `/audio/surahs/{id}` | `content.audio.read` | `src/routes/audio/quranic_audio/surah_by_id.rs` |

## G. Related Content

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/api/quran/related_verses/{verse_key}` | GET | `/verses/{verse_key}/related_verses` | `content.quran.read` | `src/routes/quran/related_verses/by_ayah.rs` |
| `/api/quran/footnotes/{footnote_id}` | GET | `/foot_notes/{footnote_id}` | `content.translations.read` | `src/routes/quran/footnotes/by_id.rs` |
| `/api/quran/hadith/references/{verse_key}` | GET | `/hadith/references/by_ayah/{verse_key}` | `content.hadith.read` | `src/routes/quran/hadith/references_by_ayah.rs` |
| `/api/quran/hadith/by_ayah/{verse_key}` | GET | `/hadith/by_ayah/{verse_key}` | `content.hadith.read` | `src/routes/quran/hadith/by_ayah.rs` |
| `/api/quran/hadith/count` | GET | `/hadith/count` | `content.hadith.read` | `src/routes/quran/hadith/count.rs` |
| `/api/quran/answers/by_ayah/{verse_key}` | GET | `/answers/by_ayah/{verse_key}` | `content.answers.read` | `src/routes/quran/answers/by_ayah.rs` |
| `/api/quran/answers/count` | GET | `/answers/count` | `content.answers.read` | `src/routes/quran/answers/count.rs` |
| `/api/quran/answers/{question_id}` | GET | `/answers/{question_id}` | `content.answers.read` | `src/routes/quran/answers/by_id.rs` |
| `/api/quran/qiraat/readers` | GET | `/qiraat/readers` | `qiraat.read` (production only) | `src/routes/quran/qiraat/readers.rs` |
| `/api/quran/qiraat/verses/{verse_key}` | GET | `/qiraat/verses/{verse_key}` | `qiraat.read` (production only) | `src/routes/quran/qiraat/by_verse.rs` |
| `/api/quran/qiraat/chapters/{chapter_number}` | GET | `/qiraat/chapters/{chapter_number}` | `qiraat.read` (production only) | `src/routes/quran/qiraat/by_chapter.rs` |
| `/api/quran/qiraat/junctures/{juncture_id}` | GET | `/qiraat/junctures/{juncture_id}` | `qiraat.read` (production only) | `src/routes/quran/qiraat/juncture.rs` |
| `/api/quran/quran_reflect/posts` | GET | Quran Reflect `/posts/feed` | `post.read` | `src/routes/quran/quran_reflect/posts.rs` |
| `/api/quran/quran_reflect/posts/{post_id}` | GET | Quran Reflect `/posts/{post_id}` | `post.read` | `src/routes/quran/quran_reflect/post_by_id.rs` |

## H. Search API

| Local Route | Method | Upstream Path | Scope | Handler File |
| --- | --- | --- | --- | --- |
| `/api/search` | GET | Search API `/search` | `search` | `src/routes/search/index.rs` |

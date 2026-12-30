# Audio Guide

`quran-api` exposes the full Quran Foundation Audio API without downloading or proxying binary audio files. Clients receive the original CDN URLs, metadata, and timing segments directly.

## Two Distinct ID Spaces

Do not mix these IDs:

| ID Type | Source Endpoint | Used With |
| --- | --- | --- |
| `recitation_id` | `/api/audio/recitations` | `/api/audio/recitations/{recitation_id}/...` (ayah-by-ayah) |
| `reciter_id` | `/api/audio/chapter_reciters` | `/api/audio/chapter_recitations/...`, `/api/audio/reciters/{reciter_id}/...`, `/api/audio/quranic_audio/qaris/{id}` |

## Resolving Audio URLs

`quran-api` preserves upstream audio URLs verbatim:

- **Full-chapter audio** (`chapter_recitations` / `quranic_audio`): returns absolute CDN URLs (for example `https://download.quranicaudio.com/...`).
- **Ayah-by-ayah audio** (`recitations`): relative paths such as `Alafasy/mp3/001001.mp3` should be resolved against `https://verses.quran.foundation/`.
- **Protocol-relative URLs** (`//mirrors.quranicaudio.com/...`): prepend `https:` on the client.

## Separate Timing Segment Models

Because chapter-recitation timings and ayah-recitation timings have different upstream shapes, `src/domain/audio.rs` models them separately:

- **Chapter recitations**: `ChapterAudioFile` -> `timestamps: Vec<ChapterVerseTimestamp>` -> `segments: Vec<Value>` (and `ChapterTimingSegment`).
- **Ayah recitations**: `AyahAudioFile` -> `segments: Vec<Vec<Value>>` (and `AyahTimingSegment`).

## Common Audio Workflows

### 1. Continuous Chapter Playback with Word Highlighting

```bash
curl "http://localhost:3000/api/audio/chapter_reciters?language=en"
curl "http://localhost:3000/api/audio/chapter_recitations/7/1?segments=true"
```

### 2. Reverse Lookup: Which Verse Is Playing at Timestamp X?

```bash
curl "http://localhost:3000/api/audio/reciters/7/lookup?chapter_number=1&timestamp=5000&segments=true"
```

### 3. Timestamp Range for a Chapter, Verse, or Word

```bash
curl "http://localhost:3000/api/audio/reciters/7/timestamp?chapter_number=1&verse_key=1:1&segments=true"
```

### 4. Ayah-by-Ayah Playback

```bash
curl "http://localhost:3000/api/audio/recitations?language=en"
curl "http://localhost:3000/api/audio/recitations/7/by_ayah/1:1?fields=segments,duration"
curl "http://localhost:3000/api/audio/recitations/7/by_page/1?fields=segments,duration"
```

### 5. Browsing QuranicAudio

```bash
curl "http://localhost:3000/api/audio/quranic_audio/sections"
curl "http://localhost:3000/api/audio/quranic_audio/qaris?section_id=1"
curl "http://localhost:3000/api/audio/quranic_audio/qaris/7"
curl "http://localhost:3000/api/audio/quranic_audio/qaris/7/audio_files"
curl "http://localhost:3000/api/audio/quranic_audio/qaris/7/related"
curl "http://localhost:3000/api/audio/quranic_audio/surahs"
curl "http://localhost:3000/api/audio/quranic_audio/surahs/1"
```

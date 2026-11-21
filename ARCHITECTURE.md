# MOTE Architecture (v1.0.0)

MOTE is a local-first Tauri v2 + Svelte 5 + Rust + AndroidX Media3 audio player with no cloud backend or telemetry.

## 1. Layer Breakdown

```text
Svelte 5 UI (src/)
   ↕ Tauri invoke / WebView IPC
Rust Core & SQLite DB (src-tauri/src/{lib.rs, library.rs})
   ↕ Tauri Mobile Plugin Channel
Kotlin Android Service & Widgets (src-tauri/gen/android/.../app/mote/player/)
```

### Frontend (`src/`)
- **Entry & Shell**: [index.html](index.html) displays the inline `900ms` MOTE orbital reveal overlay (`#font-boot`), preloads local Jost (`jost-latin*.woff2`) and `sf-arabic.woff`, and boots [src/main.ts](src/main.ts).
- **Navigation**: Three top-level tabs (`Home`, `Library`, `Search`) managed in [src/App.svelte](src/App.svelte) via [src/lib/BottomNavigation.svelte](src/lib/BottomNavigation.svelte), plus a separate full-screen **Now Playing** destination opened from [src/lib/MiniPlayer.svelte](src/lib/MiniPlayer.svelte). Settings and utilities open in sheets or the full-screen Settings overlay.
- **Browser Preview**: When not running inside Tauri/Android, [src/lib/audio.ts](src/lib/audio.ts) and [src/lib/library.ts](src/lib/library.ts) gracefully defer to in-app `<audio>` file imports.

### Rust Backend & SQLite (`src-tauri/src/`)
- **Crate**: `mote` (`mote_lib`).
- **Database**: Embedded SQLite (`rusqlite` with `bundled` SQLite in WAL mode, current `SCHEMA_VERSION = 13`), storing tracks, MediaStore/SAF sources, playlists, playback history, listening sessions, metadata overrides, and user preferences.
- **Search & Normalization**: Unicode NFKC normalization with Arabic/Persian character folding (`ي`/`ى` -> `ی`, `ك` -> `ک`).

### Android Native (`src-tauri/gen/android/app/src/main/java/app/mote/player/`)
- **AudioPlugin**: Bridges Tauri commands to Media3 playback, MediaStore audio indexing, Storage Access Framework (SAF) folder permissions, track deletion, and artwork decoding.
- **PlaybackService**: Foreground `MediaSessionService` hosting `ExoPlayer`, audio focus handling, system lock-screen/notification controls, sleep timer, hardware 5-band Equalizer, and durable JSON queue snapshot restoration (`PlaybackSnapshotStore`, `PlaybackHistoryJournal`).
- **Widgets**: `MoteCompactWidget` (2×2) and `MoteWideWidget` (4×2) updated by `MoteWidgetManager` and `MoteWidgetActionReceiver` in MOTE's fixed dark palette.

## 2. Privacy & Permissions Boundaries

- **Release builds are offline**: Release `AndroidManifest.xml` omits `android.permission.INTERNET`. Only debug builds merge `src-tauri/android/AndroidManifest.debug.xml` (`INTERNET`) so Vite HMR works during development.
- **Local storage only**: Auto Backup is disabled (`android:allowBackup="false"`) and device transfer rules exclude internal database/preferences files.
- **Backup portability**: JSON exports (`mote-backup-YYYY-MM-DD.json`) support version 1 and version 2 schemas for favorites, playlists, and metadata overrides.

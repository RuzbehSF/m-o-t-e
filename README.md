# MOTE

**Sound, without noise.**

MOTE (`app.mote.player`) is a minimal, quiet, offline-first Android music player built with Tauri v2, Svelte 5, Rust, SQLite, Kotlin, and AndroidX Media3. It focuses strictly on browsing, searching, and listening to the music already stored on your device.

## Version

- **Version**: `1.0.0` (Android `versionCode` `1000000`)
- **Application ID**: `app.mote.player`

## Product philosophy

- Offline-first personal music player: no social feeds, no online streaming or discovery shelves, no online lyrics lookup, and no cloud tracking.
- Strictly three bottom navigation tabs: **Home** (main player), **Library**, and **Search**.
- Fixed warm monochrome dark identity (`Void Black #080807`, `Soft Black #151412`, `Deep Charcoal #1D1B18`, `Dark Border #292521`, `Warm Ivory #F0E4D5`, `Warm Grey #A79B8D`, `Muted Grey #68615A`, `Pale Champagne #DCC4A5`) paired with bundled **Jost** typography and **SF Arabic** script support.
- Flat 2D geometric UI without glassmorphism, neumorphism, shadows, or colorful gradients, following **Everything rests. Music moves.**

## Capabilities

- **Home (Main Player)**: MOTE orbital emblem/album artwork with 350ms crossfade and horizontal skip gestures, track title/artist display, subtle 5-bar Warm Ivory visualizer during playback, smooth continuous progress scrubbing (`m:ss` / `-m:ss`), Shuffle, Previous, 200ms morphing Play/Pause button, and Repeat controls.
- **Library**: Flat 2×2 hub (`songs`, `albums`, `artists`, `playlists`) with `recently played` compact list, compact section lists, sorting, and user playlist management.
- **Search**: Fast local search across songs, albums, artists, and playlists.
- **Mini Player**: Persistent bar above bottom navigation on Library and Search with a 450ms shared-element transition to Home.
- **Android Media3 Service & Widgets**: Background playback, lock-screen and notification controls, audio-focus handling, 5-band equalizer, sleep timer, MediaStore + SAF folder scanning, tag editing, JSON backup/restore, and compact/wide home-screen widgets.

## Technology stack

| Layer | Responsibility |
|---|---|
| Svelte 5 / TypeScript | 3-tab UI, motion system, Mini-to-Full transitions, browser `<audio>` preview |
| Tauri v2 | WebView/native bridge and Android shell |
| Rust / SQLite (`mote_lib`) | Local library indexing, search, history, playlists, preferences, backups (schema v13) |
| Kotlin / AndroidX Media3 | Foreground playback service, MediaSession, equalizer, MediaStore/SAF scanning, widgets |

## Repository guide

- [Design System](DESIGN_SYSTEM.md) — color palette, typography, flat 2D geometry, and motion identity
- [Architecture](ARCHITECTURE.md) — system boundaries, data ownership, and native bridge
- [Android Setup](ANDROID_SETUP.md) — Windows/Android prerequisites, builds, and release signing
- [Changelog](CHANGELOG.md) — version history

## Development & Verification

```powershell
npm install
npm run dev       # Browser preview at http://localhost:1420/
npm run build     # svelte-check + Vite production bundle
node --test tests/*.test.cjs
cargo test --manifest-path src-tauri/Cargo.toml
```

See [Android Setup](ANDROID_SETUP.md) for APK/AAB build commands.

## License

Application source is licensed under [MIT](LICENSE).

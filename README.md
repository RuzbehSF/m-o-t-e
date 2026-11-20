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

### Android builds and output files

All commands below run from the project root in PowerShell. `npm run dev` is only a browser preview and does not create an APK. Release builds use the signing key configured by [scripts/tauri.mjs](scripts/tauri.mjs) (see [Android Setup](ANDROID_SETUP.md)).

| What you need | Command | Output |
| --- | --- | --- |
| Browser preview on this computer | `npm run dev` | No package file. Open `http://localhost:1420/`. |
| Build only the production web frontend | `npm run build` | Static frontend files in `dist/` (not an installable app). |
| Run the Android app on a connected device or emulator | `npm run tauri android dev` | Installs/runs the development app (not a release APK). |
| Debug APK for an ARM64 phone | `npm run tauri android build -- --debug --apk --target aarch64` | `src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk` |
| One signed release APK containing all supported Android architectures | `npm run tauri android build -- --apk` | `src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk` |
| Signed ARM64-only release APK | `npm run tauri android build -- --apk --split-per-abi --target aarch64` | `src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release.apk` |
| Separate signed release APKs for all supported architectures | `npm run tauri android build -- --apk --split-per-abi` | `outputs/apk/arm64/release/app-arm64-release.apk`, `outputs/apk/arm/release/app-arm-release.apk`, `outputs/apk/x86_64/release/app-x86_64-release.apk`, `outputs/apk/x86/release/app-x86-release.apk` (all under `src-tauri/gen/android/app/build/`) |
| Android App Bundle for Google Play (universal) | `npm run tauri android build -- --aab` | `src-tauri/gen/android/app/build/outputs/bundle/universalRelease/app-universal-release.aab` |
| Android App Bundle (ARM64 split) | `npm run tauri android build -- --aab --split-per-abi --target aarch64` | `src-tauri/gen/android/app/build/outputs/bundle/arm64Release/app-arm64-release.aab` |

## License

Application source is licensed under [MIT](LICENSE).

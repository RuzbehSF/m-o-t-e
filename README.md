# MOTE

**Sound, without noise.**

MOTE (`app.mote.player`) is a minimal, quiet, offline-first Android music player built with Tauri v2, Svelte 5, Rust, SQLite, Kotlin, and AndroidX Media3. It focuses strictly on browsing, searching, and listening to the music already stored on your device.

## Version

- **Version**: `1.0.0` (Android `versionCode` `1000000`)
- **Application ID**: `app.mote.player`

## Product philosophy

- Offline-first personal music player: no social feeds, no online streaming or discovery shelves, no online lyrics lookup, and no cloud tracking.
- Strictly three bottom navigation tabs: **Home** (calm music dashboard), **Library** (opens directly to Songs sorted by Recently added), and **Search**, plus a separate full-screen **Now Playing** destination.
- Fixed warm monochrome dark identity (`Void Black #080807`, `Soft Black #151412`, `Deep Charcoal #1D1B18`, `Dark Border #292521`, `Warm Ivory #F0E4D5`, `Warm Grey #A79B8D`, `Muted Grey #68615A`, `Pale Champagne #DCC4A5`) paired with bundled **Jost** typography and **SF Arabic** script support.
- Flat 2D geometric UI without glassmorphism, neumorphism, shadows, or colorful gradients, following **Everything rests. Music moves.**

## Capabilities

- **Home (Dashboard)**: Always opens on Home at launch with the MOTE orbital logo, time-based greeting (`good morning`, `good afternoon`, `good evening`), a single featured **Continue listening** card, up to 5 **Recently played** tracks, and a **Recently added** albums strip.
- **Library**: Opens directly to **Songs** (sorted by **Recently added** by default, with `Recently played`, `Title`, and `Artist` sorting), **Albums** (two-column square artwork grid), **Artists**, and **Playlists**.
- **Search**: Fast local search across songs, albums, and artists with `All`, `Songs`, `Albums`, and `Artists` filters.
- **Mini Player & Now Playing**: Persistent Mini Player across Home, Library, and Search whenever a track is loaded, expanding via a 450ms shared-element transition into the separate full-screen **Now Playing** destination (album artwork with 350ms crossfade or 22s orbital listening motion, track title/artist + favorite heart, progress scrubbing, Shuffle/Previous/200ms morphing Play-Pause/Next/Repeat, and queue sheet).
- **One-Time Initial Scan & Automatic Storage Sync**: Users run **Scan all music** once during onboarding; thereafter the scan button is hidden and MOTE automatically detects new audio files added to device storage as **Recently added**.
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

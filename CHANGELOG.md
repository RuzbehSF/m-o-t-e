# Changelog

All notable changes to **MOTE** (`app.mote.player`) are documented here.

## [1.0.0] - 2026-11-20

### Added
- **MOTE Brand & Visual Identity**: Void Black (`#080807`), Soft Black (`#151412`), Deep Charcoal (`#1D1B18`), Dark Border (`#292521`), Warm Ivory (`#F0E4D5`), Warm Grey (`#A79B8D`), Muted Grey (`#68615A`), and Pale Champagne (`#DCC4A5`) fixed dark palette with strict Flat 2D geometry (`12px–16px` radii, zero shadows/blurs/gradients).
- **Typography**: Bundled variable **Jost** (`300`, `400`, `500`) paired with **SF Arabic** fallback and `dir="auto"` script handling.
- **3-Tab Minimal Structure**:
  - **Home**: Main player screen with artwork crossfade (`350ms`), horizontal swipe skip, smooth progress scrubber (`m:ss` / `-m:ss`), Shuffle, Previous, circular Ivory Play/Pause, and Repeat.
  - **Library**: Flat 2×2 hub (`songs`, `albums`, `artists`, `playlists`) + `recently played` tracks, drilling into compact sorted sections with a sliding indicator.
  - **Search**: Fast offline local search across songs, albums, artists, and playlists.
  - **Mini Player**: Persistent bar above navigation on Library and Search with a `450ms` shared-element expansion to Home.
- **MOTE Motion & Animation Identity (*Everything rests. Music moves.*)**: `900ms` orbital logo reveal, slow `22s` listening orbit on Home (settling smoothly to rest when paused), `200ms` Play/Pause SVG path morph, minimal 5-bar Warm Ivory visualizer tied to active playback, `220ms` sliding navbar/category indicators, and automatic pause/disable when hidden or under Reduced Motion.
- **Offline Utilities & Android Media3**: Background service, notification & lock-screen controls, 5-band Equalizer, sleep timer, MediaStore + SAF folder scanning, tag editor, local JSON backup/restore, and flat dark 2×2 / 4×2 home-screen widgets under `app.mote.player`.

### Removed
- Removed all Flow, discovery shelves, smart playlists, mood tagging, listening calendar, PCM waveform analysis, online lyrics lookup, and light-theme code paths.

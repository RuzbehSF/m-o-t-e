# MOTE — Visual & Motion Design System (v1.0.0)

**Brand:** `MOTE` (`m o t e`)  
**Tagline:** *Sound, without noise.*  
**Visual Style:** Flat 2D / Geometric  
**Motion Law:** *Everything rests. Music moves.*  
**Brand & Logo Guide:** See [VISUAL_IDENTITY.md](VISUAL_IDENTITY.md).

## 1. Color Palette

All tokens live in `src/styles/tokens.css` (and `src-tauri/gen/android/app/src/main/res/values/colors.xml` for native widgets and splash surfaces):

| Role | Token | HEX |
|---|---|---|
| Primary background | `--mote-bg` | `#080807` |
| Surfaces & cards | `--mote-surface` | `#151412` |
| Secondary surfaces | `--mote-surface-secondary` | `#1D1B18` |
| Borders & hairline dividers | `--mote-border` | `#292521` |
| Primary text & main interactive controls | `--mote-text-primary` | `#F0E4D5` |
| Secondary text & inactive icons | `--mote-text-secondary` | `#A79B8D` |
| Disabled text & resting nav icons | `--mote-text-disabled` | `#68615A` |
| Subtle accent (active details, underlines) | `--mote-accent` | `#DCC4A5` |

Warm Ivory (`#F0E4D5`) drives primary interaction (central Play/Pause button, active icons, focus borders). Pale Champagne (`#DCC4A5`) is reserved strictly for small details (active tab underline, active track highlight, subtle status dots).

## 2. Typography

- **Primary typeface:** Bundled variable **Jost** (`public/fonts/jost-latin.woff2`, `jost-latin-ext.woff2`), weights `300`, `400`, `500`.
- **RTL / Arabic & Persian script:** Bundled **SF Arabic** (`public/fonts/sf-arabic.woff`), keeping automatic direction (`dir="auto"`) on track, artist, album, and playlist names.
- **Scale:**
  - Wordmark (`mote`): Jost Light `300`, `letter-spacing: 0.28em`, lowercase.
  - Screen headings (`library`, `search`, `good evening`): Jost Light `300`, `letter-spacing: 0.14em`.
  - Body / rows: Jost Regular / Medium `400` / `500`.
  - Durations & seek timestamps: `font-variant-numeric: tabular-nums`.

## 3. Flat 2D Geometry

- Zero `box-shadow`, zero `backdrop-filter`, zero `blur`/`drop-shadow` filters, zero color gradients, and zero 3D transforms.
- Corner radii stay within `12px–16px` (`--mote-radius-sm: 12px`, `--mote-radius: 14px`, `--mote-radius-lg: 16px`), with `50%` reserved strictly for circular buttons (`68px` central Play/Pause, `38px` Mini Player Play/Pause, circular icon buttons, artist avatars).
- Page gutters use `24px` (`20px` below `380px` viewport width). Hairline dividers use `1px solid #292521`.
- Bottom Navigation contains strictly **3 tabs**: `Home`, `Library`, `Search`.

## 4. Motion & Animation Identity

Motion tokens in `src/styles/tokens.css` and `src/lib/motion.ts`:

| Interaction | Token | Duration | Easing |
|---|---|---|---|
| Tap feedback (`scale(0.96)`) | `--mote-duration-tap` | `120ms` | `cubic-bezier(0, 0, 0, 1)` |
| Play/Pause icon morph | `--mote-duration-icon` | `200ms` | `cubic-bezier(0.4, 0, 0.2, 1)` |
| Bottom navbar & subtab indicator slide | `--mote-duration-nav` | `220ms` | `cubic-bezier(0.4, 0, 0.2, 1)` |
| Content crossfade & Library reveals | `--mote-duration-content` | `250ms` | `cubic-bezier(0, 0, 0, 1)` |
| Home screen entrance & sheets | `--mote-duration-screen` | `300ms` | `cubic-bezier(0.4, 0, 0.2, 1)` |
| Album artwork transition / crossfade | `--mote-duration-artwork` | `350ms` | `cubic-bezier(0.4, 0, 0.2, 1)` |
| Mini Player → Full Player expansion | `--mote-duration-player` | `450ms` | `cubic-bezier(0.2, 0, 0, 1)` |
| Cold-launch logo reveal | `--mote-duration-reveal` | `900ms` | `cubic-bezier(0, 0, 0, 1)` |

### Signature Motion Rules

- **Logo Reveal (`900ms`)**: The `m` arches stroke-draw, the central mote dot scales `0.6 -> 1`, and the `mote` wordmark fades in.
- **Listening Motion & Pause State**: On the full-screen **Now Playing** destination when playback is active and visible, the orbital arcs around the MOTE center rotate once every `22s`; pausing smoothly returns the arcs to `0deg` and freezes motion.
- **Mini Player → Full Now Playing (`450ms`)**: Coordinated FLIP shared-element transition moving artwork, metadata, and the Play/Pause control from the persistent Mini Player (visible across `Home`, `Library`, and `Search`) into the separate full-screen `Now Playing` destination.
- **Battery & Accessibility**: All `requestAnimationFrame` loops cancel immediately when paused, backgrounded (`visibilitychange`), off-screen, or when Reduced Motion is active.

# MOTE — Visual & Motion Design System (Quiet Sage + Mineral Liquid Glass)

**Brand:** `MOTE` (`m o t e`)  
**Tagline:** *Sound, without noise.*  
**Visual Style:** Quiet Sage + Neutral Mineral Liquid Glass  
**Motion Law:** *Everything rests. Music moves.*  
**Brand & Logo Guide:** See [VISUAL_IDENTITY.md](VISUAL_IDENTITY.md).

## 1. Color Palette (Quiet Sage)

All tokens live in `src/styles/tokens.css` and `src/styles/theme-light.css`:

| Role | Token | Dark HEX | Light HEX | Usage |
|---|---|---|---|---|
| Primary background | `--mote-bg` | `#0B0D0C` | `#F3F5F3` | Low-strain background canvas |
| Surfaces & cards | `--mote-surface` | `#151917` | `#E6EBE8` | Distinct surface containers |
| Secondary surfaces | `--mote-surface-secondary` | `#1D2320` | `#DCE4DF` | Hover / nested panels |
| Borders & dividers | `--mote-border` | `#242B27` | `#D2DBD5` | Hairlines & outlines |
| Primary text & active icons | `--mote-text-primary` | `#E5EBE7` | `#141816` | Headlines, primary labels |
| Secondary text | `--mote-text-secondary` | `#7E8C84` | `#5E6B64` | Subtitles, metadata |
| Disabled text | `--mote-text-disabled` | `#55625B` | `#8A968F` | Resting/disabled hints |
| Core brand identity | `--mote-brand` | `#4E856B` | `#4E856B` | Progress fills & large circular Play/Pause icon controls |
| Small highlight accent | `--mote-accent` | `#74B093` | `#34614B` | Active icons, highlights, and small text (`>= 6.4:1` contrast) |
| Filled text buttons | `--mote-btn-bg` / `--mote-btn-fg` | `#34614B` / `#F3F5F3` | `#34614B` / `#F3F5F3` | Solid green buttons with text labels (`6.48:1` WCAG AA+) |

## 2. Mineral Liquid Glass & Surface Hierarchy

- **Neutral Glass Body:** Glass containers, WebGL droplets (`BottomNavigation.svelte`, `LiquidThemeToggle.svelte`), popovers, and sheets keep a neutral crystal/mineral body without saturated cover-color extraction.
- **Controlled Sage Refraction:** Quiet Sage (`#86C7AA` / `#4E856B`) is applied subtly (`~6%–10%`) to active refraction rims, active toggle fills, and progress bars.
- **Home Feature Card:** Uses `#4E856B ← #284738 ← #111A15` with `#E5EBE7` text in Dark Mode, and `#DCE7E1 ← #C8DBD1` with `#141816` text in Light Mode.
- **Now Playing Atmosphere:** Fixed Quiet Sage ambient aura (`#4E856B` at `6%–10%` in Dark Mode, `4%–7%` in Light Mode) plus sage-silver ambient particles. Album artwork is never blurred into full-screen backgrounds or sampled for UI palette CSS variables.
- **Bottom Navigation:** Contains **3 tabs**: `Home`, `Library`, `Search`.

## 3. Motion & Pause Law (*Everything rests. Music moves.*)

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

- **Now Playing Pause State:** Both the ambient sage aura (`.now-playing-backdrop-fallback`) and sage-silver particles (`.np-particles-layer`) pause immediately when playback is paused or Reduced Motion is enabled.
- **Battery & Accessibility:** All `requestAnimationFrame` loops pause/cancel when paused, backgrounded (`visibilitychange`), off-screen, or when Reduced Motion is active.

# MOTE — Visual Identity

**Brand:** `MOTE` (`mote`)  
**Tagline:** *Sound, without noise.*  
**Motion Law:** *Everything rests. Music moves.*  
**Style:** Quiet Sage · Sculptural Liquid Glass · Mineral Minimalism

---

## 1. Brand Essence

MOTE is named for a quiet particle of light or dust — minimal, focused, and unhurried. The visual identity combines Quiet Sage botanical minimalism with translucent Mineral Liquid Glass so the interface stays calm behind the music.

---

## 2. The Logo Mark

### Concept & Assets
The MOTE mark is a sculptural translucent emerald-sage **`m`** paired with a floating glossy droplet above its right shoulder (`public/mote logo.png` master, normalized to `public/mote-logo.png`).

### Variants & Usage
- **UI & Wordmark Lockup**: Rendered via [src/lib/MoteLogo.svelte](src/lib/MoteLogo.svelte) (`/mote-logo.png`) across `HomeScreen`, `SearchScreen`, `SettingsScreen`, `PlaylistCover`, and `WelcomeDialog`, paired with the lowercase `mote` wordmark (`Jost Light 300`, `letter-spacing: 0.28em`).
- **Cold-Launch Splash**: Rendered in `#font-boot` inside [index.html](index.html) using preloaded `/mote-logo.png`.
- **App & Launcher Icons**: Quiet Sage dark canvas (`#0B0D0C` with soft sage glow) framing the mark in [public/app-icon.png](public/app-icon.png), [src-tauri/icon.png](src-tauri/icon.png), [Assets/Brand/App Icon.png](Assets/Brand/App%20Icon.png), `src-tauri/icons/`, and Android adaptive `mipmap-*` resources (transparent safe-zone foreground over `#0B0D0C`).
- **Android Home Screen Widgets**: Rendered via `drawable-nodpi/ic_widget_mote_mark.png`.

---

## 3. Color Palette (Quiet Sage)

All color tokens are defined in [src/styles/tokens.css](src/styles/tokens.css) and [src/styles/theme-light.css](src/styles/theme-light.css):

| Token | Dark HEX | Light HEX | Role |
|---|---|---|---|
| `--mote-bg` | `#0B0D0C` | `#F3F5F3` | Primary canvas & icon background |
| `--mote-surface` | `#151917` | `#E6EBE8` | Cards, sheets, and player surfaces |
| `--mote-surface-secondary` | `#1D2320` | `#DCE4DF` | Elevated/hovered rows and secondary controls |
| `--mote-border` | `#242B27` | `#D2DBD5` | Hairline dividers and outlines |
| `--mote-text-primary` | `#E5EBE7` | `#141816` | Primary text and active icons |
| `--mote-text-secondary` | `#7E8C84` | `#5E6B64` | Secondary metadata and inactive icons |
| `--mote-text-disabled` | `#55625B` | `#8A968F` | Disabled states and resting hints |
| `--mote-brand` | `#4E856B` | `#4E856B` | Progress fills & large circular Play/Pause controls |
| `--mote-accent` | `#74B093` | `#34614B` | Active highlights & small labels |
| `--mote-btn-bg` / `--mote-btn-fg` | `#34614B` / `#F3F5F3` | `#34614B` / `#F3F5F3` | Filled text buttons (`6.48:1` WCAG AA+) |

---

## 4. Typography

- **Primary Typeface**: Bundled **Jost** (`public/fonts/jost-latin.woff2`, `jost-latin-ext.woff2`) in weights `300` (Light), `400` (Regular), and `500` (Medium).
- **RTL / Arabic & Persian**: Bundled **SF Arabic** (`public/fonts/sf-arabic.woff`), paired with `dir="auto"` on user library metadata.
- **Typographic Roles**:
  - **Wordmark (`mote`)**: Jost `300`, lowercase, `letter-spacing: 0.28em`.
  - **Screen Headings**: Jost `300`, `letter-spacing: 0.14em`.
  - **Body & Track Lists**: Jost `400` / `500`.
  - **Timecodes & Durations**: `font-variant-numeric: tabular-nums`.

For implementation tokens and interaction timings, see [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md).

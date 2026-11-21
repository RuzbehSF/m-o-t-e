# MOTE — Visual Identity

**Brand:** `MOTE` (`mote`)  
**Tagline:** *Sound, without noise.*  
**Motion Law:** *Everything rests. Music moves.*  
**Style:** Flat 2D · Geometric · Warm Dark Minimalism

---

## 1. Brand Essence

MOTE is named for a quiet particle of light or dust — minimal, focused, and unhurried. The visual identity removes every visual distraction (no drop shadows, no gradients, no glass blur, no 3D depth) so the interface recedes behind the music.

---

## 2. The Logo Mark

### Concept & Symbolism
The MOTE mark is a lowercase **`m`** whose middle leg is missing — two continuous rounded arches (`#hills`) joined at a central cusp, with a single circular dot (`#mote`) resting at the foot in place of the center stroke: *"the stroke that fell out of the m, resting at the foot."*

### Geometry & Construction
In the canonical `256×256` SVG viewBox used by [src/lib/MoteLogo.svelte](src/lib/MoteLogo.svelte) and [index.html](index.html):

- **Arches (`#hills`)**:
  - Path: `M 28 190 V 116 A 50 50 0 0 1 128 116 A 50 50 0 0 1 228 116 V 190`
  - Stroke width: `24` (9.375% of the `256` box), `stroke-linecap: round`, `stroke-linejoin: round`, `fill: none`
  - Outer bounds: `x: 16..240` (`224` wide), `y: 54..202` (`148` tall), centered at `(128, 128)`.
- **Mote (`#mote`)**:
  - Circle: `cx="128" cy="176" r="26"`
  - Its bottom edge (`176 + 26 = 202`) sits flush with the rounded baseline of the outer legs (`190 + 12 = 202`).

### Colorways
- **Primary (Dark Mode)**:
  - Background: `#080807` (Void Black)
  - `#hills`: `#F0E4D5` (Warm Ivory)
  - `#mote`: `#DCC4A5` (Pale Champagne)
- **Inverse / Monochrome**:
  - Background: `#F0E4D5` (Warm Ivory)
  - Both `#hills` and `#mote`: `#080807` (Void Black)

### Variants
- **Hero / Brand Display**: Primary two-tone mark centered on `#080807` with generous breathing room (~58% mark-to-container width), exported in [Assets/Brand/Logo Dark Mode.png](Assets/Brand/Logo%20Dark%20Mode.png).
- **App Launcher (Rounded Square / Adaptive)**: Primary two-tone mark scaled to ~64% container width on `#080807`, used in [public/app-icon.png](public/app-icon.png), [src-tauri/icon.png](src-tauri/icon.png), [Assets/Brand/App Icon.png](Assets/Brand/App%20Icon.png), and `src-tauri/icons/`.
- **Circular Launcher**: Mark scaled to ~56% diameter on a `#080807` circle (for round launcher masks and Android `ic_launcher_round`).
- **UI & Small Sizes (`20px–64px`)**: Rendered inline via [MoteLogo.svelte](src/lib/MoteLogo.svelte) using `currentColor` (`--mote-text-primary`) for `#hills` and `var(--mote-accent, #DCC4A5)` for `#mote`, remaining crisp down to `20px`.
- **Wordmark Lockup**: Mark paired inline or stacked above the lowercase `mote` wordmark (`Jost Light 300`, `letter-spacing: 0.28em`, `#F0E4D5`).

---

## 3. Color Palette

All color tokens are defined in [src/styles/tokens.css](src/styles/tokens.css):

| Token | HEX | Role |
|---|---|---|
| `--mote-bg` | `#080807` | Void Black — primary canvas and icon background |
| `--mote-surface` | `#151412` | Soft Black — cards, sheets, and player surfaces |
| `--mote-surface-secondary` | `#1D1B18` | Deep Charcoal — elevated/hovered rows and secondary controls |
| `--mote-border` | `#292521` | Dark Border — `1px` hairline dividers and outlines |
| `--mote-text-primary` | `#F0E4D5` | Warm Ivory — primary text, active icons, `#hills` stroke, main controls |
| `--mote-text-secondary` | `#A79B8D` | Warm Grey — secondary metadata and inactive icons |
| `--mote-text-disabled` | `#68615A` | Muted Grey — disabled states and resting nav icons |
| `--mote-accent` | `#DCC4A5` | Pale Champagne — `#mote` dot, active tab underline, active track highlight |

---

## 4. Typography

- **Primary Typeface**: Bundled **Jost** (`public/fonts/jost-latin.woff2`, `jost-latin-ext.woff2`) in weights `300` (Light), `400` (Regular), and `500` (Medium).
- **RTL / Arabic & Persian**: Bundled **SF Arabic** (`public/fonts/sf-arabic.woff`), paired with `dir="auto"` on user library metadata.
- **Typographic Roles**:
  - **Wordmark (`mote`)**: Jost `300`, lowercase, `letter-spacing: 0.28em`.
  - **Screen Headings**: Jost `300`, `letter-spacing: 0.14em`.
  - **Body & Track Lists**: Jost `400` / `500`.
  - **Timecodes & Durations**: `font-variant-numeric: tabular-nums`.

---

## 5. Surface, Layout & Motion Rules

- **Flat 2D Discipline**: Zero `box-shadow`, zero `backdrop-filter`, zero `blur` or `drop-shadow` filters, zero gradients, and zero 3D transforms.
- **Corner Radii**: `12px–16px` (`--mote-radius-sm: 12px`, `--mote-radius: 14px`, `--mote-radius-lg: 16px`), with `50%` reserved strictly for circular buttons and artist avatars.
- **Logo Reveal (`900ms`)**: On cold launch (`#font-boot` in [index.html](index.html)) and welcome reveal (`<MoteLogo reveal />`), the `m` arches stroke-draw (`540ms`), the central mote scales in (`0.6 → 1`, `280ms` at `260ms` delay), and the `mote` wordmark fades in (`420ms` at `440ms` delay). All animations respect `prefers-reduced-motion: reduce`.

For implementation tokens and interaction timings, see [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md).

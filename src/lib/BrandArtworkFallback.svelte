<script lang="ts">
  let {
    variant = 'compact',
    seed = 'mote',
    playing = false,
    active = true,
    motionReduced = false,
  }: {
    variant?: 'hero' | 'compact';
    seed?: string | number;
    playing?: boolean;
    active?: boolean;
    motionReduced?: boolean;
  } = $props();

  const FALLBACK_PALETTES: [string, string, string][] = [
    ['var(--mote-brand, #4E856B)', 'var(--mote-accent, #74B093)', 'color-mix(in srgb, var(--mote-accent, #74B093) 76%, #FFFFFF)'],
    ['color-mix(in srgb, var(--mote-brand, #4E856B) 84%, #0C0C0D)', 'var(--mote-btn-top, #5D9B7E)', 'color-mix(in srgb, var(--mote-accent, #74B093) 86%, #FFFFFF)'],
    ['color-mix(in srgb, var(--mote-brand, #4E856B) 78%, #8A8E93)', 'color-mix(in srgb, var(--mote-accent, #74B093) 82%, #8A8E93)', 'color-mix(in srgb, var(--mote-accent, #74B093) 72%, #FFFFFF)'],
    ['var(--mote-btn-bg, #34614B)', 'var(--mote-brand, #4E856B)', 'var(--mote-accent, #74B093)'],
    ['color-mix(in srgb, var(--mote-brand, #4E856B) 82%, #8A8E93)', 'color-mix(in srgb, var(--mote-accent, #74B093) 86%, #EAEAEA)', 'color-mix(in srgb, var(--mote-accent, #74B093) 70%, #FFFFFF)'],
    ['color-mix(in srgb, var(--mote-btn-bg, #34614B) 90%, #0C0C0D)', 'var(--mote-brand, #4E856B)', 'color-mix(in srgb, var(--mote-accent, #74B093) 82%, #FFFFFF)'],
  ];

  const isHero = $derived(variant === 'hero');
  const seedHash = $derived.by(() => {
    const value = String(seed ?? 'mote');
    let hash = 2166136261;
    for (let i = 0; i < value.length; i++) {
      hash ^= value.charCodeAt(i);
      hash = Math.imul(hash, 16777619);
    }
    return hash >>> 0;
  });
  const palette = $derived(FALLBACK_PALETTES[seedHash % FALLBACK_PALETTES.length]);
  const gradSuffix = $derived(`${variant}-${seedHash.toString(36)}`);
  const isAnimating = $derived(isHero && playing && active && !motionReduced);
</script>

<span
  class="mote-artwork-fallback"
  class:hero={isHero}
  class:is-playing={isAnimating}
  style:--fb-c1={palette[0]}
  style:--fb-c2={palette[1]}
  style:--fb-c3={palette[2]}
  aria-hidden="true"
>
  {#if isHero}
    <svg class="mote-hero-emblem" viewBox="0 0 240 240" fill="none">
      <defs>
        <radialGradient id={`moteAura-${gradSuffix}`} cx="50%" cy="50%" r="50%">
          <stop offset="0%" stop-color={palette[0]} stop-opacity="0.28" />
          <stop offset="55%" stop-color={palette[1]} stop-opacity="0.12" />
          <stop offset="100%" stop-color={palette[2]} stop-opacity="0" />
        </radialGradient>
        <linearGradient id={`moteVinylSheen-${gradSuffix}`} x1="48" y1="42" x2="192" y2="198" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#1D1E21" />
          <stop offset="46%" stop-color="#0C0C0D" />
          <stop offset="100%" stop-color="#151618" />
        </linearGradient>
        <linearGradient id={`moteOrbitBack-${gradSuffix}`} x1="14" y1="120" x2="226" y2="120" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color={palette[0]} stop-opacity="0.52" />
          <stop offset="35%" stop-color={palette[1]} stop-opacity="0.18" />
          <stop offset="68%" stop-color={palette[1]} stop-opacity="0.22" />
          <stop offset="100%" stop-color={palette[2]} stop-opacity="0.65" />
        </linearGradient>
        <linearGradient id={`moteOrbitFront-${gradSuffix}`} x1="14" y1="120" x2="226" y2="120" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color={palette[0]} stop-opacity="0.78" />
          <stop offset="50%" stop-color="#FFFFFF" stop-opacity="0.96" />
          <stop offset="100%" stop-color={palette[1]} stop-opacity="0.88" />
        </linearGradient>
        <radialGradient id={`motePlanetGlow-${gradSuffix}`} cx="50%" cy="50%" r="50%">
          <stop offset="0%" stop-color={palette[2]} stop-opacity="0.65" />
          <stop offset="55%" stop-color={palette[1]} stop-opacity="0.22" />
          <stop offset="100%" stop-color={palette[0]} stop-opacity="0" />
        </radialGradient>
      </defs>

      <!-- Soft generative nebula aura behind the vinyl disc -->
      <circle cx="120" cy="120" r="102" fill={`url(#moteAura-${gradSuffix})`} />

      <!-- Subtle 4-point celestial stars (top-right & bottom-left) -->
      <g class="mote-star" transform="translate(184 44)">
        <path d="M 0 -7.5 Q 0 0 7.5 0 Q 0 0 0 7.5 Q 0 0 -7.5 0 Q 0 0 0 -7.5 Z" fill={palette[1]} fill-opacity="0.88" />
        <circle cx="0" cy="0" r="1.2" fill="#FFFFFF" />
      </g>
      <g class="mote-star" transform="translate(56 202) scale(0.82)">
        <path d="M 0 -7.5 Q 0 0 7.5 0 Q 0 0 0 7.5 Q 0 0 -7.5 0 Q 0 0 0 -7.5 Z" fill={palette[0]} fill-opacity="0.78" />
        <circle cx="0" cy="0" r="1.2" fill="#FFFFFF" />
      </g>

      <!-- Fixed tilted Saturn ring (back half) -->
      <g transform="rotate(-26 120 120)">
        <path
          d="M 14 120 A 106 25 0 0 1 226 120"
          stroke={`url(#moteOrbitBack-${gradSuffix})`}
          stroke-width="1.35"
          stroke-linecap="round"
        />
      </g>

      <!-- Central Dark Vinyl Record Disc (rotates via CSS compositor when playing) -->
      <g class="mote-vinyl-disc">
        <circle cx="120" cy="120" r="66" fill={`url(#moteVinylSheen-${gradSuffix})`} stroke={palette[0]} stroke-opacity="0.24" stroke-width="1" />
        <circle cx="120" cy="120" r="54" stroke="#232838" stroke-width="0.65" stroke-opacity="0.65" />
        <circle cx="120" cy="120" r="42" stroke="#232838" stroke-width="0.65" stroke-opacity="0.55" />
        <circle cx="120" cy="120" r="30" stroke="#232838" stroke-width="0.65" stroke-opacity="0.5" />
        <!-- Subtle highlight notch so rotation is visible -->
        <path d="M 120 62 A 58 58 0 0 1 162 80" stroke={palette[1]} stroke-opacity="0.28" stroke-width="1.2" stroke-linecap="round" />

        <!-- Center Vinyl Label & Spindle Hole -->
        <circle cx="120" cy="120" r="17" fill={palette[0]} fill-opacity="0.22" />
        <circle cx="120" cy="120" r="14.5" fill="#EAEAEA" />
        <circle cx="120" cy="120" r="2.3" fill="#0C0C0D" />
      </g>

      <!-- Fixed tilted Saturn ring (front half) + planet dot -->
      <g transform="rotate(-26 120 120)">
        <path
          d="M 226 120 A 106 25 0 0 1 14 120"
          stroke={`url(#moteOrbitFront-${gradSuffix})`}
          stroke-width="1.75"
          stroke-linecap="round"
        />
        <circle cx="204.37" cy="135.13" r="11.5" fill={`url(#motePlanetGlow-${gradSuffix})`} />
        <circle cx="204.37" cy="135.13" r="4.12" fill={palette[2]} />
      </g>
    </svg>
  {:else}
    <svg
      class="mote-compact-mark"
      viewBox="0 0 100 100"
      fill="none"
    >
      <!-- Back orbital arc -->
      <g transform="rotate(-26 50 50)">
        <path
          d="M 7 50 A 43 11 0 0 1 93 50"
          stroke={palette[1]}
          stroke-opacity="0.42"
          stroke-width="2"
          stroke-linecap="round"
        />
      </g>
      <!-- Central vinyl disc & crisp ivory label -->
      <circle cx="50" cy="50" r="27" fill="var(--mote-surface, #151618)" stroke={palette[0]} stroke-opacity="0.38" stroke-width="1.4" />
      <circle cx="50" cy="50" r="7" fill="#EAEAEA" />
      <circle cx="50" cy="50" r="1.4" fill="#0C0C0D" />
      <!-- Front orbital arc & satellite dot -->
      <g transform="rotate(-26 50 50)">
        <path
          d="M 93 50 A 43 11 0 0 1 7 50"
          stroke={palette[0]}
          stroke-opacity="0.92"
          stroke-width="2.2"
          stroke-linecap="round"
        />
        <circle cx="75.5" cy="58.85" r="2.8" fill={palette[2]} />
      </g>
    </svg>
  {/if}
</span>

<style>
  .mote-artwork-fallback {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background:
      radial-gradient(circle at 28% 24%, color-mix(in srgb, var(--fb-c1, #4E856B) 22%, transparent), transparent 65%),
      radial-gradient(circle at 76% 78%, color-mix(in srgb, var(--fb-c2, #74B093) 16%, transparent), transparent 65%),
      var(--mote-bg, #0C0C0D);
    color: var(--mote-text-secondary);
  }
  .mote-artwork-fallback.hero {
    background: transparent;
  }
  .mote-hero-emblem {
    width: 94%;
    height: 94%;
    display: block;
  }
  .mote-vinyl-disc {
    transform-origin: 120px 120px;
    animation: moteVinylSpin 14s linear infinite;
    animation-play-state: paused;
  }
  .mote-artwork-fallback.is-playing .mote-vinyl-disc {
    animation-play-state: running;
  }
  @keyframes moteVinylSpin {
    from { transform: rotate(0deg); }
    to { transform: rotate(360deg); }
  }
  .mote-compact-mark {
    width: 82%;
    height: 82%;
    display: block;
  }
</style>

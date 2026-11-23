<script lang="ts">
  import { onDestroy } from 'svelte';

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
    ['#3B82F6', '#38BDF8', '#818CF8'],
    ['#A855F7', '#EC4899', '#F43F5E'],
    ['#10B981', '#14B8A6', '#38BDF8'],
    ['#F59E0B', '#F97316', '#EF4444'],
    ['#6366F1', '#A855F7', '#38BDF8'],
    ['#F43F5E', '#FB923C', '#FACC15'],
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

  // Rotation angle (degrees) for the MOTE orbital arcs on Hero emblem:
  // "Everything rests. Music moves." -> 1 revolution every 22s when playing & visible.
  let orbitAngle = $state(0);
  let frameId = 0;
  let settleFrameId = 0;
  let prevSpinAt = 0;

  function stopAnimations() {
    if (frameId) { cancelAnimationFrame(frameId); frameId = 0; }
    if (settleFrameId) { cancelAnimationFrame(settleFrameId); settleFrameId = 0; }
    prevSpinAt = 0;
  }

  function startListeningOrbit() {
    if (settleFrameId) { cancelAnimationFrame(settleFrameId); settleFrameId = 0; }
    if (frameId) return;
    prevSpinAt = performance.now();
    const step = (now: number) => {
      const dt = Math.min(80, Math.max(0, now - prevSpinAt));
      prevSpinAt = now;
      orbitAngle = (orbitAngle + (dt * 360) / 9_000) % 360;
      frameId = requestAnimationFrame(step);
    };
    frameId = requestAnimationFrame(step);
  }

  function settleToRest() {
    if (frameId) { cancelAnimationFrame(frameId); frameId = 0; }
    prevSpinAt = 0;
    if (orbitAngle === 0 || motionReduced) {
      orbitAngle = 0;
      return;
    }
    if (settleFrameId) return;
    const startAngle = orbitAngle;
    const targetAngle = startAngle > 180 ? 360 : 0;
    const startTime = performance.now();
    const duration = 450;
    const step = (now: number) => {
      const elapsed = now - startTime;
      const t = Math.min(1, elapsed / duration);
      // Smooth cubic-bezier(0.2, 0, 0, 1) ease-out approximation: 1 - (1 - t)^3
      const eased = 1 - Math.pow(1 - t, 3);
      orbitAngle = (startAngle + (targetAngle - startAngle) * eased) % 360;
      if (t < 1) {
        settleFrameId = requestAnimationFrame(step);
      } else {
        orbitAngle = 0;
        settleFrameId = 0;
      }
    };
    settleFrameId = requestAnimationFrame(step);
  }

  $effect(() => {
    const shouldSpin = isHero && playing && active && !motionReduced;
    if (!isHero) {
      stopAnimations();
      return;
    }
    if (shouldSpin && !document.hidden) {
      startListeningOrbit();
    } else if (!active || motionReduced || document.hidden) {
      stopAnimations();
      orbitAngle = 0;
    } else {
      settleToRest();
    }
  });

  onDestroy(stopAnimations);
</script>

<span
  class="mote-artwork-fallback"
  class:hero={isHero}
  style:--fb-c1={palette[0]}
  style:--fb-c2={palette[1]}
  style:--fb-c3={palette[2]}
  aria-hidden="true"
>
  {#if isHero}
    {@const theta = 0.65 + (orbitAngle * Math.PI) / 180}
    {@const sinTheta = Math.sin(theta)}
    {@const planetX = (120 + 106 * Math.cos(theta)).toFixed(2)}
    {@const planetY = (120 + 25 * sinTheta).toFixed(2)}
    {@const planetInFront = sinTheta >= 0}
    {@const planetRadius = (3.7 + 0.7 * sinTheta).toFixed(2)}
    {@const planetOpacity = (0.72 + 0.28 * sinTheta).toFixed(2)}
    <svg class="mote-hero-emblem" viewBox="0 0 240 240" fill="none">
      <defs>
        <radialGradient id={`moteAura-${gradSuffix}`} cx="50%" cy="50%" r="50%">
          <stop offset="0%" stop-color={palette[0]} stop-opacity="0.28" />
          <stop offset="55%" stop-color={palette[1]} stop-opacity="0.12" />
          <stop offset="100%" stop-color={palette[2]} stop-opacity="0" />
        </radialGradient>
        <linearGradient id={`moteVinylSheen-${gradSuffix}`} x1="48" y1="42" x2="192" y2="198" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#1A2030" />
          <stop offset="46%" stop-color="#0E111A" />
          <stop offset="100%" stop-color="#151926" />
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

      <!-- Fixed tilted Saturn ring (back half) + planet dot when orbiting behind the vinyl disc -->
      <g transform="rotate(-26 120 120)">
        <path
          d="M 14 120 A 106 25 0 0 1 226 120"
          stroke={`url(#moteOrbitBack-${gradSuffix})`}
          stroke-width="1.35"
          stroke-linecap="round"
        />
        {#if !planetInFront}
          <circle cx={planetX} cy={planetY} r="10" fill={`url(#motePlanetGlow-${gradSuffix})`} opacity={planetOpacity} />
          <circle cx={planetX} cy={planetY} r={planetRadius} fill={palette[2]} opacity={planetOpacity} />
        {/if}
      </g>

      <!-- Fixed Central Dark Vinyl Record Disc -->
      <circle cx="120" cy="120" r="66" fill={`url(#moteVinylSheen-${gradSuffix})`} stroke={palette[0]} stroke-opacity="0.24" stroke-width="1" />
      <circle cx="120" cy="120" r="54" stroke="#232838" stroke-width="0.65" stroke-opacity="0.65" />
      <circle cx="120" cy="120" r="42" stroke="#232838" stroke-width="0.65" stroke-opacity="0.55" />
      <circle cx="120" cy="120" r="30" stroke="#232838" stroke-width="0.65" stroke-opacity="0.5" />

      <!-- Center Vinyl Label & Spindle Hole -->
      <circle cx="120" cy="120" r="17" fill={palette[0]} fill-opacity="0.22" />
      <circle cx="120" cy="120" r="14.5" fill="#FFFFFF" />
      <circle cx="120" cy="120" r="2.3" fill="#06070A" />

      <!-- Fixed tilted Saturn ring (front half) + planet dot when orbiting in front of the vinyl disc -->
      <g transform="rotate(-26 120 120)">
        <path
          d="M 226 120 A 106 25 0 0 1 14 120"
          stroke={`url(#moteOrbitFront-${gradSuffix})`}
          stroke-width="1.75"
          stroke-linecap="round"
        />
        {#if planetInFront}
          <circle cx={planetX} cy={planetY} r="11.5" fill={`url(#motePlanetGlow-${gradSuffix})`} />
          <circle cx={planetX} cy={planetY} r={planetRadius} fill={palette[2]} />
        {/if}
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
      <!-- Central vinyl disc & crisp white label -->
      <circle cx="50" cy="50" r="27" fill="#121622" stroke={palette[0]} stroke-opacity="0.38" stroke-width="1.4" />
      <circle cx="50" cy="50" r="7" fill="#FFFFFF" />
      <circle cx="50" cy="50" r="1.4" fill="#06070A" />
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
      radial-gradient(circle at 28% 24%, color-mix(in srgb, var(--fb-c1, #3B82F6) 24%, transparent), transparent 65%),
      radial-gradient(circle at 76% 78%, color-mix(in srgb, var(--fb-c2, #38BDF8) 18%, transparent), transparent 65%),
      #0B0D14;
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
  .mote-compact-mark {
    width: 82%;
    height: 82%;
    display: block;
  }
</style>

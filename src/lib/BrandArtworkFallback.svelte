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

  const isHero = $derived(variant === 'hero');
  const ringOffset = $derived.by(() => {
    const value = String(seed ?? 'mote');
    let hash = 2166136261;
    for (let i = 0; i < value.length; i++) {
      hash ^= value.charCodeAt(i);
      hash = Math.imul(hash, 16777619);
    }
    return ((hash >>> 0) % 4) * 90;
  });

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
        <linearGradient id="moteVinylSheen" x1="48" y1="42" x2="192" y2="198" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#23211E" />
          <stop offset="46%" stop-color="#141311" />
          <stop offset="100%" stop-color="#1D1B18" />
        </linearGradient>
        <linearGradient id="moteOrbitBack" x1="14" y1="120" x2="226" y2="120" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#EFE5D6" stop-opacity="0.48" />
          <stop offset="35%" stop-color="#EFE5D6" stop-opacity="0.12" />
          <stop offset="68%" stop-color="#EFE5D6" stop-opacity="0.14" />
          <stop offset="100%" stop-color="#EFE5D6" stop-opacity="0.62" />
        </linearGradient>
        <linearGradient id="moteOrbitFront" x1="14" y1="120" x2="226" y2="120" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#EFE5D6" stop-opacity="0.65" />
          <stop offset="50%" stop-color="#F5ECE0" stop-opacity="0.96" />
          <stop offset="100%" stop-color="#EFE5D6" stop-opacity="0.78" />
        </linearGradient>
        <radialGradient id="motePlanetGlow" cx="50%" cy="50%" r="50%">
          <stop offset="0%" stop-color="#F5ECE0" stop-opacity="0.46" />
          <stop offset="55%" stop-color="#E6DCCF" stop-opacity="0.14" />
          <stop offset="100%" stop-color="#E6DCCF" stop-opacity="0" />
        </radialGradient>
      </defs>

      <!-- Subtle 4-point celestial stars (top-right & bottom-left) -->
      <g class="mote-star" transform="translate(184 44)">
        <path d="M 0 -7.5 Q 0 0 7.5 0 Q 0 0 0 7.5 Q 0 0 -7.5 0 Q 0 0 0 -7.5 Z" fill="#EFE5D6" fill-opacity="0.82" />
        <circle cx="0" cy="0" r="1.2" fill="#FFFDF9" />
      </g>
      <g class="mote-star" transform="translate(56 202) scale(0.82)">
        <path d="M 0 -7.5 Q 0 0 7.5 0 Q 0 0 0 7.5 Q 0 0 -7.5 0 Q 0 0 0 -7.5 Z" fill="#EFE5D6" fill-opacity="0.72" />
        <circle cx="0" cy="0" r="1.2" fill="#FFFDF9" />
      </g>

      <!-- Fixed tilted Saturn ring (back half) + planet dot when orbiting behind the vinyl disc -->
      <g transform="rotate(-26 120 120)">
        <path
          d="M 14 120 A 106 25 0 0 1 226 120"
          stroke="url(#moteOrbitBack)"
          stroke-width="1.25"
          stroke-linecap="round"
        />
        {#if !planetInFront}
          <circle cx={planetX} cy={planetY} r="10" fill="url(#motePlanetGlow)" opacity={planetOpacity} />
          <circle cx={planetX} cy={planetY} r={planetRadius} fill="#F3E9DC" opacity={planetOpacity} />
        {/if}
      </g>

      <!-- Fixed Central Dark Vinyl Record Disc -->
      <circle cx="120" cy="120" r="66" fill="url(#moteVinylSheen)" stroke="#24221F" stroke-width="0.9" />
      <circle cx="120" cy="120" r="54" stroke="#22201D" stroke-width="0.65" stroke-opacity="0.65" />
      <circle cx="120" cy="120" r="42" stroke="#22201D" stroke-width="0.65" stroke-opacity="0.55" />
      <circle cx="120" cy="120" r="30" stroke="#24221E" stroke-width="0.65" stroke-opacity="0.5" />

      <!-- Warm Ivory Center Vinyl Label & Spindle Hole -->
      <circle cx="120" cy="120" r="15.5" fill="#EDE3D5" />
      <circle cx="120" cy="120" r="2.3" fill="#080808" />

      <!-- Fixed tilted Saturn ring (front half) + planet dot when orbiting in front of the vinyl disc -->
      <g transform="rotate(-26 120 120)">
        <path
          d="M 226 120 A 106 25 0 0 1 14 120"
          stroke="url(#moteOrbitFront)"
          stroke-width="1.65"
          stroke-linecap="round"
        />
        {#if planetInFront}
          <circle cx={planetX} cy={planetY} r="11.5" fill="url(#motePlanetGlow)" />
          <circle cx={planetX} cy={planetY} r={planetRadius} fill="#F3E9DC" />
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
          stroke="currentColor"
          stroke-opacity="0.32"
          stroke-width="2"
          stroke-linecap="round"
        />
      </g>
      <!-- Central vinyl disc & warm ivory label -->
      <circle cx="50" cy="50" r="27" fill="#171614" stroke="currentColor" stroke-opacity="0.28" stroke-width="1.4" />
      <circle cx="50" cy="50" r="7" fill="#EDE3D5" />
      <circle cx="50" cy="50" r="1.4" fill="#080808" />
      <!-- Front orbital arc & satellite dot -->
      <g transform="rotate(-26 50 50)">
        <path
          d="M 93 50 A 43 11 0 0 1 7 50"
          stroke="#EDE3D5"
          stroke-opacity="0.88"
          stroke-width="2.2"
          stroke-linecap="round"
        />
        <circle cx="75.5" cy="58.85" r="2.6" fill="#F3E9DC" />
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
    background: #0B0B0A;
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

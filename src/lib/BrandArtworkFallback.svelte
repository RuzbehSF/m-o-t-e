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
      orbitAngle = (orbitAngle + (dt * 360) / 22_000) % 360;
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
    <svg class="mote-hero-emblem" viewBox="0 0 240 240" fill="none">
      <!-- Subtle static resting vinyl ring -->
      <circle cx="120" cy="120" r="64" fill="#151412" stroke="#292521" stroke-width="1" />
      <circle cx="120" cy="120" r="22" stroke="#292521" stroke-width="1" />

      <!-- MOTE orbital arcs (slowly rotate during playback, settle back on pause) -->
      <g transform={`rotate(${orbitAngle.toFixed(2)} 120 120)`}>
        <path
          d="M 27.6 140.4 A 94 94 0 0 1 140.4 27.6"
          stroke="#F0E4D5"
          stroke-opacity="0.72"
          stroke-width="2.2"
          stroke-linecap="round"
        />
        <path
          d="M 212.4 99.6 A 94 94 0 0 1 99.6 212.4"
          stroke="#F0E4D5"
          stroke-opacity="0.72"
          stroke-width="2.2"
          stroke-linecap="round"
        />
        <circle cx="140.4" cy="27.6" r="3" fill="#DCC4A5" />
      </g>

      <!-- Central MOTE ivory dot + void center -->
      <circle cx="120" cy="120" r="14" fill="#F0E4D5" />
      <circle cx="120" cy="120" r="3.5" fill="#080807" />
    </svg>
  {:else}
    <svg
      class="mote-compact-mark"
      viewBox="0 0 100 100"
      fill="none"
      style:transform={`rotate(${ringOffset}deg)`}
    >
      <circle cx="50" cy="50" r="7.5" fill="currentColor" />
      <path
        d="M 16.74 57.07 A 34 34 0 0 1 57.07 16.74"
        stroke="currentColor"
        stroke-width="3.6"
        stroke-linecap="round"
      />
      <path
        d="M 83.26 42.93 A 34 34 0 0 1 42.93 83.26"
        stroke="currentColor"
        stroke-width="3.6"
        stroke-linecap="round"
      />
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
    background: var(--mote-surface-secondary);
    color: var(--mote-text-secondary);
  }
  .mote-artwork-fallback.hero {
    background: var(--mote-bg);
  }
  .mote-hero-emblem {
    width: 92%;
    height: 92%;
    display: block;
  }
  .mote-compact-mark {
    width: 52%;
    height: 52%;
    display: block;
    opacity: 0.65;
  }
</style>

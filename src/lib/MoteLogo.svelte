<script lang="ts">
  let {
    size = 24,
    showWordmark = false,
    wordmarkSize = 15,
    wordmarkBelow = false,
    reveal = false,
  }: {
    size?: number;
    showWordmark?: boolean;
    wordmarkSize?: number;
    wordmarkBelow?: boolean;
    reveal?: boolean;
  } = $props();

  const uid = $props.id();
  const gradId = $derived(`moteWaveGrad-${uid}`);
  const waveOffsets = [0, 13.9, 27.8, 41.7] as const;
  const markWidth = $derived(Math.round(size * 1.55));
  const strokeW = $derived(size < 28 ? 4.8 : size < 48 ? 4.0 : 3.5);
</script>

<span class="mote-logo" class:stacked={wordmarkBelow} class:reveal>
  <svg
    class="logo-mark"
    width={markWidth}
    height={size}
    viewBox="12 56 232 144"
    fill="none"
    aria-hidden="true"
  >
    <defs>
      <linearGradient id={gradId} x1="12" y1="0" x2="244" y2="0" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="currentColor" stop-opacity="0" />
        <stop offset="16%" stop-color="currentColor" stop-opacity="0.46" />
        <stop offset="50%" stop-color="currentColor" stop-opacity="0.96" />
        <stop offset="84%" stop-color="currentColor" stop-opacity="0.46" />
        <stop offset="100%" stop-color="currentColor" stop-opacity="0" />
      </linearGradient>
    </defs>
    {#each waveOffsets as dy, i (i)}
      <path
        class={`logo-wave wave-${i + 1}`}
        pathLength="100"
        d={`M 16 ${(134 + dy).toFixed(1)} C 38 ${(134 + dy).toFixed(1)}, 48 ${(75.5 + dy).toFixed(1)}, 70 ${(75.5 + dy).toFixed(1)} C 92 ${(75.5 + dy).toFixed(1)}, 106 ${(138.8 + dy).toFixed(1)}, 128 ${(138.8 + dy).toFixed(1)} C 150 ${(138.8 + dy).toFixed(1)}, 164 ${(75.5 + dy).toFixed(1)}, 186 ${(75.5 + dy).toFixed(1)} C 208 ${(75.5 + dy).toFixed(1)}, 218 ${(134 + dy).toFixed(1)}, 240 ${(134 + dy).toFixed(1)}`}
        stroke={`url(#${gradId})`}
        stroke-width={strokeW}
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    {/each}
    <circle class="logo-mote" cx="128" cy="114.2" r="11.5" fill="var(--mote-brand, #4E856B)" />
  </svg>
  {#if showWordmark}
    <span class="mote-wordmark" style:font-size={`${wordmarkSize}px`}>mote</span>
  {/if}
</span>

<style>
  .mote-logo {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    color: var(--mote-text-primary);
    user-select: none;
  }
  .mote-logo .logo-mark {
    display: block;
    flex: none;
  }
  .mote-logo.stacked {
    flex-direction: column;
    gap: 12px;
  }
  .mote-wordmark {
    font-weight: 300;
    letter-spacing: 0.28em;
    text-transform: lowercase;
    line-height: 1;
    color: var(--mote-text-primary);
  }
  .mote-logo.stacked .mote-wordmark {
    padding-inline-start: 0.28em;
  }
  .mote-logo.reveal .logo-wave {
    stroke-dasharray: 100;
    stroke-dashoffset: 100;
    animation: moteWaveDraw 560ms cubic-bezier(0.22, 1, 0.36, 1) both;
  }
  .mote-logo.reveal .wave-1 { animation-delay: 0ms; }
  .mote-logo.reveal .wave-2 { animation-delay: 65ms; }
  .mote-logo.reveal .wave-3 { animation-delay: 130ms; }
  .mote-logo.reveal .wave-4 { animation-delay: 195ms; }
  .mote-logo.reveal .logo-mote {
    transform-box: fill-box;
    transform-origin: center;
    animation: moteRevealDot 320ms cubic-bezier(0.22, 1, 0.36, 1) 280ms both;
  }
  .mote-logo.reveal .mote-wordmark {
    animation: moteRevealWord 420ms cubic-bezier(0.22, 1, 0.36, 1) 460ms both;
  }
  @keyframes moteWaveDraw {
    from {
      stroke-dashoffset: 100;
      opacity: 0.25;
    }
    to {
      stroke-dashoffset: 0;
      opacity: 1;
    }
  }
  @keyframes moteRevealDot {
    from {
      opacity: 0;
      transform: translateY(-8px) scale(0.45);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
  @keyframes moteRevealWord {
    from { opacity: 0; transform: translateY(4px); }
    to { opacity: 1; transform: translateY(0); }
  }
  @media (prefers-reduced-motion: reduce) {
    .mote-logo.reveal .logo-wave,
    .mote-logo.reveal .logo-mote,
    .mote-logo.reveal .mote-wordmark {
      animation: none !important;
      stroke-dashoffset: 0 !important;
      opacity: 1 !important;
      transform: none !important;
    }
  }
</style>

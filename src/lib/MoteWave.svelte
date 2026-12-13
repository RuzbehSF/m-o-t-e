<script lang="ts">
  let {
    playing = false,
    motionReduced = false,
    className = '',
  }: {
    playing?: boolean;
    motionReduced?: boolean;
    className?: string;
  } = $props();
</script>

<svg
  class={`mote-wave ${className}`.trim()}
  class:is-playing={playing && !motionReduced}
  class:is-resting={!playing || motionReduced}
  viewBox="0 0 120 36"
  fill="none"
  aria-hidden="true"
>
  <line x1="4" y1="18" x2="116" y2="18" stroke="rgba(255, 255, 255, 0.24)" stroke-width="1" stroke-dasharray="2 3" />
  <path
    class="wave-layer wave-primary"
    d="M 4 18 C 16 2, 28 2, 40 18 C 52 34, 66 34, 78 18 C 90 2, 104 2, 116 18"
    stroke="rgba(255, 255, 255, 0.94)"
    stroke-width="1.5"
    stroke-linecap="round"
  />
  <path
    class="wave-layer wave-secondary"
    d="M 4 18 C 16 34, 28 34, 40 18 C 52 2, 66 2, 78 18 C 90 34, 104 34, 116 18"
    stroke="rgba(var(--mote-accent-bright-rgb, 134, 199, 170), 0.72)"
    stroke-width="1.25"
    stroke-linecap="round"
  />
  <path
    class="wave-layer wave-tertiary"
    d="M 4 18 C 20 5, 36 31, 52 18 C 68 5, 84 31, 100 18 C 106 12, 111 14, 116 18"
    stroke="rgba(var(--mote-accent-rgb, 116, 176, 147), 0.48)"
    stroke-width="1.1"
    stroke-linecap="round"
  />
</svg>

<style>
  .mote-wave {
    display: block;
    overflow: visible;
  }

  .wave-layer {
    transform-box: fill-box;
    transform-origin: center;
    transition: transform 280ms var(--mote-ease-inout), opacity 280ms var(--mote-ease-inout);
  }

  .wave-primary {
    opacity: 0.95;
  }

  .wave-secondary {
    opacity: 0.65;
  }

  .wave-tertiary {
    opacity: 0.42;
  }

  .mote-wave.is-resting .wave-layer {
    transform: scaleY(0.88);
  }

  .mote-wave.is-playing .wave-primary {
    animation: moteWavePulse 1.8s ease-in-out infinite alternate;
  }

  .mote-wave.is-playing .wave-secondary {
    animation: moteWavePulseAlt 2.2s ease-in-out infinite alternate;
  }

  .mote-wave.is-playing .wave-tertiary {
    animation: moteWavePulse 2.6s ease-in-out 0.3s infinite alternate;
  }

  @keyframes moteWavePulse {
    from { transform: scaleY(0.75); }
    to { transform: scaleY(1.12); }
  }

  @keyframes moteWavePulseAlt {
    from { transform: scaleY(1.1); }
    to { transform: scaleY(0.72); }
  }

  :global(:root[data-theme='light'] .search-hero-card) .mote-wave line,
  :global(:root[data-theme='light'] .continue-card) .mote-wave line {
    stroke: rgba(var(--mote-btn-rgb, 52, 97, 75), 0.24);
  }

  :global(:root[data-theme='light'] .search-hero-card) .wave-primary,
  :global(:root[data-theme='light'] .continue-card) .wave-primary {
    stroke: rgba(var(--mote-btn-rgb, 52, 97, 75), 0.88);
  }

  :global(:root[data-theme='light'] .search-hero-card) .wave-secondary,
  :global(:root[data-theme='light'] .continue-card) .wave-secondary {
    stroke: rgba(var(--mote-brand-rgb, 78, 133, 107), 0.62);
  }

  :global(:root[data-theme='light'] .search-hero-card) .wave-tertiary,
  :global(:root[data-theme='light'] .continue-card) .wave-tertiary {
    stroke: rgba(var(--mote-brand-rgb, 78, 133, 107), 0.42);
  }
</style>

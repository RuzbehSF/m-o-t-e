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
</script>

<span class="mote-logo" class:stacked={wordmarkBelow} class:reveal>
  <svg
    width={size}
    height={size}
    viewBox="0 0 256 256"
    fill="none"
    aria-hidden="true"
  >
    <path
      class="logo-hills"
      pathLength="100"
      d="M 28 190 V 116 A 50 50 0 0 1 128 116 A 50 50 0 0 1 228 116 V 190"
      stroke="currentColor"
      stroke-width="24"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <circle class="logo-mote" cx="128" cy="176" r="26" fill="var(--mote-accent, #DCC4A5)" />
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
  .mote-logo.reveal .logo-hills {
    stroke-dasharray: 100;
    stroke-dashoffset: 100;
    animation: moteRevealHills 540ms var(--mote-ease-decel) both;
  }
  .mote-logo.reveal .logo-mote {
    transform-box: fill-box;
    transform-origin: center;
    animation: moteRevealDot 280ms var(--mote-ease-decel) 260ms both;
  }
  .mote-logo.reveal .mote-wordmark {
    animation: moteRevealWord 420ms var(--mote-ease-decel) 440ms both;
  }
  @keyframes moteRevealHills {
    from { stroke-dashoffset: 100; }
    to { stroke-dashoffset: 0; }
  }
  @keyframes moteRevealDot {
    from { opacity: 0; transform: scale(0.6); }
    to { opacity: 1; transform: scale(1); }
  }
  @keyframes moteRevealWord {
    from { opacity: 0; transform: translateY(3px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>

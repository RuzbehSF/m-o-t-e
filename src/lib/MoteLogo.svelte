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
    viewBox="0 0 100 100"
    fill="none"
    aria-hidden="true"
  >
    <circle class="logo-dot" cx="50" cy="50" r="7.5" fill="currentColor" />
    <path
      class="logo-arc-1"
      pathLength="100"
      d="M 16.74 57.07 A 34 34 0 0 1 57.07 16.74"
      stroke="currentColor"
      stroke-width="3.6"
      stroke-linecap="round"
    />
    <path
      class="logo-arc-2"
      pathLength="100"
      d="M 83.26 42.93 A 34 34 0 0 1 42.93 83.26"
      stroke="currentColor"
      stroke-width="3.6"
      stroke-linecap="round"
    />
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
  .mote-logo.reveal .logo-dot {
    transform-box: fill-box;
    transform-origin: center;
    animation: moteRevealDot 260ms var(--mote-ease-decel) both;
  }
  .mote-logo.reveal .logo-arc-1 {
    stroke-dasharray: 100;
    stroke-dashoffset: 100;
    animation: moteRevealArcOne 500ms var(--mote-ease-decel) 140ms both;
  }
  .mote-logo.reveal .logo-arc-2 {
    stroke-dasharray: 100;
    stroke-dashoffset: -100;
    animation: moteRevealArcTwo 500ms var(--mote-ease-decel) 200ms both;
  }
  .mote-logo.reveal .mote-wordmark {
    animation: moteRevealWord 420ms var(--mote-ease-decel) 480ms both;
  }
  @keyframes moteRevealDot {
    from { opacity: 0; transform: scale(0.7); }
    to { opacity: 1; transform: scale(1); }
  }
  @keyframes moteRevealArcOne {
    from { stroke-dashoffset: 100; }
    to { stroke-dashoffset: 0; }
  }
  @keyframes moteRevealArcTwo {
    from { stroke-dashoffset: -100; }
    to { stroke-dashoffset: 0; }
  }
  @keyframes moteRevealWord {
    from { opacity: 0; transform: translateY(3px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>

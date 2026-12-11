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
  <img
    class="logo-mark"
    src="/mote-logo.png"
    width={size}
    height={size}
    alt=""
    aria-hidden="true"
    decoding="async"
  />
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
    object-fit: contain;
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
  .mote-logo.reveal .logo-mark {
    animation: moteRevealLogo 520ms var(--mote-ease-decel) both;
  }
  .mote-logo.reveal .mote-wordmark {
    animation: moteRevealWord 420ms var(--mote-ease-decel) 240ms both;
  }
  @keyframes moteRevealLogo {
    from { opacity: 0; transform: scale(0.86); }
    to { opacity: 1; transform: scale(1); }
  }
  @keyframes moteRevealWord {
    from { opacity: 0; transform: translateY(3px); }
    to { opacity: 1; transform: translateY(0); }
  }
</style>

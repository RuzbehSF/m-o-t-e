<script lang="ts">
  import { onDestroy } from 'svelte';

  let {
    playing = false,
    active = true,
    spectrum = null,
    motionReduced = false,
  }: {
    playing: boolean;
    active?: boolean;
    spectrum?: number[] | null;
    motionReduced?: boolean;
  } = $props();

  const BAR_COUNT = 5;
  const REST_HEIGHTS = [3, 3, 3, 3, 3];
  const BAR_PHASES = [0.2, 1.35, 2.5, 3.65, 4.8];
  const BAR_FREQS = [2.1, 3.1, 2.7, 3.5, 2.4];

  let bars = $state<number[]>([...REST_HEIGHTS]);
  let frameId = 0;

  function stopLoop() {
    if (frameId) {
      cancelAnimationFrame(frameId);
      frameId = 0;
    }
  }

  $effect(() => {
    const running = playing && active && !motionReduced && !document.hidden;
    if (!running) {
      stopLoop();
      bars = [...REST_HEIGHTS];
      return;
    }

    if (spectrum && spectrum.length === BAR_COUNT) {
      stopLoop();
      bars = spectrum.map((lvl, i) => {
        const next = 3 + Math.min(1, Math.max(0, lvl)) * 11;
        return bars[i] + (next - bars[i]) * 0.38;
      });
      return;
    }

    if (frameId) return;
    const step = (now: number) => {
      const t = now * 0.001;
      const next = BAR_PHASES.map((phase, i) => {
        const wave = 0.5 + 0.34 * Math.sin(t * BAR_FREQS[i] + phase) + 0.16 * Math.sin(t * 1.4 + phase * 1.7);
        const envelope = i === 2 ? 1 : i === 1 || i === 3 ? 0.88 : 0.72;
        return Number((3 + Math.max(0, Math.min(1, wave * envelope)) * 11).toFixed(2));
      });
      bars = next;
      frameId = requestAnimationFrame(step);
    };
    frameId = requestAnimationFrame(step);
  });

  onDestroy(stopLoop);
</script>

<span class="mote-visualizer" class:playing={playing && active && !motionReduced} aria-hidden="true">
  {#each bars as height, index (index)}
    <span class="mote-vis-bar" style:height={`${height}px`}></span>
  {/each}
</span>

<style>
  .mote-visualizer {
    display: inline-flex;
    align-items: flex-end;
    justify-content: center;
    gap: 3px;
    height: 15px;
    opacity: 0.4;
    transition: opacity var(--mote-duration-icon) var(--mote-ease-inout);
  }
  .mote-visualizer.playing {
    opacity: 0.85;
  }
  .mote-vis-bar {
    width: 2px;
    min-height: 3px;
    max-height: 14px;
    border-radius: 1px;
    background: var(--mote-text-primary);
    transition: height var(--mote-duration-icon) var(--mote-ease-inout);
  }
  .mote-visualizer.playing .mote-vis-bar {
    transition: none;
  }
</style>

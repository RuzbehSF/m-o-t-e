<script lang="ts">
  import type { PlaybackState } from './audio';
  import BrandArtworkFallback from './BrandArtworkFallback.svelte';
  import PlayPauseIcon from './PlayPauseIcon.svelte';

  export type MiniPlayerRefs = {
    artEl: HTMLElement | null;
    labelEl: HTMLElement | null;
    playEl: HTMLElement | null;
  };

  interface Props {
    playback: PlaybackState;
    artwork: string | null;
    title: string;
    artist: string;
    motionReduced?: boolean;
    onToggle: () => void;
    onExpand: (refs: MiniPlayerRefs) => void;
    onNext?: () => void;
    onPrevious?: () => void;
  }

  let {
    playback,
    artwork,
    title,
    artist,
    motionReduced = false,
    onToggle,
    onExpand,
    onNext,
    onPrevious,
  }: Props = $props();

  let artEl = $state<HTMLElement | null>(null);
  let labelEl = $state<HTMLElement | null>(null);
  let playEl = $state<HTMLElement | null>(null);
  let miniEl = $state<HTMLDivElement | null>(null);

  let swipeAxis = $state<'none' | 'x' | 'y'>('none');
  let offsetX = $state(0);
  let offsetY = $state(0);
  let pointerId = -1;
  let startX = 0;
  let startY = 0;
  let startTime = 0;
  let suppressClickUntil = 0;

  function onPointerDown(event: PointerEvent) {
    if (event.button > 0) return;
    if (event.target instanceof Element && event.target.closest('.play-control')) return;
    pointerId = event.pointerId;
    startX = event.clientX;
    startY = event.clientY;
    startTime = performance.now();
    swipeAxis = 'none';
    offsetX = 0;
    offsetY = 0;
  }

  function onPointerMove(event: PointerEvent) {
    if (event.pointerId !== pointerId) return;
    const dx = event.clientX - startX;
    const dy = event.clientY - startY;

    if (swipeAxis === 'none') {
      if (Math.abs(dx) < 8 && Math.abs(dy) < 8) return;
      if (Math.abs(dy) > Math.abs(dx) && dy < 0) {
        swipeAxis = 'y';
      } else if (Math.abs(dx) > Math.abs(dy)) {
        swipeAxis = 'x';
      } else {
        pointerId = -1;
        return;
      }
      try { miniEl?.setPointerCapture(event.pointerId); } catch {}
    }

    if (swipeAxis === 'y') {
      offsetY = Math.max(-42, Math.min(0, dy * 0.45));
    } else if (swipeAxis === 'x') {
      offsetX = Math.max(-46, Math.min(46, dx * 0.45));
    }
  }

  function finishSwipe(event: PointerEvent, commit: boolean) {
    if (event.pointerId !== pointerId) return;
    if (miniEl?.hasPointerCapture(event.pointerId)) {
      try { miniEl.releasePointerCapture(event.pointerId); } catch {}
    }

    const axis = swipeAxis;
    const dx = event.clientX - startX;
    const dy = event.clientY - startY;
    const elapsed = Math.max(1, performance.now() - startTime);
    const velocity = Math.hypot(dx, dy) / elapsed;

    swipeAxis = 'none';
    offsetX = 0;
    offsetY = 0;
    pointerId = -1;

    if (axis === 'none') return;
    suppressClickUntil = performance.now() + 200;

    if (!commit) return;
    if (axis === 'y' && (dy < -36 || (dy < -18 && velocity > 0.35))) {
      onExpand({ artEl, labelEl, playEl });
    } else if (axis === 'x' && (Math.abs(dx) > 42 || (Math.abs(dx) > 20 && velocity > 0.35))) {
      if (dx < 0 && playback.hasNext) onNext?.();
      else if (dx > 0 && playback.hasPrevious) onPrevious?.();
    }
  }

  function handleOpenClick() {
    if (performance.now() < suppressClickUntil) return;
    onExpand({ artEl, labelEl, playEl });
  }

  const progressRatio = $derived(
    playback.durationMs > 0
      ? Math.min(1, Math.max(0, playback.positionMs / playback.durationMs))
      : 0
  );
</script>

<div
  class="mini-player"
  class:swiping={swipeAxis !== 'none'}
  bind:this={miniEl}
  role="region"
  aria-label="Mini player"
  style:transform={offsetX || offsetY ? `translate(${offsetX}px, ${offsetY}px)` : undefined}
  style:opacity={swipeAxis === 'x' ? Math.max(0.65, 1 - Math.abs(offsetX) / 140) : undefined}
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={(e) => finishSwipe(e, true)}
  onpointercancel={(e) => finishSwipe(e, false)}
>
  {#if playback.durationMs > 0}
    <span class="mini-top-progress" aria-hidden="true">
      <span
        class="mini-top-progress-fill"
        style:transform={`scaleX(${progressRatio})`}
      ></span>
    </span>
  {/if}
  <button
    type="button"
    class="mini-open"
    onclick={handleOpenClick}
    aria-label={`Open Now Playing for ${title}`}
  >
    <span class="mini-art" bind:this={artEl}>
      {#if artwork}
        <img class="art-image" src={artwork} alt="" />
      {:else}
        <BrandArtworkFallback variant="compact" seed={playback.trackId ?? playback.artworkKey} />
      {/if}
    </span>
    <span class="mini-label" bind:this={labelEl}>
      {#key playback.trackId ?? title}
        <span class="mini-label-inner" class:animated={!motionReduced}>
          <strong dir="auto">{title}</strong>
          <small dir="auto">{artist}</small>
        </span>
      {/key}
    </span>
  </button>
  <button
    type="button"
    class="play-control"
    bind:this={playEl}
    aria-label={playback.playing ? 'Pause' : 'Play'}
    onclick={onToggle}
  >
    <PlayPauseIcon playing={playback.playing} size={18} {motionReduced} />
  </button>
</div>

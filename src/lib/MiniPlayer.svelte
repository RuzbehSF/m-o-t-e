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
  }

  let {
    playback,
    artwork,
    title,
    artist,
    motionReduced = false,
    onToggle,
    onExpand,
  }: Props = $props();

  let artEl = $state<HTMLElement | null>(null);
  let labelEl = $state<HTMLElement | null>(null);
  let playEl = $state<HTMLElement | null>(null);

  const progressPercent = $derived(
    playback.durationMs > 0
      ? Math.min(100, Math.max(0, (playback.positionMs / playback.durationMs) * 100))
      : 0
  );
</script>

<div class="mini-player" role="region" aria-label="Mini player">
  {#if playback.durationMs > 0}
    <span class="mini-bg-progress" aria-hidden="true">
      <span
        class="mini-bg-progress-fill"
        class:has-edge={progressPercent > 0.5 && progressPercent < 99.5}
        style:width={`${progressPercent}%`}
      ></span>
    </span>
  {/if}
  <button
    type="button"
    class="mini-open"
    onclick={() => onExpand({ artEl, labelEl, playEl })}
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
      <strong dir="auto">{title}</strong>
      <small dir="auto">{artist}</small>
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

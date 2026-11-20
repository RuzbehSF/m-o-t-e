<script lang="ts">
  import { Playlist as PlaylistIcon } from 'phosphor-svelte';
  import Artwork from './Artwork.svelte';
  import MoteLogo from './MoteLogo.svelte';

  let {
    choice = 'default',
    trackId = null,
    large = false,
  }: {
    choice?: string;
    trackId?: number | null;
    large?: boolean;
  } = $props();

  let chosenTrackId = $derived(choice.startsWith('track:') ? Number(choice.slice(6)) : null);
  let artworkTrackId = $derived(
    choice === 'default'
      ? trackId
      : chosenTrackId && Number.isFinite(chosenTrackId) && chosenTrackId > 0
        ? chosenTrackId
        : null
  );
</script>

<span
  class="playlist-cover-render"
  class:playlist-cover={!large}
  class:large
  class:cover-mote={choice === 'mote'}
  class:cover-charcoal={choice === 'charcoal'}
  class:cover-ivory={choice === 'ivory'}
  aria-hidden="true"
>
  {#if artworkTrackId}
    <Artwork id={artworkTrackId} className="playlist-cover-render-art" iconSize={large ? 40 : 18} />
  {:else if choice === 'mote'}
    <MoteLogo size={large ? 44 : 20} />
  {:else}
    <PlaylistIcon size={large ? 36 : 18} weight="light" />
  {/if}
</span>

<style>
  .playlist-cover-render {
    display: grid;
    place-items: center;
    overflow: hidden;
    background: var(--mote-surface);
    border: 1px solid var(--mote-border);
    color: var(--mote-text-primary);
    flex: none;
  }
  .playlist-cover-render.playlist-cover {
    width: 44px;
    height: 44px;
    border-radius: var(--mote-radius-sm);
  }
  .playlist-cover-render.large {
    width: 100%;
    height: 100%;
    border-radius: var(--mote-radius);
  }
  .playlist-cover-render.cover-charcoal {
    background: var(--mote-surface-secondary);
  }
  .playlist-cover-render.cover-ivory {
    background: var(--mote-text-primary);
    color: var(--mote-bg);
    border-color: var(--mote-text-primary);
  }
  :global(.playlist-cover-render-art) {
    width: 100%;
    height: 100%;
  }
</style>

<script lang="ts">
  import { Play } from 'phosphor-svelte';
  import Artwork from './Artwork.svelte';
  import type { LibraryTrack } from './library';

  let {
    artistName,
    tracks,
    onPlayAlbum,
  }: {
    artistName: string;
    tracks: LibraryTrack[];
    onPlayAlbum: (albumTitle: string, startTrackId: number) => void;
  } = $props();

  const albums = $derived.by(() => {
    const unique = new Map<string, { title: string; year: number | null; coverTrackId: number }>();
    for (const track of tracks) {
      const title = track.album?.trim();
      if (!title) continue;
      const key = title.normalize('NFKC').toLocaleLowerCase();
      if (!unique.has(key)) unique.set(key, { title, year: track.year, coverTrackId: track.id });
    }
    return [...unique.values()];
  });
</script>

{#if albums.length}
  <section class="artist-albums" aria-label={`Albums by ${artistName}`}>
    <div class="artist-albums-heading">
      <h4>albums</h4>
    </div>
    <div class="artist-albums-strip">
      {#each albums as album (album.title.normalize('NFKC').toLocaleLowerCase())}
        <button
          class="artist-album-card"
          type="button"
          aria-label={`Play ${album.title} by ${artistName}`}
          onclick={() => onPlayAlbum(album.title, album.coverTrackId)}
        >
          <span class="artist-album-art-wrap">
            <Artwork id={album.coverTrackId} className="artist-album-art" iconSize={22} />
            <span class="artist-album-play" aria-hidden="true">
              <Play size={14} weight="fill" />
            </span>
          </span>
          <span class="artist-album-meta">
            <strong dir="auto">{album.title}</strong>
            {#if album.year}<small>{album.year}</small>{/if}
          </span>
        </button>
      {/each}
    </div>
  </section>
{/if}

<style>
  .artist-albums { margin: 22px 0 24px; }
  .artist-albums-heading { margin-bottom: 12px; }
  .artist-albums-heading h4 {
    margin: 0;
    color: var(--mote-text-secondary);
    font-size: 13px;
    font-weight: 400;
    letter-spacing: 0.12em;
  }
  .artist-albums-strip {
    display: grid;
    grid-auto-columns: minmax(112px, 34%);
    grid-auto-flow: column;
    gap: 12px;
    overflow-x: auto;
    overscroll-behavior-inline: contain;
    padding: 2px 2px 8px;
    scroll-snap-type: inline mandatory;
    scrollbar-width: none;
  }
  .artist-albums-strip::-webkit-scrollbar { display: none; }
  .artist-album-card {
    display: grid;
    align-content: start;
    gap: 8px;
    min-width: 0;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    text-align: start;
    cursor: pointer;
    scroll-snap-align: start;
  }
  .artist-album-card:focus-visible {
    outline: 2px solid var(--mote-text-primary);
    outline-offset: 4px;
    border-radius: var(--mote-radius-sm);
  }
  .artist-album-art-wrap {
    position: relative;
    display: block;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--mote-radius-sm);
    border: 1px solid var(--mote-border);
    background: var(--mote-surface);
  }
  :global(.artist-album-art) { width: 100%; height: 100%; }
  .artist-album-play {
    position: absolute;
    inset-inline-end: 8px;
    inset-block-end: 8px;
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--mote-text-primary);
    color: var(--mote-bg);
  }
  .artist-album-meta { display: grid; gap: 2px; min-width: 0; }
  .artist-album-meta strong {
    overflow: hidden;
    color: var(--mote-text-primary);
    font-size: 13px;
    font-weight: 500;
    line-height: 1.35;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .artist-album-meta small {
    color: var(--mote-text-secondary);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
</style>

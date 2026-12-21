<script lang="ts">
  import { untrack } from 'svelte';
  import { createVirtualizer } from '@tanstack/svelte-virtual';
  import type { LibraryTrack } from './library';
  import SongRow from './SongRow.svelte';

  let {
    songs,
    scrollElement,
    activeTrackId,
    isPlaying,
    favoritePendingSet,
    queuePending = false,
    selectionMode = false,
    selectedIdSet,
    overscan = 8,
    rowHeight = 60,
    onLongPress,
    onPlay,
    onFavorite,
    onAdd,
    onQueue,
    onQueueNext,
    onDetails,
    onShare,
    onDelete,
  }: {
    songs: LibraryTrack[];
    scrollElement: HTMLElement | undefined;
    activeTrackId: number | null;
    isPlaying: boolean;
    favoritePendingSet: Set<number>;
    queuePending?: boolean;
    selectionMode?: boolean;
    selectedIdSet: Set<string>;
    overscan?: number;
    rowHeight?: number;
    onLongPress: (song: LibraryTrack) => void;
    onPlay: (id: number) => void;
    onFavorite: (song: LibraryTrack) => void;
    onAdd: (song: LibraryTrack) => void;
    onQueue: (song: LibraryTrack) => void;
    onQueueNext: (song: LibraryTrack) => void;
    onDetails: (song: LibraryTrack) => void;
    onShare?: (song: LibraryTrack) => void;
    onDelete: (song: LibraryTrack) => void;
  } = $props();

  let listEl = $state<HTMLDivElement>();
  let scrollMargin = $state(0);

  function measureScrollMargin() {
    if (!listEl || !scrollElement) return;
    let top = 0;
    let node: HTMLElement | null = listEl;
    while (node && node !== scrollElement) {
      top += node.offsetTop;
      node = node.offsetParent as HTMLElement | null;
    }
    const nextMargin = node === scrollElement
      ? Math.max(0, Math.round(top))
      : Math.max(
          0,
          Math.round(listEl.getBoundingClientRect().top - scrollElement.getBoundingClientRect().top + scrollElement.scrollTop)
        );
    if (Math.abs(nextMargin - scrollMargin) > 1) {
      scrollMargin = nextMargin;
    }
  }

  const virtualizer = createVirtualizer<HTMLElement, HTMLDivElement>({
    count: 0,
    getScrollElement: () => null,
    estimateSize: () => 60,
    overscan: 8,
    scrollMargin: 0,
    getItemKey: (index) => index,
  });

  $effect(() => {
    const el = scrollElement;
    const target = listEl;
    if (!el || !target) return;
    queueMicrotask(measureScrollMargin);
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measureScrollMargin);
    observer.observe(el);
    if (target.parentElement) observer.observe(target.parentElement);
    return () => observer.disconnect();
  });

  $effect(() => {
    const list = songs;
    const count = list.length;
    const el = scrollElement ?? null;
    const size = rowHeight;
    const os = overscan;
    const margin = scrollMargin;
    untrack(() => {
      $virtualizer.setOptions({
        count,
        getScrollElement: () => el,
        estimateSize: () => size,
        overscan: os,
        scrollMargin: margin,
        getItemKey: (index) => list[index]?.id ?? index,
      });
    });
  });

  const virtualItems = $derived($virtualizer.getVirtualItems());
  const totalSize = $derived($virtualizer.getTotalSize());
</script>

<div
  class="song-list virtual-song-list"
  bind:this={listEl}
  style:height={`${totalSize}px`}
>
  {#each virtualItems as vItem (songs[vItem.index]?.id ?? vItem.key)}
    {@const song = songs[vItem.index]}
    {#if song}
      <div
        class="virtual-song-item"
        style:transform={`translate3d(0, ${vItem.start - scrollMargin}px, 0)`}
      >
        <SongRow
          {song}
          active={activeTrackId === song.id}
          isPlaying={activeTrackId === song.id && isPlaying}
          pending={favoritePendingSet.has(song.id)}
          {queuePending}
          {selectionMode}
          selected={selectedIdSet.has(String(song.id))}
          onLongPress={() => onLongPress(song)}
          {onPlay}
          {onFavorite}
          {onAdd}
          {onQueue}
          {onQueueNext}
          {onDetails}
          {onShare}
          {onDelete}
        />
      </div>
    {/if}
  {/each}
</div>

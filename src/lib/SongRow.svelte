<script lang="ts">
  import { tick } from 'svelte';
  import { Check, DotsThreeVertical, FolderPlus, Heart, Info, ListPlus, Playlist, ShareNetwork, Trash } from 'phosphor-svelte';
  import Artwork from './Artwork.svelte';
  import { formatTime } from './audio';
  import type { LibraryTrack } from './library';
  import { sanitizeTagText } from './browser-audio-metadata';
  import { longPress } from './ui-actions';

  let {
    song,
    indexLabel,
    active = false,
    isPlaying = false,
    pending = false,
    queuePending = false,
    selectionMode = false,
    selected = false,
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
    song: LibraryTrack;
    indexLabel?: string;
    active?: boolean;
    isPlaying?: boolean;
    pending?: boolean;
    queuePending?: boolean;
    selectionMode?: boolean;
    selected?: boolean;
    onLongPress?: () => void;
    onPlay: (id: number) => void;
    onFavorite?: (song: LibraryTrack) => void;
    onAdd?: (song: LibraryTrack) => void;
    onQueue?: (song: LibraryTrack) => void;
    onQueueNext?: (song: LibraryTrack) => void;
    onDetails?: (song: LibraryTrack) => void;
    onShare?: (song: LibraryTrack) => void;
    onDelete?: (song: LibraryTrack) => void;
  } = $props();

  let cleanTitle = $derived(sanitizeTagText(song.title) || song.title);
  let cleanArtist = $derived(sanitizeTagText(song.artist) || song.artist || 'Unknown artist');
  let artworkCacheKey = $derived(
    song.album?.trim()
      ? `album:${song.album.trim().toLowerCase()}\0${song.artist?.trim().toLowerCase() ?? ''}`
      : undefined
  );

  let menu = $state<HTMLDetailsElement>();
  let menuOpen = $state(false);
  let menuOpenUpward = $state(false);

  function updateMenuDirection() {
    if (!menu?.open) {
      menuOpenUpward = false;
      return;
    }
    const rect = menu.getBoundingClientRect();
    const dock = document.querySelector<HTMLElement>('.bottom-dock');
    const bottomLimit = dock ? dock.getBoundingClientRect().top - 8 : window.innerHeight - 16;
    menuOpenUpward = rect.bottom + 280 > bottomLimit && rect.top > 280;
  }

  function handleMenuToggle() {
    menuOpen = menu?.open ?? false;
    updateMenuDirection();
  }

  function closeMenu(restoreFocus = true) {
    if (!menu) return;
    menu.open = false;
    menuOpen = false;
    menuOpenUpward = false;
    if (restoreFocus) menu.querySelector('summary')?.focus();
  }

  function handleFocusOut(event: FocusEvent) {
    if (menu && (!(event.relatedTarget instanceof Node) || !menu.contains(event.relatedTarget))) {
      closeMenu(false);
    }
  }

  async function handleMenuKeys(event: KeyboardEvent) {
    if (!menu) return;
    if (event.key === 'Escape' && menu.open) {
      event.preventDefault();
      event.stopPropagation();
      closeMenu();
      return;
    }
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    if (!menu.open && event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return;
    event.preventDefault();
    event.stopPropagation();
    menu.open = true;
    menuOpen = true;
    updateMenuDirection();
    await tick();
    if (!menu?.isConnected || !menu.open) return;
    const buttons = Array.from(menu.querySelectorAll<HTMLButtonElement>('button:not(:disabled)'));
    if (!buttons.length) return;
    const index = buttons.findIndex(button => button === document.activeElement);
    const next =
      event.key === 'Home'
        ? 0
        : event.key === 'End'
          ? buttons.length - 1
          : (index + (event.key === 'ArrowDown' ? 1 : -1) + buttons.length) % buttons.length;
    buttons[index < 0 && event.key === 'ArrowUp' ? buttons.length - 1 : next]?.focus();
  }

  $effect(() => {
    if (!menuOpen) return;
    const outside = (event: PointerEvent) => {
      if (event.target instanceof Node && !menu?.contains(event.target)) closeMenu(false);
    };
    const otherMenuOpened = (event: Event) => {
      if ((event as CustomEvent<HTMLDetailsElement | undefined>).detail !== menu) {
        closeMenu(false);
      }
    };
    window.dispatchEvent(new CustomEvent('mote-song-menu-open', { detail: menu }));
    document.addEventListener('pointerdown', outside);
    window.addEventListener('mote-song-menu-open', otherMenuOpened);
    return () => {
      document.removeEventListener('pointerdown', outside);
      window.removeEventListener('mote-song-menu-open', otherMenuOpened);
    };
  });

  const hasActions = $derived(Boolean(onFavorite || onQueueNext || onQueue || onAdd || onDetails || onShare || onDelete));
</script>

<div
  class="song-row"
  class:active
  class:selected
  class:menu-open={menuOpen}
  use:longPress={onLongPress}
>
  <button
    type="button"
    class="song-main"
    onclick={() => onPlay(song.id)}
    aria-label={selectionMode ? `${selected ? 'Deselect' : 'Select'} ${cleanTitle}` : `Play ${cleanTitle}`}
    aria-current={active ? 'true' : undefined}
    aria-pressed={selectionMode ? selected : undefined}
  >
    {#if indexLabel !== undefined}
      <span class="song-index" class:active aria-label={active && isPlaying ? 'Currently playing' : undefined}>
        {#if selected}
          <span class="selection-check inline" aria-hidden="true"><Check size={11} weight="bold" /></span>
        {:else}
          {indexLabel}
        {/if}
      </span>
    {:else}
      <span class="song-art-container">
        <Artwork id={song.id} className="song-art" previewSrc={song.previewArtwork} cacheKey={artworkCacheKey} />
        {#if active && !selected}
          <span class="song-playing-overlay" class:paused={!isPlaying} aria-hidden="true">
            <span class="eq-bars">
              <span></span><span></span><span></span>
            </span>
          </span>
        {/if}
        {#if selected}
          <span class="selection-check" aria-hidden="true"><Check size={11} weight="bold" /></span>
        {/if}
      </span>
    {/if}
    <span class="song-info">
      <strong dir="auto">{cleanTitle}</strong>
      <small dir="auto">{cleanArtist}</small>
    </span>
    {#if song.durationMs}
      <span class="song-duration">{formatTime(song.durationMs)}</span>
    {/if}
  </button>

  {#if hasActions && !selectionMode}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <details
      class="song-actions"
      bind:this={menu}
      onfocusout={handleFocusOut}
      onkeydown={handleMenuKeys}
      ontoggle={handleMenuToggle}
    >
      <summary aria-label={`Actions for ${cleanTitle}`}>
        <DotsThreeVertical size={18} weight="bold" />
      </summary>
      {#if menuOpen}
        <div class="song-action-menu" class:open-upward={menuOpenUpward}>
        {#if onFavorite}
          <button
            type="button"
            disabled={pending}
            onclick={() => { closeMenu(); onFavorite?.(song); }}
          >
            <Heart size={16} weight={song.favorite ? 'fill' : 'regular'} />
            <span>{song.favorite ? 'remove favorite' : 'add to favorites'}</span>
          </button>
        {/if}
        {#if onQueueNext}
          <button
            type="button"
            disabled={queuePending}
            onclick={() => { closeMenu(); onQueueNext?.(song); }}
          >
            <ListPlus size={16} weight="regular" />
            <span>play next</span>
          </button>
        {/if}
        {#if onQueue}
          <button
            type="button"
            disabled={queuePending}
            onclick={() => { closeMenu(); onQueue?.(song); }}
          >
            <Playlist size={16} weight="regular" />
            <span>add to queue</span>
          </button>
        {/if}
        {#if onAdd}
          <button
            type="button"
            onclick={() => { closeMenu(); onAdd?.(song); }}
          >
            <FolderPlus size={16} weight="regular" />
            <span>add to playlist</span>
          </button>
        {/if}
        {#if onDetails}
          <button
            type="button"
            onclick={() => { closeMenu(); onDetails?.(song); }}
          >
            <Info size={16} weight="regular" />
            <span>song details</span>
          </button>
        {/if}
        {#if onShare}
          <button
            type="button"
            onclick={() => { closeMenu(); onShare?.(song); }}
          >
            <ShareNetwork size={16} weight="regular" />
            <span>share</span>
          </button>
        {/if}
        {#if onDelete}
          <button
            type="button"
            class="danger"
            onclick={() => { closeMenu(); onDelete?.(song); }}
          >
            <Trash size={16} weight="regular" />
            <span>delete from device</span>
          </button>
        {/if}
        </div>
      {/if}
    </details>
  {/if}
</div>

<script lang="ts">
  import { Check, Heart, SlidersHorizontal } from 'phosphor-svelte';
  import { library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import {
    albumSortOptions,
    artistSortOptions,
    playlistSortOptions,
    sortSelectOptions,
    type AlbumSort,
    type ArtistSort,
    type PlaylistSort,
    type SongSortChoice,
  } from '../../state/types';

  const activeSortBadge = $derived(
    nav.libraryCategory === 'Songs'
      ? (library.songsFilterFavorites ? 'favorites' : (library.songSortChoice === 'recent' ? 'recent' : library.songSortChoice === 'played' ? 'played' : library.songSortChoice))
      : nav.libraryCategory === 'Albums'
        ? (library.albumSort === 'tracks' ? 'songs' : library.albumSort)
        : nav.libraryCategory === 'Artists'
          ? (library.artistSort === 'name' ? 'a–z' : library.artistSort === 'tracks' ? 'songs' : 'albums')
          : (library.playlistSort === 'name' ? 'a–z' : library.playlistSort === 'tracks' ? 'songs' : 'newest')
  );
</script>

<div class="library-options-anchor">
  <button
    type="button"
    class="library-options-trigger"
    class:open={nav.libraryOptionsOpen}
    class:filtered={nav.libraryCategory === 'Songs' && library.songsFilterFavorites}
    aria-label="Filter and sort"
    aria-expanded={nav.libraryOptionsOpen}
    onclick={() => nav.libraryOptionsOpen = !nav.libraryOptionsOpen}
  >
    <SlidersHorizontal size={14} weight="regular" />
    <span>{activeSortBadge}</span>
    {#if nav.libraryCategory === 'Songs' && library.songsFilterFavorites}
      <span class="library-filter-dot" aria-hidden="true"></span>
    {/if}
  </button>

  {#if nav.libraryOptionsOpen}
    <div class="library-options-popover" role="dialog" aria-label="Filter and sort options">
      <div class="library-options-head">
        <span>
          {#if nav.libraryCategory === 'Songs'}
            {library.displayedSongs.length} {library.displayedSongs.length === 1 ? 'song' : 'songs'}
          {:else if nav.libraryCategory === 'Albums'}
            {library.displayedAlbums.length} {library.displayedAlbums.length === 1 ? 'album' : 'albums'}
          {:else if nav.libraryCategory === 'Artists'}
            {library.displayedArtists.length} {library.displayedArtists.length === 1 ? 'artist' : 'artists'}
          {:else}
            {library.displayedPlaylists.length} {library.displayedPlaylists.length === 1 ? 'playlist' : 'playlists'}
          {/if}
        </span>
        <small>{nav.libraryCategory.toLowerCase()}</small>
      </div>

      {#if nav.libraryCategory === 'Songs'}
        <div class="library-options-segment" role="group" aria-label="Filter songs">
          <span
            class="library-options-segment-pill"
            style:transform={library.songsFilterFavorites ? 'translateX(100%)' : 'translateX(0)'}
            aria-hidden="true"
          ></span>
          <button
            type="button"
            class:active={!library.songsFilterFavorites}
            onclick={() => { library.songsFilterFavorites = false; void library.loadSongs(); }}
          >
            all
          </button>
          <button
            type="button"
            class:active={library.songsFilterFavorites}
            onclick={() => { library.songsFilterFavorites = true; void library.loadSongs(); }}
          >
            <Heart size={12} weight={library.songsFilterFavorites ? 'fill' : 'regular'} />
            <span>favorites</span>
          </button>
        </div>
      {/if}

      <p class="library-options-label">sort by</p>
      <div class="library-options-list">
        {#if nav.libraryCategory === 'Songs'}
          {#each sortSelectOptions as opt (opt.value)}
            <button
              type="button"
              class="library-option-item"
              class:selected={library.songSortChoice === opt.value}
              onclick={() => {
                library.setSongSort(opt.value as SongSortChoice);
                nav.libraryOptionsOpen = false;
              }}
            >
              <span>{opt.label}</span>
              {#if library.songSortChoice === opt.value}<Check size={14} weight="bold" />{/if}
            </button>
          {/each}
        {:else if nav.libraryCategory === 'Albums'}
          {#each albumSortOptions as opt (opt.value)}
            <button
              type="button"
              class="library-option-item"
              class:selected={library.albumSort === opt.value}
              onclick={() => {
                library.setAlbumSort(opt.value as AlbumSort);
                nav.libraryOptionsOpen = false;
              }}
            >
              <span>{opt.label}</span>
              {#if library.albumSort === opt.value}<Check size={14} weight="bold" />{/if}
            </button>
          {/each}
        {:else if nav.libraryCategory === 'Artists'}
          {#each artistSortOptions as opt (opt.value)}
            <button
              type="button"
              class="library-option-item"
              class:selected={library.artistSort === opt.value}
              onclick={() => {
                library.setArtistSort(opt.value as ArtistSort);
                nav.libraryOptionsOpen = false;
              }}
            >
              <span>{opt.label}</span>
              {#if library.artistSort === opt.value}<Check size={14} weight="bold" />{/if}
            </button>
          {/each}
        {:else}
          {#each playlistSortOptions as opt (opt.value)}
            <button
              type="button"
              class="library-option-item"
              class:selected={library.playlistSort === opt.value}
              onclick={() => {
                library.setPlaylistSort(opt.value as PlaylistSort);
                nav.libraryOptionsOpen = false;
              }}
            >
              <span>{opt.label}</span>
              {#if library.playlistSort === opt.value}<Check size={14} weight="bold" />{/if}
            </button>
          {/each}
        {/if}
      </div>
    </div>
  {/if}
</div>

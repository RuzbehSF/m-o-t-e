<script lang="ts">
  import {
    ArrowLeft,
    CaretRight,
    Check,
    DotsThreeVertical,
    FolderOpen,
    Plus,
    Scan,
  } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import { longPress } from '../../lib/ui-actions';
  import ArtistDirectory from '../../lib/ArtistDirectory.svelte';
  import Artwork from '../../lib/Artwork.svelte';
  import LiquidThemeToggle from '../../lib/LiquidThemeToggle.svelte';
  import PlaylistCover from '../../lib/PlaylistCover.svelte';
  import VirtualSongList from '../../lib/VirtualSongList.svelte';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { player } from '../../state/playback.svelte';
  import { albumKey, selection } from '../../state/selection.svelte';
  import { theme } from '../../state/theme.svelte';
  import { subCategories } from '../../state/types';
  import LibraryCollectionDetail from './LibraryCollectionDetail.svelte';
  import LibraryHub from './LibraryHub.svelte';
  import LibraryOptionsMenu from './LibraryOptionsMenu.svelte';
</script>

<!-- TAB 02: LIBRARY (OPENS TO 4-TILE HUB FIRST, DRILLS DOWN TO SUBTABS WITH HORIZONTAL SWIPE) -->
<div class="library-screen" use:nav.librarySwipeGesture>
  {#if nav.libraryCategory === 'Hub'}
    <LibraryHub />
  {:else}
    {@const inDetail = !!(library.selectedAlbum || library.selectedArtist || library.selectedPlaylist)}
    <header class="page-header">
      <div class="page-header-left">
        {#if inDetail}
          <button
            type="button"
            class="icon-button-ghost"
            aria-label="Back to library"
            onclick={() => nav.handleBackAction()}
          >
            <ArrowLeft size={22} weight="regular" />
          </button>
        {/if}
        <h1 dir="auto">
          {library.selectedAlbum ? library.selectedAlbum.title : library.selectedArtist ? library.selectedArtist.name : library.selectedPlaylist ? library.selectedPlaylist.name : 'library'}
        </h1>
      </div>
      <div class="header-actions">
        {#if !inDetail}
          <LibraryOptionsMenu />
        {/if}
        <LiquidThemeToggle
          size={30}
          checked={theme.themeMode === 'dark'}
          tone={theme.themeMode}
          motionReduced={theme.motionReduced}
          label={theme.themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
          onCheckedChange={(isDark) => theme.setThemeMode(isDark ? 'dark' : 'light')}
        />
        <button type="button" class="icon-button-ghost" aria-label="Library options" onclick={() => dialogs.menuSheetOpen = true}>
          <DotsThreeVertical size={22} weight="bold" />
        </button>
      </div>
    </header>

    {#if !inDetail}
      <div class="library-subtabs" role="tablist" aria-label="Library categories">
        <span
          class="library-subtabs-indicator"
          style:transform={`translateX(${nav.activeSubCategoryIndex * 100}%)`}
          aria-hidden="true"
        ></span>
        {#each subCategories as sub (sub.id)}
          {@const isSubActive = nav.libraryCategory === sub.id}
          <button
            type="button"
            role="tab"
            class="library-subtab"
            class:active={isSubActive}
            aria-selected={isSubActive}
            onclick={() => nav.openLibraryCategory(sub.id)}
          >
            <span>{sub.label}</span>
          </button>
        {/each}
      </div>
    {/if}

    {#key nav.libraryCategory}
      <div class="library-section-fade">
        {#if nav.libraryCategory === 'Songs'}
          {#if library.displayedSongs.length}
            <VirtualSongList
              songs={library.displayedSongs}
              scrollElement={nav.contentElement}
              activeTrackId={player.activeTrackId}
              isPlaying={player.isPlaybackPlaying}
              favoritePendingSet={library.favoritePendingSet}
              queuePending={library.queueAdding}
              selectionMode={selection.selectionKind === 'songs'}
              selectedIdSet={selection.selectedSongIdSet}
              overscan={8}
              rowHeight={60}
              onLongPress={(song) => selection.enterSelection('songs', String(song.id))}
              onPlay={(id) => selection.selectionKind === 'songs' ? selection.toggleSelection('songs', String(id)) : player.playSong(id, library.displayedSongs)}
              onFavorite={library.favoriteSong}
              onAdd={dialogs.openAddToPlaylist}
              onQueue={(s) => library.addSongToQueue(s, false)}
              onQueueNext={(s) => library.addSongToQueue(s, true)}
              onDetails={dialogs.openTrackDetails}
              onDelete={(s) => dialogs.deleteTargetTrack = s}
            />
            {#if library.moreSongs && library.songSortChoice !== 'played'}
              <button type="button" class="secondary-btn load-more" disabled={library.libraryBusy} onclick={() => library.loadSongs(true)}>
                load more songs
              </button>
            {/if}
          {:else if library.libraryInitialized}
            <div class="center-empty">
              <h2>{library.songsFilterFavorites ? 'no favorites yet' : 'no music found'}</h2>
              <p>
                {#if library.songsFilterFavorites}
                  heart a track from its menu or now playing screen to find it here.
                {:else if nativeAudioAvailable && !library.initialScanDone}
                  grant music access once to index the audio files stored on your device.
                {:else}
                  add a music folder or open local audio files to populate your library.
                {/if}
              </p>
              {#if !library.songsFilterFavorites}
                <div class="idle-cta-row" style="margin-top: 8px;">
                  {#if nativeAudioAvailable}
                    {#if !library.initialScanDone}
                      <button type="button" class="primary-btn" disabled={library.scanning} onclick={library.scanMusic}>
                        <Scan size={16} weight="regular" /><span>scan all music</span>
                      </button>
                    {/if}
                    <button type="button" class="secondary-btn" disabled={library.scanning} onclick={library.scanFolderMusic}>
                      <FolderOpen size={16} weight="regular" /><span>choose folder</span>
                    </button>
                  {:else}
                    <button type="button" class="primary-btn" onclick={player.openAudio}>
                      <FolderOpen size={16} weight="regular" /><span>open audio files</span>
                    </button>
                  {/if}
                </div>
              {/if}
            </div>
          {/if}

        {:else if nav.libraryCategory === 'Albums'}
          {#if library.selectedAlbum}
            <LibraryCollectionDetail />
          {:else if library.displayedAlbums.length}
            <div class="album-grid">
              {#each library.displayedAlbums as album (`${album.title}\0${album.artist ?? ''}`)}
                {@const key = albumKey(album)}
                {@const selected = selection.isSelected('albums', key)}
                <button
                  type="button"
                  class="album-grid-card"
                  class:selected
                  use:longPress={() => selection.enterSelection('albums', key)}
                  aria-pressed={selection.selectionKind === 'albums' ? selected : undefined}
                  onclick={() => selection.selectionKind === 'albums' ? selection.toggleSelection('albums', key) : library.openAlbum(album)}
                >
                  <span class="album-grid-art">
                    <Artwork id={album.coverTrackId} className="player-art-image" iconSize={28} />
                    {#if selected}
                      <span class="selection-check" aria-hidden="true"><Check size={11} weight="bold" /></span>
                    {/if}
                  </span>
                  <span class="album-grid-meta">
                    <strong dir="auto">{album.title}</strong>
                    <small dir="auto">{album.artist || 'unknown artist'} · {album.trackCount} {album.trackCount === 1 ? 'song' : 'songs'}</small>
                  </span>
                </button>
              {/each}
            </div>
            {#if library.moreAlbums}
              <button type="button" class="secondary-btn load-more" onclick={library.loadMoreAlbums}>
                load more albums
              </button>
            {/if}
          {:else}
            <div class="center-empty">
              <h2>no music found</h2>
              <p>albums appear automatically once local music files are indexed.</p>
            </div>
          {/if}

        {:else if nav.libraryCategory === 'Artists'}
          {#if library.selectedArtist}
            <LibraryCollectionDetail />
          {:else if library.displayedArtists.length}
            <ArtistDirectory
              artists={library.displayedArtists}
              alphabetical={library.artistSort === 'name'}
              selectionMode={selection.selectionKind === 'artists'}
              selectedKeys={selection.selectionKind === 'artists' ? Array.from(selection.selectedIds) : []}
              onLongPress={(artist) => selection.enterSelection('artists', artist.name)}
              onSelect={(artist) => selection.selectionKind === 'artists' ? selection.toggleSelection('artists', artist.name) : library.openArtist(artist)}
            />
            {#if library.moreArtists}
              <button type="button" class="secondary-btn load-more" onclick={library.loadMoreArtists}>
                load more artists
              </button>
            {/if}
          {:else}
            <div class="center-empty">
              <h2>no music found</h2>
              <p>artists appear automatically once local music files are indexed.</p>
            </div>
          {/if}

        {:else if nav.libraryCategory === 'Playlists'}
          {#if library.selectedPlaylist}
            <LibraryCollectionDetail />
          {:else}
            <form class="playlist-form glass-create-bar" onsubmit={(e) => { e.preventDefault(); void library.savePlaylist(); }}>
              <input type="text" placeholder="new playlist name..." bind:value={library.playlistName} />
              <button
                type="submit"
                class="glass-create-btn"
                aria-label="Create playlist"
                disabled={library.playlistBusy || !library.playlistName.trim() || !nativeAudioAvailable}
              >
                <Plus size={16} weight="bold" />
                <span>create</span>
              </button>
            </form>
            {#if library.playlistMessage}<p class="inline-message">{library.playlistMessage}</p>{/if}
            {#if library.displayedPlaylists.length}
              <div class="collection-list">
                {#each library.displayedPlaylists as pl (pl.id)}
                  {@const key = String(pl.id)}
                  {@const selected = selection.isSelected('playlists', key)}
                  <button
                    type="button"
                    class="playlist-list-row"
                    class:selected
                    use:longPress={() => selection.enterSelection('playlists', key)}
                    aria-pressed={selection.selectionKind === 'playlists' ? selected : undefined}
                    onclick={() => selection.selectionKind === 'playlists' ? selection.toggleSelection('playlists', key) : library.openPlaylist(pl)}
                  >
                    <span class="playlist-cover-wrap">
                      <PlaylistCover choice={library.playlistCovers[String(pl.id)] ?? 'default'} />
                      {#if selected}
                        <span class="selection-check" aria-hidden="true"><Check size={11} weight="bold" /></span>
                      {/if}
                    </span>
                    <span dir="auto">{pl.name}</span>
                    <small>{pl.trackCount}</small>
                    {#if selection.selectionKind !== 'playlists'}
                      <CaretRight size={16} weight="regular" />
                    {/if}
                  </button>
                {/each}
              </div>
            {:else}
              <div class="center-empty">
                <h2>no playlists yet</h2>
                <p>create a personal playlist above to organize tracks your way.</p>
              </div>
            {/if}
          {/if}
        {/if}
      </div>
    {/key}
  {/if}
</div>

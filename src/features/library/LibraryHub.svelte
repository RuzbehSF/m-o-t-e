<script lang="ts">
  import {
    CaretRight,
    DotsThreeVertical,
    FolderOpen,
    MusicNote,
    Playlist as PlaylistIcon,
    Scan,
    User,
    VinylRecord,
  } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import DotMatrixText from '../../lib/DotMatrixText.svelte';
  import LiquidThemeToggle from '../../lib/LiquidThemeToggle.svelte';
  import SongRow from '../../lib/SongRow.svelte';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { player } from '../../state/playback.svelte';
  import { theme } from '../../state/theme.svelte';
</script>

<header class="page-header">
  <div class="page-header-left">
    <h1>library</h1>
  </div>
  <div class="header-actions">
    <LiquidThemeToggle
      size={30}
      checked={theme.themeMode === 'dark'}
      tone={theme.themeMode}
      accent={theme.accentConfig}
      motionReduced={theme.motionReduced}
      label={theme.themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
      onCheckedChange={(isDark) => theme.setThemeMode(isDark ? 'dark' : 'light')}
    />
    <button type="button" class="icon-button-ghost" aria-label="Library options" onclick={() => dialogs.menuSheetOpen = true}>
      <DotsThreeVertical size={22} weight="bold" />
    </button>
  </div>
</header>

<div class="library-hub-grid" role="list">
  <button type="button" class="library-tile tile-sage" onclick={() => nav.openLibraryCategory('Songs')}>
    <span class="library-tile-bg-icon" aria-hidden="true">
      <MusicNote size={108} weight="regular" />
    </span>
    <span class="library-tile-head">Songs</span>
    <div class="library-tile-metric">
      <div class="library-tile-dotcount">
        <DotMatrixText value={library.libraryStatsData?.trackCount ?? library.songs.length} height={32} color="#FFFFFF" unit="°" />
      </div>
      <span class="library-tile-sub">All tracks indexed</span>
    </div>
  </button>
  <button type="button" class="library-tile tile-cobalt" onclick={() => nav.openLibraryCategory('Albums')}>
    <span class="library-tile-bg-icon" aria-hidden="true">
      <VinylRecord size={108} weight="regular" />
    </span>
    <span class="library-tile-head">Albums</span>
    <div class="library-tile-metric">
      <div class="library-tile-dotcount">
        <DotMatrixText value={library.derivedAlbumCount} height={32} color={theme.themeMode === 'light' ? '#141816' : '#FFFFFF'} unit="°" />
      </div>
      <span class="library-tile-sub">Full releases</span>
    </div>
  </button>
  <button type="button" class="library-tile tile-amber" onclick={() => nav.openLibraryCategory('Artists')}>
    <span class="library-tile-bg-icon" aria-hidden="true">
      <User size={108} weight="regular" />
    </span>
    <span class="library-tile-head">Artists</span>
    <div class="library-tile-metric">
      <div class="library-tile-dotcount">
        <DotMatrixText value={library.derivedArtistCount} height={32} color={theme.themeMode === 'light' ? '#141816' : '#FFFFFF'} unit="°" />
      </div>
      <span class="library-tile-sub">Performers</span>
    </div>
  </button>
  <button type="button" class="library-tile tile-plum" onclick={() => nav.openLibraryCategory('Playlists')}>
    <span class="library-tile-bg-icon" aria-hidden="true">
      <PlaylistIcon size={108} weight="regular" />
    </span>
    <span class="library-tile-head">Playlists</span>
    <div class="library-tile-metric">
      <div class="library-tile-dotcount">
        <DotMatrixText value={library.playlists.length} height={32} color={theme.themeMode === 'light' ? '#141816' : '#FFFFFF'} unit="°" />
      </div>
      <span class="library-tile-sub">Custom mixes</span>
    </div>
  </button>
</div>

<section aria-label="Recently played">
  <div class="section-heading">
    <h2>recently played</h2>
    {#if library.songs.length > 0}
      <button type="button" class="section-heading-action" onclick={() => nav.openLibraryCategory('Songs')}>
        <span>all</span>
        <CaretRight size={14} weight="regular" />
      </button>
    {/if}
  </div>

  {#if library.recentlyPlayed.length > 0}
    <div class="song-list library-section-fade">
      {#each library.recentlyPlayed.slice(0, 8) as song (song.id)}
        <SongRow
          {song}
          active={player.activeTrackId === song.id}
          isPlaying={player.activeTrackId === song.id && player.isPlaybackPlaying}
          pending={library.favoritePendingSet.has(song.id)}
          queuePending={library.queueAdding}
          onPlay={(id) => player.playSong(id, library.recentlyPlayed)}
          onFavorite={library.favoriteSong}
          onAdd={dialogs.openAddToPlaylist}
          onQueue={(s) => library.addSongToQueue(s, false)}
          onQueueNext={(s) => library.addSongToQueue(s, true)}
          onDetails={dialogs.openTrackDetails}
          onShare={library.shareSong}
          onDelete={(s) => dialogs.deleteTargetTrack = s}
        />
      {/each}
    </div>
  {:else if library.songs.length > 0}
    <div class="song-list library-section-fade">
      {#each library.songs.slice(0, 8) as song (song.id)}
        <SongRow
          {song}
          active={player.activeTrackId === song.id}
          isPlaying={player.activeTrackId === song.id && player.isPlaybackPlaying}
          pending={library.favoritePendingSet.has(song.id)}
          queuePending={library.queueAdding}
          onPlay={(id) => player.playSong(id, library.songs)}
          onFavorite={library.favoriteSong}
          onAdd={dialogs.openAddToPlaylist}
          onQueue={(s) => library.addSongToQueue(s, false)}
          onQueueNext={(s) => library.addSongToQueue(s, true)}
          onDetails={dialogs.openTrackDetails}
          onShare={library.shareSong}
          onDelete={(s) => dialogs.deleteTargetTrack = s}
        />
      {/each}
    </div>
  {:else if library.libraryInitialized}
    <div class="center-empty">
      <h2>no music found</h2>
      <p>
        {#if nativeAudioAvailable && !library.initialScanDone}
          scan your device storage once to build your offline collection.
        {:else}
          choose a folder or open local audio files to populate your library.
        {/if}
      </p>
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
    </div>
  {/if}
</section>

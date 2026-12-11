<script lang="ts">
  import {
    CaretRight,
    DotsThreeVertical,
    FolderOpen,
    Heart,
    MusicNote,
    Queue,
    Scan,
    Shuffle,
    Timer,
  } from 'phosphor-svelte';
  import { formatTime, nativeAudioAvailable } from '../../lib/audio';
  import { sanitizeTagText } from '../../lib/browser-audio-metadata';
  import Artwork from '../../lib/Artwork.svelte';
  import BrandArtworkFallback from '../../lib/BrandArtworkFallback.svelte';
  import DotMatrixText from '../../lib/DotMatrixText.svelte';
  import LiquidThemeToggle from '../../lib/LiquidThemeToggle.svelte';
  import MoteLogo from '../../lib/MoteLogo.svelte';
  import MoteWave from '../../lib/MoteWave.svelte';
  import PlayPauseIcon from '../../lib/PlayPauseIcon.svelte';
  import SongRow from '../../lib/SongRow.svelte';
  import { dialogs } from '../../state/dialogs.svelte';
  import { formatLibraryDuration, library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { player } from '../../state/playback.svelte';
  import { selection } from '../../state/selection.svelte';
  import { theme } from '../../state/theme.svelte';

  const heroTrackCount = $derived(library.libraryStatsData?.trackCount ?? library.songs.length);
  const heroFavoritesCount = $derived(
    library.libraryStatsData?.favoriteCount ?? library.songs.filter(s => s.favorite).length
  );
  const heroProgress = $derived(
    player.playback?.hasTrack && player.playback.durationMs > 0
      ? Math.min(0.96, Math.max(0.04, player.playback.positionMs / player.playback.durationMs))
      : 0.42
  );

  const arcStartX = 24;
  const arcEndX = 256;
  const arcBaseY = 64;
  const arcPeakLift = 52;

  const dotX = $derived((arcStartX + heroProgress * (arcEndX - arcStartX)).toFixed(1));
  const dotY = $derived((arcBaseY - Math.sin(heroProgress * Math.PI) * arcPeakLift).toFixed(1));
</script>

<!-- TAB 01: HOME (CALM MUSIC DASHBOARD — NEVER THE FULL NOW PLAYING SCREEN) -->
<div class="home-screen">
  <header class="home-header">
    <MoteLogo size={32} showWordmark wordmarkSize={18} />
    <div class="header-actions">
      <LiquidThemeToggle
        size={30}
        checked={theme.themeMode === 'dark'}
        tone={theme.themeMode}
        motionReduced={theme.motionReduced}
        label={theme.themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
        onCheckedChange={(isDark) => theme.setThemeMode(isDark ? 'dark' : 'light')}
      />
      <button
        type="button"
        class="icon-button-ghost"
        aria-label="Options"
        onclick={() => dialogs.menuSheetOpen = true}
      >
        <DotsThreeVertical size={22} weight="bold" />
      </button>
    </div>
  </header>

  <!-- Atmospheric Hero Block -->
  <section class="home-atmos-hero" aria-label="Listening overview">
    <div class="atmos-dot-readout">
      <DotMatrixText
        value={player.playback?.hasTrack ? formatTime(player.playback.positionMs) : heroTrackCount}
        height={34}
        color={theme.themeMode === 'light' ? '#141816' : '#E5EBE7'}
        unit={player.playback?.hasTrack ? '' : '°'}
      />
    </div>
    <p class="atmos-subtitle">
      {player.playback?.playing ? 'Now playing · Well balanced' : 'Sound, without noise'}
    </p>

    <svg class="atmos-arc-svg" viewBox="0 0 280 80" fill="none" aria-hidden="true">
      <defs>
        <linearGradient id="moteSageArcFill" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#4E856B" stop-opacity={theme.themeMode === 'light' ? '0.28' : '0.32'} />
          <stop offset="100%" stop-color="#4E856B" stop-opacity="0" />
        </linearGradient>
      </defs>
      <path d="M 6 64 Q 140 -40 274 64" stroke={theme.themeMode === 'light' ? 'rgba(20, 24, 22, 0.14)' : 'rgba(229, 235, 231, 0.14)'} stroke-width="1" />
      <path d={`M ${arcStartX} ${arcBaseY} Q ${(arcStartX + heroProgress * ((arcEndX - arcStartX) / 2)).toFixed(1)} ${(arcBaseY - heroProgress * arcPeakLift).toFixed(1)} ${dotX} ${dotY} L ${dotX} ${arcBaseY} Z`} fill="url(#moteSageArcFill)" />
      <path d="M 24 64 Q 140 -26 256 64" stroke={theme.themeMode === 'light' ? 'rgba(52, 97, 75, 0.35)' : 'rgba(116, 176, 147, 0.32)'} stroke-width="1.3" stroke-linecap="round" />
      <path d={`M ${arcStartX} ${arcBaseY} Q ${(arcStartX + heroProgress * ((arcEndX - arcStartX) / 2)).toFixed(1)} ${(arcBaseY - heroProgress * arcPeakLift).toFixed(1)} ${dotX} ${dotY}`} stroke={theme.themeMode === 'light' ? '#34614B' : '#74B093'} stroke-width="2" stroke-linecap="round" />
      <line x1={dotX} y1={dotY} x2={dotX} y2={arcBaseY} stroke={theme.themeMode === 'light' ? 'rgba(52, 97, 75, 0.55)' : 'rgba(116, 176, 147, 0.55)'} stroke-width="1" stroke-dasharray="2.5 2.5" />
      <circle cx={arcStartX} cy={arcBaseY} r="2.8" fill={theme.themeMode === 'light' ? '#141816' : '#E5EBE7'} />
      <circle cx={arcEndX} cy={arcBaseY} r="2.8" fill={theme.themeMode === 'light' ? '#141816' : '#E5EBE7'} />
      <circle cx={dotX} cy={arcBaseY} r="2.6" fill={theme.themeMode === 'light' ? '#34614B' : '#74B093'} />
      <circle cx={dotX} cy={dotY} r="8" fill={theme.themeMode === 'light' ? 'rgba(52, 97, 75, 0.2)' : 'rgba(116, 176, 147, 0.24)'} />
      <circle cx={dotX} cy={dotY} r="4.2" fill={theme.themeMode === 'light' ? '#34614B' : '#74B093'} />
    </svg>

    <div class="atmos-metrics-3col">
      <div class="atmos-metric-item">
        <strong>{heroTrackCount}</strong>
        <span><MusicNote size={12} weight="regular" /> Songs</span>
      </div>
      <div class="atmos-metric-item">
        <strong>{heroFavoritesCount}</strong>
        <span><Heart size={12} weight="regular" /> Favorites</span>
      </div>
      <div class="atmos-metric-item">
        <strong>{library.derivedTotalDurationMs ? formatLibraryDuration(library.derivedTotalDurationMs) : '0m'}</strong>
        <span><Timer size={12} weight="regular" /> Duration</span>
      </div>
    </div>
  </section>

  {#if player.playback?.hasTrack || player.continueListeningTrack || heroTrackCount > 0}
    <button
      type="button"
      class="cobalt-feature-card"
      onclick={() => {
        if (player.playback?.hasTrack) void nav.expandMiniPlayer();
        else if (player.continueListeningTrack) void player.playSong(player.continueListeningTrack.id, library.recentlyPlayed.length ? library.recentlyPlayed : library.songs);
        else void player.shuffleAllSongs();
      }}
    >
      <div class="cobalt-card-top">
        <span>{player.playback?.hasTrack ? 'Now playing' : 'Continue listening'}</span>
        <span class="bento-circle-badge" aria-hidden="true">
          <CaretRight size={15} weight="bold" />
        </span>
      </div>
      <div class="cobalt-card-mid">
        <DotMatrixText
          value={player.playback?.hasTrack && player.playback.durationMs > 0 ? formatTime(player.playback.durationMs) : heroTrackCount}
          height={26}
          color={theme.themeMode === 'light' ? '#141816' : '#E5EBE7'}
          unit={player.playback?.hasTrack ? 'min' : 'tracks'}
        />
        <MoteWave playing={player.playback?.playing ?? false} motionReduced={theme.motionReduced} className="cobalt-wave" />
      </div>
      <div class="cobalt-card-foot">
        <span dir="auto">{player.playback?.hasTrack ? player.displayTrackTitle : (player.continueListeningTrack ? (sanitizeTagText(player.continueListeningTrack.title) || player.continueListeningTrack.title) : 'Shuffle library')}</span>
        <span dir="auto">{player.playback?.hasTrack ? player.displayTrackArtist : (player.continueListeningTrack ? (sanitizeTagText(player.continueListeningTrack.artist) || player.continueListeningTrack.artist || 'unknown artist') : 'Tap to start')}</span>
      </div>
    </button>
  {/if}

  {#if player.playback?.hasTrack || player.continueListeningTrack}
    {#if player.playback?.hasTrack}
      <!-- Entry Points Frosted Glass Panel -->
      <section class="entry-points-panel" aria-label="Quick actions">
        <div class="entry-points-head">
          <span><MusicNote size={14} weight="regular" /> Quick Actions</span>
          <small>{heroTrackCount} tracks ready</small>
        </div>
        <div class="entry-points-grid">
          <button
            type="button"
            class="entry-point-tile"
            onclick={() => void player.shuffleAllSongs()}
          >
            <span class="entry-point-icon" aria-hidden="true">
              <Shuffle size={15} weight="regular" />
            </span>
            <strong>Shuffle</strong>
            <small>All tracks</small>
          </button>
          <button
            type="button"
            class="entry-point-tile"
            onclick={() => {
              nav.pushNavSnapshot();
              library.songsFilterFavorites = true;
              nav.tab = 'Library';
              void nav.openLibraryCategory('Songs', false);
            }}
          >
            <span class="entry-point-icon" aria-hidden="true">
              <Heart size={15} weight="regular" />
            </span>
            <strong>Favorites</strong>
            <small>{heroFavoritesCount} liked</small>
          </button>
          <button
            type="button"
            class="entry-point-tile"
            onclick={player.openQueue}
          >
            <span class="entry-point-icon" aria-hidden="true">
              <Queue size={15} weight="regular" />
            </span>
            <strong>Queue</strong>
            <small>{player.playback?.queueCount ?? 0} queued</small>
          </button>
        </div>
      </section>
    {:else}
      <!-- Continue Listening -->
      <section aria-label="Continue listening">
        <div class="section-heading">
          <h2>continue listening</h2>
          {#if player.playback?.hasTrack}
            <button
              type="button"
              class="section-heading-action"
              onclick={() => void nav.expandMiniPlayer()}
            >
              <span>player</span>
              <CaretRight size={14} weight="regular" />
            </button>
          {/if}
        </div>
        {#if player.continueListeningTrack}
          {@const track = player.continueListeningTrack}
          {@const isFeaturedCurrent = player.isCurrentTrack(track)}
          {@const featuredProgress = isFeaturedCurrent && player.playback && player.playback.durationMs > 0
            ? Math.min(100, Math.max(0, (player.playback.positionMs / player.playback.durationMs) * 100))
            : 0}
          {@const featuredStatus = isFeaturedCurrent && player.playback?.playing
            ? `now playing · ${formatTime(player.playback.positionMs)}`
            : isFeaturedCurrent && player.playback && player.playback.positionMs > 0
              ? `resume · ${formatTime(player.playback.positionMs)} / ${formatTime(player.playback.durationMs)}`
              : (sanitizeTagText(track.album) || track.album || 'ready to play')}
          <div class="continue-card" class:is-playing={isFeaturedCurrent && (player.playback?.playing ?? false)}>
            <MoteWave playing={isFeaturedCurrent && (player.playback?.playing ?? false)} motionReduced={theme.motionReduced} className="continue-wave-mark" />
            <button
              type="button"
              class="continue-main"
              onclick={() => {
                if (isFeaturedCurrent && player.playback?.hasTrack) {
                  void nav.expandMiniPlayer();
                } else {
                  void player.playSong(track.id, library.recentlyPlayed.length ? library.recentlyPlayed : library.songs);
                }
              }}
              aria-label={`Continue listening to ${sanitizeTagText(track.title) || track.title}`}
            >
              <span class="continue-art">
                {#if isFeaturedCurrent && player.playerArtwork}
                  <img class="art-image" src={player.playerArtwork} alt="" />
                {:else}
                  <Artwork
                    id={track.id}
                    className="player-art-image"
                    previewSrc={track.previewArtwork}
                    iconSize={24}
                  />
                {/if}
              </span>
              <span class="continue-meta">
                <span class="continue-status-line">
                  <span class="continue-status-dot" class:active={isFeaturedCurrent && (player.playback?.playing ?? false)}></span>
                  <span class="continue-status-text" dir="auto">{featuredStatus}</span>
                </span>
                <strong dir="auto">{sanitizeTagText(track.title) || track.title}</strong>
                <small dir="auto">{sanitizeTagText(track.artist) || track.artist || 'unknown artist'}</small>
                {#if isFeaturedCurrent && player.playback && player.playback.durationMs > 0}
                  <span class="continue-progress-track" aria-hidden="true">
                    <span class="continue-progress-fill" style:width={`${featuredProgress}%`}></span>
                  </span>
                {/if}
              </span>
            </button>
            <button
              type="button"
              class="continue-play-btn"
              aria-label={isFeaturedCurrent && player.playback?.playing ? 'Pause' : 'Play'}
              onclick={() => {
                if (isFeaturedCurrent && player.playback?.hasTrack) {
                  void player.toggle();
                } else {
                  void player.playSong(track.id, library.recentlyPlayed.length ? library.recentlyPlayed : library.songs);
                }
              }}
            >
              <PlayPauseIcon playing={isFeaturedCurrent && (player.playback?.playing ?? false)} size={18} motionReduced={theme.motionReduced} />
            </button>
          </div>
        {:else if player.playback?.hasTrack}
          {@const fallbackProgress = player.playback.durationMs > 0
            ? Math.min(100, Math.max(0, (player.playback.positionMs / player.playback.durationMs) * 100))
            : 0}
          <div class="continue-card" class:is-playing={player.playback.playing}>
            <MoteWave playing={player.playback.playing} motionReduced={theme.motionReduced} className="continue-wave-mark" />
            <button
              type="button"
              class="continue-main"
              onclick={() => void nav.expandMiniPlayer()}
              aria-label={`Open Now Playing for ${player.displayTrackTitle}`}
            >
              <span class="continue-art">
                {#if player.playerArtwork}
                  <img class="art-image" src={player.playerArtwork} alt="" />
                {:else}
                  <BrandArtworkFallback variant="compact" seed={player.playback.trackId ?? player.playback.artworkKey} />
                {/if}
              </span>
              <span class="continue-meta">
                <span class="continue-status-line">
                  <span class="continue-status-dot" class:active={player.playback.playing}></span>
                  <span class="continue-status-text">{player.playback.playing ? `now playing · ${formatTime(player.playback.positionMs)}` : `resume · ${formatTime(player.playback.positionMs)}`}</span>
                </span>
                <strong dir="auto">{player.displayTrackTitle}</strong>
                <small dir="auto">{player.displayTrackArtist}</small>
                {#if player.playback.durationMs > 0}
                  <span class="continue-progress-track" aria-hidden="true">
                    <span class="continue-progress-fill" style:width={`${fallbackProgress}%`}></span>
                  </span>
                {/if}
              </span>
            </button>
            <button
              type="button"
              class="continue-play-btn"
              aria-label={player.playback.playing ? 'Pause' : 'Play'}
              onclick={player.toggle}
            >
              <PlayPauseIcon playing={player.playback.playing} size={18} motionReduced={theme.motionReduced} />
            </button>
          </div>
        {/if}
      </section>
    {/if}

    <!-- Recently Played -->
    {#if player.homeRecentTracks.length > 0}
      <section aria-label="Recently played">
        <div class="section-heading">
          <h2>recently played</h2>
          <button
            type="button"
            class="section-heading-action"
            onclick={() => {
              nav.pushNavSnapshot();
              nav.tab = 'Library';
              void nav.openLibraryCategory('Songs', false);
            }}
          >
            <span>all</span>
            <CaretRight size={14} weight="regular" />
          </button>
        </div>
        <div class="song-list">
          {#each player.homeRecentTracks as song (song.id)}
            <SongRow
              {song}
              active={player.activeTrackId === song.id}
              isPlaying={player.activeTrackId === song.id && player.isPlaybackPlaying}
              pending={library.favoritePendingSet.has(song.id)}
              queuePending={library.queueAdding}
              selectionMode={selection.selectionKind === 'songs'}
              selected={selection.selectedSongIdSet.has(String(song.id))}
              onLongPress={() => selection.enterSelection('songs', String(song.id))}
              onPlay={(id) => selection.selectionKind === 'songs'
                ? selection.toggleSelection('songs', String(id))
                : player.playSong(id, library.recentlyPlayed.some(t => t.id === id) ? library.recentlyPlayed : library.songs)}
              onFavorite={library.favoriteSong}
              onAdd={dialogs.openAddToPlaylist}
              onQueue={(s) => library.addSongToQueue(s, false)}
              onQueueNext={(s) => library.addSongToQueue(s, true)}
              onDetails={dialogs.openTrackDetails}
              onDelete={(s) => dialogs.deleteTargetTrack = s}
            />
          {/each}
        </div>
      </section>
    {/if}

    <!-- Recently Added Albums -->
    {#if player.homeRecentAlbums.length > 0}
      <section aria-label="Recently added">
        <div class="section-heading">
          <h2>recently added</h2>
          <button
            type="button"
            class="section-heading-action"
            onclick={() => {
              nav.pushNavSnapshot();
              nav.tab = 'Library';
              void nav.openLibraryCategory('Albums', false);
            }}
          >
            <span>albums</span>
            <CaretRight size={14} weight="regular" />
          </button>
        </div>
        <div class="home-albums-strip">
          {#each player.homeRecentAlbums as album (`${album.title}\0${album.artist ?? ''}`)}
            <button
              type="button"
              class="home-album-card"
              onclick={() => {
                nav.pushNavSnapshot();
                nav.tab = 'Library';
                nav.libraryCategory = 'Albums';
                void library.openAlbum(album, false);
              }}
            >
              <span class="home-album-art">
                <Artwork id={album.coverTrackId} className="player-art-image" iconSize={26} />
              </span>
              <strong dir="auto">{album.title}</strong>
              <small dir="auto">{album.artist || 'unknown artist'}</small>
            </button>
          {/each}
        </div>
      </section>
    {/if}

  {:else if library.libraryInitialized}
    <!-- Empty Home State -->
    <div class="center-empty" style="margin-top: 72px;">
      <MoteLogo size={42} />
      <h2>your music starts here</h2>
      <p>
        {#if nativeAudioAvailable && !library.initialScanDone}
          scan your device storage once to index your local music collection. new tracks added later are detected automatically.
        {:else}
          choose a music folder or open local audio files to start listening.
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
</div>

<script lang="ts">
  import { DotsThreeVertical, MagnifyingGlass, User, X } from 'phosphor-svelte';
  import Artwork from '../../lib/Artwork.svelte';
  import DotMatrixText from '../../lib/DotMatrixText.svelte';
  import LiquidThemeToggle from '../../lib/LiquidThemeToggle.svelte';
  import MoteLogo from '../../lib/MoteLogo.svelte';
  import MoteWave from '../../lib/MoteWave.svelte';
  import SongRow from '../../lib/SongRow.svelte';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { player } from '../../state/playback.svelte';
  import { search } from '../../state/search.svelte';
  import { selection } from '../../state/selection.svelte';
  import { theme } from '../../state/theme.svelte';
  import { searchCategories } from '../../state/types';
</script>

<!-- TAB 03: SEARCH (LOCAL MUSIC ONLY) -->
<div class="search-screen">
  <header class="page-header">
    <div class="page-header-left">
      <h1>search</h1>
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
      <button type="button" class="icon-button-ghost" aria-label="Search options" onclick={() => dialogs.menuSheetOpen = true}>
        <DotsThreeVertical size={22} weight="bold" />
      </button>
    </div>
  </header>

  <label class="search-box">
    <MagnifyingGlass size={18} weight="regular" />
    <input
      type="search"
      bind:this={search.searchInput}
      placeholder="search songs, artists, albums..."
      bind:value={search.query}
      oncompositionstart={() => search.searchComposing = true}
      oncompositionend={() => search.searchComposing = false}
      onkeydown={(e) => {
        if (e.key === 'Enter' && search.query.trim()) {
          search.recordRecentSearch(search.query);
        }
      }}
    />
    {#if search.query}
      <button type="button" aria-label="Clear search" onclick={() => { search.query = ''; search.searchInput?.focus(); }}>
        <X size={18} weight="regular" />
      </button>
    {/if}
  </label>

  {#if search.query.trim()}
    <div class="search-filters" role="tablist" aria-label="Search result categories">
      {#each searchCategories as cat (cat)}
        <button
          type="button"
          role="tab"
          class="filter-pill"
          class:active={search.searchCategory === cat}
          aria-selected={search.searchCategory === cat}
          onclick={() => search.searchCategory = cat}
        >
          {cat.toLowerCase()}
        </button>
      {/each}
    </div>
  {/if}

  {#if search.searchBusy}
    <div class="search-linear-progress" role="status" aria-label="Searching local music"></div>
  {/if}

  {#if search.searchMessage}
    <p class="inline-message" role="alert">{search.searchMessage}</p>
  {/if}

  {#if !search.query.trim()}
    {#if search.recentSearches.length > 0}
      <section class="recent-searches" aria-label="Recent searches">
        <div class="section-heading">
          <h2>recent searches</h2>
          <button type="button" class="section-heading-action" onclick={search.clearRecentSearches}>
            <span>clear</span>
          </button>
        </div>
        <div class="recent-search-chips">
          {#each search.recentSearches as term (term)}
            <div class="recent-search-chip">
              <button
                type="button"
                class="recent-search-select"
                onclick={() => { search.query = term; search.searchInput?.focus(); }}
              >
                {term}
              </button>
              <button
                type="button"
                class="recent-search-remove"
                aria-label={`Remove ${term} from recent searches`}
                onclick={() => search.removeRecentSearch(term)}
              >
                <X size={12} weight="regular" />
              </button>
            </div>
          {/each}
        </div>
      </section>
    {:else}
      <div class="search-hero-card">
        <div class="search-hero-top">
          <span>Indexed local library</span>
          <MoteLogo size={22} />
        </div>
        <div class="search-hero-mid">
          <DotMatrixText value={library.libraryStatsData?.trackCount ?? library.songs.length} height={28} color={theme.themeMode === 'light' ? '#141816' : '#E5EBE7'} unit="°" />
          <MoteWave playing={player.playback?.playing ?? false} motionReduced={theme.motionReduced} className="cobalt-wave" />
        </div>
        <p class="search-hero-sub">Search songs, albums and artists across your offline collection.</p>
      </div>
    {/if}
  {:else}
    {@const showSongs = (search.searchCategory === 'All' || search.searchCategory === 'Songs') && search.searchResults.length > 0}
    {@const showAlbums = (search.searchCategory === 'All' || search.searchCategory === 'Albums') && search.searchAlbumMatches.length > 0}
    {@const showArtists = (search.searchCategory === 'All' || search.searchCategory === 'Artists') && search.searchArtistMatches.length > 0}
    {#if !search.searchBusy && !showSongs && !showAlbums && !showArtists}
      <div class="center-empty">
        <MagnifyingGlass size={28} weight="light" />
        <h2>no results found</h2>
        <p>no local music matched “{search.query.trim()}”.</p>
      </div>
    {:else}
      <div class="search-results-fade">
        {#if showSongs}
          <div class="section-heading"><h2>songs</h2></div>
          <div class="song-list">
            {#each search.searchResults as song (song.id)}
              <SongRow
                {song}
                active={player.activeTrackId === song.id}
                isPlaying={player.activeTrackId === song.id && player.isPlaybackPlaying}
                pending={library.favoritePendingSet.has(song.id)}
                queuePending={library.queueAdding}
                selectionMode={selection.selectionKind === 'songs'}
                selected={selection.selectedSongIdSet.has(String(song.id))}
                onLongPress={() => selection.enterSelection('songs', String(song.id))}
                onPlay={(id) => {
                  if (selection.selectionKind === 'songs') {
                    selection.toggleSelection('songs', String(id));
                    return;
                  }
                  search.recordRecentSearch(search.query);
                  void player.playSearchTrack(id);
                }}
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
          {#if search.moreSearch}
            <button type="button" class="secondary-btn load-more" onclick={() => search.performSearch(search.query.trim(), search.searchSequence, true)}>
              more results
            </button>
          {/if}
        {/if}

        {#if showAlbums}
          <div class="section-heading"><h2>albums</h2></div>
          <div class="collection-list">
            {#each search.searchAlbumMatches as album (`${album.title}\0${album.artist ?? ''}`)}
              <button type="button" class="collection-row" onclick={() => { nav.pushNavSnapshot(); nav.tab = 'Library'; nav.libraryCategory = 'Albums'; void library.openAlbum(album, false); }}>
                <span class="collection-row-art">
                  <Artwork id={album.coverTrackId} className="player-art-image" iconSize={18} />
                </span>
                <span class="collection-meta">
                  <strong dir="auto">{album.title}</strong>
                  <small dir="auto">{album.artist || 'unknown artist'} · {album.trackCount} songs</small>
                </span>
                <span class="result-type-badge">album</span>
              </button>
            {/each}
          </div>
        {/if}

        {#if showArtists}
          <div class="section-heading"><h2>artists</h2></div>
          <div class="collection-list">
            {#each search.searchArtistMatches as artist (artist.name)}
              <button type="button" class="collection-row" onclick={() => { nav.pushNavSnapshot(); nav.tab = 'Library'; nav.libraryCategory = 'Artists'; void library.openArtist(artist, false); }}>
                <span class="artist-avatar" style="width:44px;height:44px;background:var(--mote-surface);border:1px solid var(--mote-border);">
                  <User size={18} weight="regular" />
                </span>
                <span class="collection-meta">
                  <strong dir="auto">{artist.name}</strong>
                  <small>{artist.albumCount} albums · {artist.trackCount} songs</small>
                </span>
                <span class="result-type-badge">artist</span>
              </button>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  {/if}
</div>

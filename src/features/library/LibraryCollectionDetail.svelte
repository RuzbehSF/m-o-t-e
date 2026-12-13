<script lang="ts">
  import { flip } from 'svelte/animate';
  import { CaretDown, CaretUp, Play, Shuffle, Trash, User, X } from 'phosphor-svelte';
  import { setShuffle } from '../../lib/audio';
  import { playAlbum, playPlaylist } from '../../lib/library';
  import { listReorderGesture } from '../../lib/ui-actions';
  import ArtistAlbums from '../../lib/ArtistAlbums.svelte';
  import Artwork from '../../lib/Artwork.svelte';
  import PlaylistCover from '../../lib/PlaylistCover.svelte';
  import SongRow from '../../lib/SongRow.svelte';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { player } from '../../state/playback.svelte';
  import { selection } from '../../state/selection.svelte';
  import { theme } from '../../state/theme.svelte';
  import { COVER_PRESETS } from '../../state/types';
</script>

{#if library.selectedAlbum}
  {@const album = library.selectedAlbum}
  <div class="collection-hero">
    <div class="collection-art-large">
      <Artwork id={album.coverTrackId} className="player-art-image" iconSize={34} />
    </div>
    <div class="collection-copy">
      <p class="eyebrow">album</p>
      <h3 dir="auto">{album.title}</h3>
      <p dir="auto">
        {album.artist || 'unknown artist'} · {album.trackCount} {album.trackCount === 1 ? 'song' : 'songs'}{album.year ? ` · ${album.year}` : ''}
      </p>
    </div>
  </div>
  <div class="collection-hero-actions">
    <button type="button" class="primary-btn" disabled={!library.collectionTracks.length} onclick={() => library.collectionTracks[0] && player.playCollectionTrack(library.collectionTracks[0].id)}>
      <Play size={15} weight="fill" /><span>play all</span>
    </button>
    <button type="button" class="secondary-btn" disabled={!library.collectionTracks.length} onclick={player.playCollectionShuffled}>
      <Shuffle size={15} weight="regular" /><span>shuffle</span>
    </button>
  </div>
  <div class="song-list">
    {#each library.collectionTracks as song, i (song.id)}
      <SongRow
        {song}
        indexLabel={String(song.trackNumber ?? i + 1)}
        active={player.activeTrackId === song.id}
        isPlaying={player.activeTrackId === song.id && player.isPlaybackPlaying}
        pending={library.favoritePendingSet.has(song.id)}
        queuePending={library.queueAdding}
        selectionMode={selection.selectionKind === 'songs'}
        selected={selection.selectedSongIdSet.has(String(song.id))}
        onLongPress={() => selection.enterSelection('songs', String(song.id))}
        onPlay={(id) => selection.selectionKind === 'songs' ? selection.toggleSelection('songs', String(id)) : player.playCollectionTrack(id)}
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
  {#if library.moreCollectionTracks}
    <button type="button" class="secondary-btn load-more" disabled={library.collectionBusy} onclick={library.loadMoreCollectionTracks}>
      load more tracks
    </button>
  {/if}

{:else if library.selectedArtist}
  {@const artist = library.selectedArtist}
  <div class="collection-hero">
    <span class="artist-avatar" style="width:72px;height:72px;background:var(--mote-surface);border:1px solid var(--mote-border);">
      <User size={28} weight="regular" />
    </span>
    <div class="collection-copy">
      <p class="eyebrow">artist</p>
      <h3 dir="auto">{artist.name}</h3>
      <p>{artist.albumCount} albums · {artist.trackCount} songs</p>
    </div>
  </div>
  <div class="collection-hero-actions">
    <button type="button" class="primary-btn" disabled={!library.collectionTracks.length} onclick={() => library.collectionTracks[0] && player.playCollectionTrack(library.collectionTracks[0].id)}>
      <Play size={15} weight="fill" /><span>play</span>
    </button>
    <button type="button" class="secondary-btn" disabled={!library.collectionTracks.length} onclick={player.playCollectionShuffled}>
      <Shuffle size={15} weight="regular" /><span>shuffle</span>
    </button>
  </div>
  <ArtistAlbums
    artistName={artist.name}
    tracks={library.collectionTracks}
    onPlayAlbum={(albumTitle, startId) => { void playAlbum(albumTitle, artist.name ?? null, startId); void player.refreshPlayback(true); }}
  />
  <div class="song-list">
    {#each library.collectionTracks as song (song.id)}
      <SongRow
        {song}
        active={player.activeTrackId === song.id}
        isPlaying={player.activeTrackId === song.id && player.isPlaybackPlaying}
        pending={library.favoritePendingSet.has(song.id)}
        queuePending={library.queueAdding}
        selectionMode={selection.selectionKind === 'songs'}
        selected={selection.selectedSongIdSet.has(String(song.id))}
        onLongPress={() => selection.enterSelection('songs', String(song.id))}
        onPlay={(id) => selection.selectionKind === 'songs' ? selection.toggleSelection('songs', String(id)) : player.playCollectionTrack(id)}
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

{:else if library.selectedPlaylist}
  {@const playlist = library.selectedPlaylist}
  <div class="collection-hero">
    <button
      type="button"
      class="collection-art-large"
      style="padding:0;"
      aria-label="Change playlist cover style"
      onclick={() => library.coverPickerOpen = !library.coverPickerOpen}
    >
      <PlaylistCover
        choice={library.playlistCovers[String(playlist.id)] ?? 'default'}
        trackId={library.playlistItems[0]?.trackId ?? null}
        large
      />
    </button>
    <div class="collection-copy">
      <p class="eyebrow">playlist</p>
      <h3 dir="auto">{playlist.name}</h3>
      <p>{playlist.trackCount} {playlist.trackCount === 1 ? 'song' : 'songs'}</p>
    </div>
  </div>

  {#if library.coverPickerOpen}
    <div class="filter-pills" style="margin-top:12px;flex-wrap:wrap;">
      {#each COVER_PRESETS as preset (preset.value)}
        <button
          type="button"
          class="filter-pill"
          class:active={(library.playlistCovers[String(playlist.id)] ?? 'default') === preset.value}
          onclick={() => library.setPlaylistCoverPreset(preset.value)}
        >
          {preset.label}
        </button>
      {/each}
    </div>
  {/if}

  <form class="playlist-form" onsubmit={(e) => { e.preventDefault(); void library.savePlaylist(); }}>
    <input type="text" placeholder="rename playlist" bind:value={library.playlistName} />
    <button type="submit" class="primary-btn" disabled={library.playlistBusy || !library.playlistName.trim()}>save</button>
    <button type="button" class="secondary-btn" aria-label="Delete playlist" onclick={library.deleteCurrentPlaylist}>
      <Trash size={16} weight="regular" />
    </button>
  </form>

  <div class="collection-hero-actions">
    <button
      type="button"
      class="primary-btn"
      disabled={!library.playlistItems.length}
      onclick={() => playPlaylist(playlist.id, null).then(() => player.refreshPlayback(true))}
    >
      <Play size={15} weight="fill" /><span>play</span>
    </button>
    <button
      type="button"
      class="secondary-btn"
      disabled={!library.playlistItems.length}
      onclick={async () => {
        if (!library.playlistItems.length) return;
        const rand = library.playlistItems[Math.floor(Math.random() * library.playlistItems.length)];
        await playPlaylist(playlist.id, rand.id);
        await setShuffle(true);
        await player.refreshPlayback(true);
      }}
    >
      <Shuffle size={15} weight="regular" /><span>shuffle</span>
    </button>
  </div>

  <p class="sr-only" aria-live="polite">{library.playlistOrderAnnouncement}</p>
  {#if library.playlistMessage}<p class="inline-message">{library.playlistMessage}</p>{/if}

  <div style="margin-top:12px;">
    {#each library.playlistItems as item, idx (item.id)}
      <div class="playlist-row" animate:flip={{ duration: theme.motionReduced ? 0 : 140 }} use:listReorderGesture={(steps) => void library.movePlaylistEntryBy(item, steps)}>
        <span class="queue-number">{idx + 1}</span>
        <button
          type="button"
          class="playlist-open"
          dir="auto"
          disabled={!item.available}
          onclick={() => playPlaylist(playlist.id, item.id).then(() => player.refreshPlayback(true))}
        >
          {item.title}
        </button>
        <button type="button" class="playlist-move" aria-label={`Move ${item.title} up`} disabled={idx === 0 || library.playlistBusy} onclick={() => library.movePlaylistEntryBy(item, -1)}>
          <CaretUp size={15} weight="regular" />
        </button>
        <button type="button" class="playlist-move" aria-label={`Move ${item.title} down`} disabled={idx === library.playlistItems.length - 1 || library.playlistBusy} onclick={() => library.movePlaylistEntryBy(item, 1)}>
          <CaretDown size={15} weight="regular" />
        </button>
        <button type="button" class="playlist-move" aria-label={`Remove ${item.title}`} disabled={library.playlistBusy} onclick={() => library.removeFromPlaylist(item)}>
          <X size={15} weight="regular" />
        </button>
      </div>
    {/each}
  </div>
{/if}

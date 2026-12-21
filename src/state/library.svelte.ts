import { SvelteSet } from 'svelte/reactivity';
import { nativeAudioAvailable } from '../lib/audio';
import { clearArtworkCache } from '../lib/artwork';
import {
  appendLibraryTrack,
  autoSyncLibrary,
  clearPlaybackHistory,
  createPlaylist,
  deletePlaylist,
  getAlbums,
  getAlbumTracks,
  getArtists,
  getArtistTracks,
  getFolderSources,
  getLibraryHealth,
  getLibraryStats,
  getLibraryTracks,
  getRecentlyPlayedTracks,
  getUserPreference,
  listPlaylistItems,
  listPlaylists,
  movePlaylistItem,
  readSortPreference,
  rebuildLibraryIndex,
  removeFolderSource,
  removePlaylistItem,
  renamePlaylist,
  rescanRegisteredFolders,
  saveSortPreference,
  scanFolder,
  scanLibrary,
  setFavorite,
  setUserPreference,
  shareTracks,
  type FolderSource,
  type LibraryAlbum,
  type LibraryArtist,
  type LibraryHealthReport,
  type LibraryStats,
  type LibraryTrack,
  type Playlist,
  type PlaylistItem,
  type TrackSort,
} from '../lib/library';
import { nav } from './navigation.svelte';
import { player } from './playback.svelte';
import { search } from './search.svelte';
import { theme } from './theme.svelte';
import {
  nativeOnlyNotice,
  PLAYLIST_PAGE_SIZE,
  type AlbumSort,
  type ArtistSort,
  type PlaylistSort,
  type SongSortChoice,
} from './types';

const textCollator = new Intl.Collator(undefined, { sensitivity: 'base' });

export function formatLibraryDuration(ms: number) {
  const mins = Math.floor(ms / 60_000);
  const hrs = Math.floor(mins / 60);
  if (hrs > 0) return `${hrs}h ${mins % 60}m`;
  return `${mins}m`;
}

class LibraryStore {
  songs = $state<LibraryTrack[]>([]);
  moreSongs = $state(false);
  songsFilterFavorites = $state(false);
  sort = $state<TrackSort>(readSortPreference());
  songSortChoice = $state<SongSortChoice>(readSortPreference());
  libraryBusy = $state(false);
  libraryInitialized = $state(false);
  libraryMessage = $state('');
  scanning = $state(false);
  recentlyPlayed = $state<LibraryTrack[]>([]);
  favoriteRevision = 0;

  initialScanDone = $state(typeof localStorage !== 'undefined' && localStorage.getItem('mote-initial-scan-done') === 'true');
  autoSyncInFlight = false;
  lastBackgroundSyncAt = 0;
  recentlyPlayedFetchedAt = 0;
  private recentlyPlayedTimer: number | null = null;

  albums = $state<LibraryAlbum[]>([]);
  moreAlbums = $state(false);
  albumSort = $state<AlbumSort>((typeof localStorage !== 'undefined' && localStorage.getItem('mote-albums-sort') as AlbumSort) || 'title');
  artists = $state<LibraryArtist[]>([]);
  moreArtists = $state(false);
  artistSort = $state<ArtistSort>((typeof localStorage !== 'undefined' && localStorage.getItem('mote-artists-sort') as ArtistSort) || 'name');
  playlists = $state<Playlist[]>([]);
  playlistSort = $state<PlaylistSort>((typeof localStorage !== 'undefined' && localStorage.getItem('mote-playlists-sort') as PlaylistSort) || 'name');
  playlistCovers = $state<Record<string, string>>({});

  selectedAlbum = $state<LibraryAlbum | null>(null);
  selectedArtist = $state<LibraryArtist | null>(null);
  selectedPlaylist = $state<Playlist | null>(null);
  collectionTracks = $state<LibraryTrack[]>([]);
  moreCollectionTracks = $state(false);
  collectionBusy = $state(false);
  collectionDetailRevision = 0;

  playlistName = $state('');
  playlistItems = $state<PlaylistItem[]>([]);
  morePlaylistItems = $state(false);
  playlistBusy = $state(false);
  playlistMessage = $state('');
  playlistOrderAnnouncement = $state('');
  playlistLoadRevision = 0;
  coverPickerOpen = $state(false);

  folderSources = $state<FolderSource[]>([]);
  folderSourceMessage = $state('');
  removingFolderSourceId = $state<number | null>(null);
  libraryStatsData = $state<LibraryStats | null>(null);
  healthReport = $state<LibraryHealthReport | null>(null);

  readonly favoritePendingSet = new SvelteSet<number>();
  queueAdding = $state(false);

  displayedAlbums = $derived.by(() => {
    const list = [...this.albums];
    if (this.albumSort === 'artist') list.sort((a, b) => textCollator.compare(a.artist || '', b.artist || ''));
    else if (this.albumSort === 'year') list.sort((a, b) => (b.year ?? 0) - (a.year ?? 0));
    else if (this.albumSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else list.sort((a, b) => textCollator.compare(a.title, b.title));
    return list;
  });

  displayedArtists = $derived.by(() => {
    const list = [...this.artists];
    if (this.artistSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else if (this.artistSort === 'albums') list.sort((a, b) => b.albumCount - a.albumCount);
    else list.sort((a, b) => textCollator.compare(a.name, b.name));
    return list;
  });

  displayedPlaylists = $derived.by(() => {
    const list = [...this.playlists];
    if (this.playlistSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else if (this.playlistSort === 'recent') list.sort((a, b) => b.id - a.id);
    else list.sort((a, b) => textCollator.compare(a.name, b.name));
    return list;
  });

  displayedSongs = $derived.by(() => {
    if (this.songSortChoice === 'played' && this.recentlyPlayed.length > 0) {
      const recentIds = new Set(this.recentlyPlayed.map(r => r.id));
      const base = [...this.recentlyPlayed, ...this.songs.filter(s => !recentIds.has(s.id))];
      return this.songsFilterFavorites ? base.filter(s => s.favorite) : base;
    }
    return this.songsFilterFavorites ? this.songs.filter(s => s.favorite) : this.songs;
  });

  recentlyAdded = $derived.by(() => {
    if (!this.songs.length) return [];
    return [...this.songs].sort((a, b) => b.id - a.id).slice(0, 8);
  });

  derivedAlbumCount = $derived.by(() => {
    if (this.libraryStatsData?.albumCount) return this.libraryStatsData.albumCount;
    if (this.albums.length) return this.albums.length;
    return new Set(this.songs.map(s => (s.album || '').trim().toLowerCase()).filter(Boolean)).size;
  });

  derivedArtistCount = $derived.by(() => {
    if (this.libraryStatsData?.artistCount) return this.libraryStatsData.artistCount;
    if (this.artists.length) return this.artists.length;
    return new Set(this.songs.map(s => (s.artist || '').trim().toLowerCase()).filter(Boolean)).size;
  });

  derivedTotalDurationMs = $derived.by(() => {
    if (this.libraryStatsData?.totalDurationMs) return this.libraryStatsData.totalDurationMs;
    return this.songs.reduce((sum, s) => sum + (s.durationMs || 0), 0);
  });

  loadSongs = async () => {
    if (!nativeAudioAvailable || this.libraryBusy) return;
    this.libraryBusy = true;
    const revision = this.favoriteRevision;
    try {
      const all: LibraryTrack[] = [];
      let offset = 0;
      while (all.length < 10_000) {
        const page = await getLibraryTracks(offset, this.songsFilterFavorites, this.sort);
        if (revision !== this.favoriteRevision) return;
        all.push(...page);
        if (page.length < 100) break;
        offset += page.length;
      }
      this.songs = all;
      this.moreSongs = false;
      if (nav.tab === 'Library' && nav.libraryCategory === 'Songs') {
        nav.contentElement?.scrollTo({ top: 0, behavior: 'auto' });
      }
      if (this.songs.length > 0 && !this.initialScanDone) {
        this.markInitialScanComplete();
      }
    } catch (error) {
      this.libraryMessage = String(error);
    } finally {
      this.libraryBusy = false;
      this.libraryInitialized = true;
    }
  };

  loadRecentlyPlayed = async () => {
    if (!nativeAudioAvailable) return;
    try {
      this.recentlyPlayed = (await getRecentlyPlayedTracks(0)).slice(0, 12);
      this.recentlyPlayedFetchedAt = Date.now();
    } catch {}
  };

  scheduleRecentlyPlayedRefresh = () => {
    if (!nativeAudioAvailable) return;
    const now = Date.now();
    if (this.recentlyPlayed.length > 0 && now - this.recentlyPlayedFetchedAt < 4000) return;
    if (this.recentlyPlayedTimer !== null) window.clearTimeout(this.recentlyPlayedTimer);
    this.recentlyPlayedTimer = window.setTimeout(() => {
      this.recentlyPlayedTimer = null;
      void this.loadRecentlyPlayed();
    }, 140);
  };

  loadStats = async () => {
    if (!nativeAudioAvailable) return;
    try { this.libraryStatsData = await getLibraryStats(); } catch {}
  };

  loadFolderSources = async () => {
    if (!nativeAudioAvailable) return;
    try { this.folderSources = await getFolderSources(); } catch {}
  };

  loadLibraryHealth = async () => {
    if (!nativeAudioAvailable) return;
    try { this.healthReport = await getLibraryHealth(); } catch {}
  };

  refreshPlaylists = async () => {
    if (!nativeAudioAvailable) { this.playlists = []; return; }
    this.playlists = await listPlaylists();
    if (this.selectedPlaylist) {
      const updated = this.playlists.find(p => p.id === this.selectedPlaylist?.id);
      if (updated) this.selectedPlaylist = { ...this.selectedPlaylist, ...updated };
    }
  };

  loadPlaylistCoverPreferences = async () => {
    try {
      const raw = await getUserPreference('playlist-covers-v1');
      if (!raw) return;
      const parsed = JSON.parse(raw);
      if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
        const mapped: Record<string, string> = {};
        for (const [k, v] of Object.entries(parsed)) {
          if (/^\d+$/.test(k) && typeof v === 'string') {
            if (v === 'wave') mapped[k] = 'mote';
            else if (v === 'slate') mapped[k] = 'charcoal';
            else if (v === 'paper') mapped[k] = 'ivory';
            else if (/^(default|mote|charcoal|ivory|track:\d+)$/.test(v)) mapped[k] = v;
          }
        }
        this.playlistCovers = mapped;
      }
    } catch {}
  };

  setPlaylistCoverPreset = async (choice: string) => {
    if (!this.selectedPlaylist) return;
    try {
      const next = { ...this.playlistCovers, [String(this.selectedPlaylist.id)]: choice };
      await setUserPreference('playlist-covers-v1', JSON.stringify(next));
      this.playlistCovers = next;
      this.coverPickerOpen = false;
    } catch (error) {
      this.playlistMessage = String(error);
    }
  };

  openAlbum = async (album: LibraryAlbum, recordHistory = true) => {
    if (recordHistory) nav.pushNavSnapshot();
    const rev = ++this.collectionDetailRevision;
    this.selectedArtist = null;
    this.selectedPlaylist = null;
    this.selectedAlbum = album;
    this.collectionBusy = true;
    this.collectionTracks = [];
    this.moreCollectionTracks = false;
    nav.contentElement?.scrollTo({ top: 0, behavior: 'auto' });
    try {
      const all: LibraryTrack[] = [];
      let offset = 0;
      while (all.length < 10_000) {
        const page = await getAlbumTracks(album.title, album.artist ?? null, offset);
        if (rev !== this.collectionDetailRevision) return;
        all.push(...page);
        if (page.length < 200) break;
        offset += page.length;
      }
      this.collectionTracks = all;
      this.moreCollectionTracks = false;
    } catch (error) {
      if (rev === this.collectionDetailRevision) this.libraryMessage = String(error);
    } finally {
      if (rev === this.collectionDetailRevision) this.collectionBusy = false;
    }
  };

  openArtist = async (artist: LibraryArtist, recordHistory = true) => {
    if (recordHistory) nav.pushNavSnapshot();
    const rev = ++this.collectionDetailRevision;
    this.selectedAlbum = null;
    this.selectedPlaylist = null;
    this.selectedArtist = artist;
    this.collectionBusy = true;
    this.collectionTracks = [];
    this.moreCollectionTracks = false;
    nav.contentElement?.scrollTo({ top: 0, behavior: 'auto' });
    try {
      const all: LibraryTrack[] = [];
      let offset = 0;
      while (all.length < 10_000) {
        const page = await getArtistTracks(artist.name, offset);
        if (rev !== this.collectionDetailRevision) return;
        all.push(...page);
        if (page.length < 200) break;
        offset += page.length;
      }
      this.collectionTracks = all;
      this.moreCollectionTracks = false;
    } catch (error) {
      if (rev === this.collectionDetailRevision) this.libraryMessage = String(error);
    } finally {
      if (rev === this.collectionDetailRevision) this.collectionBusy = false;
    }
  };

  loadMoreCollectionTracks = async () => {
    if (this.collectionBusy || !this.moreCollectionTracks) return;
    const rev = this.collectionDetailRevision;
    this.collectionBusy = true;
    try {
      const page = this.selectedAlbum
        ? await getAlbumTracks(this.selectedAlbum.title, this.selectedAlbum.artist ?? null, this.collectionTracks.length)
        : this.selectedArtist
          ? await getArtistTracks(this.selectedArtist.name, this.collectionTracks.length)
          : [];
      if (rev !== this.collectionDetailRevision) return;
      this.collectionTracks = [...this.collectionTracks, ...page];
      this.moreCollectionTracks = page.length === 200;
    } finally {
      if (rev === this.collectionDetailRevision) this.collectionBusy = false;
    }
  };

  openPlaylist = async (playlist: Playlist, recordHistory = true) => {
    if (recordHistory) nav.pushNavSnapshot();
    const rev = ++this.playlistLoadRevision;
    this.selectedAlbum = null;
    this.selectedArtist = null;
    this.selectedPlaylist = playlist;
    this.playlistName = playlist.name;
    this.playlistItems = [];
    this.coverPickerOpen = false;
    this.playlistBusy = true;
    this.playlistMessage = '';
    nav.contentElement?.scrollTo({ top: 0, behavior: 'auto' });
    try {
      const items = await listPlaylistItems(playlist.id, 0, PLAYLIST_PAGE_SIZE);
      if (rev !== this.playlistLoadRevision) return;
      this.playlistItems = items;
      this.morePlaylistItems = items.length < playlist.trackCount;
    } catch (error) {
      if (rev === this.playlistLoadRevision) this.playlistMessage = String(error);
    } finally {
      if (rev === this.playlistLoadRevision) this.playlistBusy = false;
    }
  };

  refreshVisiblePlaylistItems = async () => {
    if (!this.selectedPlaylist) return;
    const pid = this.selectedPlaylist.id;
    const count = Math.max(PLAYLIST_PAGE_SIZE, this.playlistItems.length);
    const items = await listPlaylistItems(pid, 0, count);
    if (this.selectedPlaylist?.id !== pid) return;
    this.playlistItems = items;
    this.morePlaylistItems = items.length < this.selectedPlaylist.trackCount;
  };

  savePlaylist = async () => {
    if (!nativeAudioAvailable) { this.playlistMessage = nativeOnlyNotice; return; }
    if (this.playlistBusy || !this.playlistName.trim()) return;
    this.playlistBusy = true;
    this.playlistMessage = '';
    try {
      if (this.selectedPlaylist) {
        await renamePlaylist(this.selectedPlaylist.id, this.playlistName);
        this.selectedPlaylist = { ...this.selectedPlaylist, name: this.playlistName.trim() };
      } else {
        await createPlaylist(this.playlistName);
        this.playlistName = '';
      }
      await this.refreshPlaylists();
    } catch (error) {
      this.playlistMessage = String(error);
    } finally {
      this.playlistBusy = false;
    }
  };

  deleteCurrentPlaylist = async () => {
    if (!this.selectedPlaylist || this.playlistBusy || !window.confirm(`Delete "${this.selectedPlaylist.name}"? Your audio files will remain untouched.`)) return;
    this.playlistBusy = true;
    try {
      await deletePlaylist(this.selectedPlaylist.id);
      this.selectedPlaylist = null;
      this.playlistItems = [];
      this.playlistName = '';
      await this.refreshPlaylists();
    } catch (error) {
      this.playlistMessage = String(error);
    } finally {
      this.playlistBusy = false;
    }
  };

  movePlaylistEntryBy = async (item: PlaylistItem, steps: number) => {
    if (!this.selectedPlaylist || this.playlistBusy) return;
    const pid = this.selectedPlaylist.id;
    const dir = Math.sign(steps);
    const count = Math.min(20, Math.abs(Math.trunc(steps)));
    if (!dir || !count) return;
    this.playlistBusy = true;
    let moved = 0;
    try {
      for (let i = 0; i < count; i++) {
        if (this.selectedPlaylist?.id !== pid) break;
        if (!(await movePlaylistItem(pid, item.id, dir > 0))) break;
        moved++;
      }
      await this.refreshVisiblePlaylistItems();
      this.playlistOrderAnnouncement = moved ? `Moved ${item.title}.` : `${item.title} cannot move further.`;
    } catch (error) {
      this.playlistMessage = String(error);
    } finally {
      this.playlistBusy = false;
    }
  };

  removeFromPlaylist = async (item: PlaylistItem) => {
    if (!this.selectedPlaylist || this.playlistBusy) return;
    this.playlistBusy = true;
    try {
      await removePlaylistItem(this.selectedPlaylist.id, item.id);
      await this.refreshPlaylists();
      await this.refreshVisiblePlaylistItems();
    } catch (error) {
      this.playlistMessage = String(error);
    } finally {
      this.playlistBusy = false;
    }
  };

  markInitialScanComplete = () => {
    this.initialScanDone = true;
    try {
      localStorage.setItem('mote-initial-scan-done', 'true');
      localStorage.setItem('mote-onboarded', 'true');
    } catch {}
  };

  runBackgroundStorageSync = async (force = false) => {
    if (!nativeAudioAvailable || !this.initialScanDone || this.scanning || this.autoSyncInFlight || this.removingFolderSourceId !== null || theme.documentHidden) return;
    const now = Date.now();
    if (!force && this.lastBackgroundSyncAt > 0 && now - this.lastBackgroundSyncAt < 120_000) return;
    this.autoSyncInFlight = true;
    this.lastBackgroundSyncAt = now;
    try {
      const [mediaCount] = await Promise.all([
        autoSyncLibrary().catch(() => null),
        rescanRegisteredFolders().catch(() => 0),
      ]);
      if (mediaCount !== null) {
        const prevTopId = this.songs[0]?.id;
        const prevLen = this.songs.length;
        await this.loadSongs();
        if (this.songs.length !== prevLen || this.songs[0]?.id !== prevTopId) {
          this.albums = await getAlbums().catch(() => this.albums);
          this.artists = await getArtists().catch(() => this.artists);
          void this.loadStats();
        }
      }
    } finally {
      this.autoSyncInFlight = false;
    }
  };

  scanMusic = async () => {
    if (!nativeAudioAvailable) {
      this.libraryMessage = nativeOnlyNotice;
      if (theme.onboardingOpen) theme.onboardingError = this.libraryMessage;
      return;
    }
    if (this.scanning || this.removingFolderSourceId !== null) return;
    this.scanning = true;
    this.libraryMessage = '';
    theme.onboardingError = '';
    try {
      const count = await scanLibrary();
      if (count > 0) clearArtworkCache();
      await Promise.allSettled([this.loadSongs(), this.loadRecentlyPlayed(), this.loadStats()]);
      if (nativeAudioAvailable) {
        this.albums = await getAlbums().catch(() => this.albums);
        this.artists = await getArtists().catch(() => this.artists);
      }
      if (count > 0 || this.songs.length > 0) {
        this.markInitialScanComplete();
      }
      if (theme.onboardingOpen) {
        theme.onboardingScanDone = true;
      } else {
        nav.settings = false;
        nav.tab = 'Library';
        nav.libraryCategory = 'Songs';
      }
      if (count === 0) this.libraryMessage = this.songs.length ? 'No new audio files found.' : 'No local music found on this device.';
    } catch (error) {
      this.libraryMessage = String(error);
      if (theme.onboardingOpen) theme.onboardingError = this.libraryMessage;
    } finally {
      this.scanning = false;
    }
  };

  scanFolderMusic = async () => {
    if (!nativeAudioAvailable) {
      this.libraryMessage = nativeOnlyNotice;
      if (theme.onboardingOpen) theme.onboardingError = this.libraryMessage;
      return;
    }
    if (this.scanning || this.removingFolderSourceId !== null) return;
    this.scanning = true;
    this.libraryMessage = '';
    theme.onboardingError = '';
    try {
      const count = await scanFolder();
      if (count === null || count === undefined) return;
      clearArtworkCache();
      await Promise.allSettled([this.loadSongs(), this.loadFolderSources(), this.loadRecentlyPlayed(), this.loadStats()]);
      if (nativeAudioAvailable) {
        this.albums = await getAlbums().catch(() => this.albums);
        this.artists = await getArtists().catch(() => this.artists);
      }
      if (count > 0 || this.songs.length > 0) {
        this.markInitialScanComplete();
      }
      if (theme.onboardingOpen) {
        theme.onboardingScanDone = true;
      } else {
        nav.settings = false;
        nav.tab = 'Library';
        nav.libraryCategory = 'Songs';
      }
      this.libraryMessage = count === 0 ? 'No audio files found in that folder.' : `Added ${count} audio files.`;
    } catch (error) {
      this.libraryMessage = String(error);
      if (theme.onboardingOpen) theme.onboardingError = this.libraryMessage;
    } finally {
      this.scanning = false;
    }
  };

  handleRescanFolders = async () => {
    if (!nativeAudioAvailable || this.scanning) return;
    this.scanning = true;
    this.folderSourceMessage = '';
    try {
      const count = await rescanRegisteredFolders();
      clearArtworkCache();
      await Promise.allSettled([this.loadSongs(), this.loadFolderSources(), this.loadStats(), this.loadRecentlyPlayed()]);
      this.folderSourceMessage = `Rescanned folders (${count} songs indexed).`;
    } catch (error) {
      this.folderSourceMessage = String(error);
    } finally {
      this.scanning = false;
    }
  };

  removeFolderMusicSource = async (source: FolderSource) => {
    if (!nativeAudioAvailable || this.scanning || this.libraryBusy || this.removingFolderSourceId !== null) return;
    if (!window.confirm(`Remove "${source.displayName}" from MOTE? Files on storage are untouched.`)) return;
    this.removingFolderSourceId = source.id;
    this.folderSourceMessage = '';
    try {
      const res = await removeFolderSource(source.id);
      clearArtworkCache();
      this.folderSources = await getFolderSources();
      await Promise.allSettled([this.loadSongs(), this.loadStats(), this.loadRecentlyPlayed()]);
      this.folderSourceMessage = res.grantCleanup.deferredCount > 0
        ? 'Folder removed; Android keeps access until queued playback finishes.'
        : 'Folder removed from your MOTE library.';
    } catch (error) {
      this.folderSourceMessage = String(error);
    } finally {
      this.removingFolderSourceId = null;
    }
  };

  handleClearHistory = async () => {
    if (!nativeAudioAvailable || !window.confirm('Clear playback history and recently played list?')) return;
    try {
      await clearPlaybackHistory();
      this.recentlyPlayed = [];
      player.showQueueNotice('Playback history cleared.');
    } catch (error) {
      player.playerError = String(error);
    }
  };

  handleRebuildIndex = async () => {
    if (!nativeAudioAvailable || !window.confirm('Reset library index and re-scan your device music?')) return;
    try {
      await rebuildLibraryIndex();
      clearArtworkCache();
      this.songs = [];
      this.albums = [];
      this.artists = [];
      this.recentlyPlayed = [];
      this.initialScanDone = false;
      try { localStorage.removeItem('mote-initial-scan-done'); } catch {}
      await this.scanMusic();
    } catch (error) {
      player.playerError = String(error);
    }
  };

  favoriteSong = async (song: LibraryTrack) => {
    if (this.favoritePendingSet.has(song.id)) return;
    const nextVal = !song.favorite;
    const updateList = (arr: LibraryTrack[]) => arr.map(t => t.id === song.id ? { ...t, favorite: nextVal } : t);
    this.songs = updateList(this.songs);
    this.recentlyPlayed = updateList(this.recentlyPlayed);
    this.collectionTracks = updateList(this.collectionTracks);
    search.searchResults = updateList(search.searchResults);
    if (!nativeAudioAvailable) return;
    this.favoritePendingSet.add(song.id);
    try {
      await setFavorite(song.id, nextVal);
    } catch (error) {
      player.playerError = String(error);
    } finally {
      this.favoritePendingSet.delete(song.id);
    }
  };

  addSongToQueue = async (song: LibraryTrack, playNext = false) => {
    if (!nativeAudioAvailable) {
      player.previewQueue = [...player.previewQueue, song];
      player.showQueueNotice(`Added "${song.title}" to queue.`);
      return;
    }
    if (this.queueAdding || !player.playback?.hasTrack) return;
    this.queueAdding = true;
    try {
      await appendLibraryTrack(song.id, playNext);
      player.showQueueNotice(playNext ? `Playing "${song.title}" next.` : `Added "${song.title}" to queue.`);
      await player.refreshPlayback(true);
    } catch (error) {
      player.playerError = String(error);
    } finally {
      this.queueAdding = false;
    }
  };

  shareTrackId = async (trackId: number | null | undefined) => {
    if (!trackId) return;
    if (!nativeAudioAvailable) {
      player.showQueueNotice('Sharing tracks is available in the installed MOTE Android app.');
      return;
    }
    try {
      await shareTracks([trackId]);
    } catch (error) {
      player.playerError = String(error);
    }
  };

  shareSong = async (song: LibraryTrack) => {
    await this.shareTrackId(song.id);
  };

  loadAllAlbums = async () => {
    if (!nativeAudioAvailable) return;
    const all: LibraryAlbum[] = [];
    let offset = 0;
    while (all.length < 10_000) {
      const page = await getAlbums(offset);
      all.push(...page);
      if (page.length < 100) break;
      offset += page.length;
    }
    this.albums = all;
    this.moreAlbums = false;
  };

  loadAllArtists = async () => {
    if (!nativeAudioAvailable) return;
    const all: LibraryArtist[] = [];
    let offset = 0;
    while (all.length < 10_000) {
      const page = await getArtists(offset);
      all.push(...page);
      if (page.length < 100) break;
      offset += page.length;
    }
    this.artists = all;
    this.moreArtists = false;
  };

  loadMoreAlbums = async () => {
    await this.loadAllAlbums();
  };

  loadMoreArtists = async () => {
    await this.loadAllArtists();
  };

  setSongSort = (choice: SongSortChoice) => {
    this.songSortChoice = choice;
    if (choice === 'played') {
      void this.loadRecentlyPlayed();
    } else {
      this.sort = choice;
      saveSortPreference(choice);
      void this.loadSongs();
    }
  };

  setAlbumSort = (next: AlbumSort) => {
    this.albumSort = next;
    try { localStorage.setItem('mote-albums-sort', next); } catch {}
  };

  setArtistSort = (next: ArtistSort) => {
    this.artistSort = next;
    try { localStorage.setItem('mote-artists-sort', next); } catch {}
  };

  setPlaylistSort = (next: PlaylistSort) => {
    this.playlistSort = next;
    try { localStorage.setItem('mote-playlists-sort', next); } catch {}
  };

  cleanup = () => {
    if (this.recentlyPlayedTimer !== null) {
      window.clearTimeout(this.recentlyPlayedTimer);
      this.recentlyPlayedTimer = null;
    }
  };
}

export const library = new LibraryStore();

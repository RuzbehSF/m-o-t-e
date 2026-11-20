<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import { flip } from 'svelte/animate';
  import {
    ArrowLeft,
    ArrowsClockwise,
    Books,
    CaretDown,
    CaretRight,
    CaretUp,
    DotsThreeVertical,
    DownloadSimple,
    FolderOpen,
    FolderPlus,
    Gear,
    Heart,
    Info,
    MagnifyingGlass,
    MusicNote,
    Pause,
    PencilSimple,
    Play,
    Playlist as PlaylistIcon,
    Plus,
    Queue,
    Repeat,
    RepeatOnce,
    Scan,
    Shuffle,
    SkipBack,
    SkipForward,
    SlidersHorizontal,
    Timer,
    Trash,
    UploadSimple,
    User,
    VinylRecord,
    X,
  } from 'phosphor-svelte';
  import {
    cancelSleepTimer,
    chooseAudio,
    clearQueue,
    formatTime,
    getCurrentArtwork,
    getPlaybackState,
    getQueuePage,
    moveQueueItem,
    nativeAudioAvailable,
    removeQueueItem,
    seekPlayback,
    selectQueueItem,
    setAudioEqualizer,
    setRepeatMode,
    setShuffle,
    setSleepTimer,
    skipNext,
    skipPrevious,
    togglePlayback,
    type PlaybackState,
    type QueueItem,
    type QueuePage,
  } from './lib/audio';
  import {
    addPlaylistTrack,
    appendLibraryTrack,
    clearPlaybackHistory,
    createPlaylist,
    deletePlaylist,
    deleteTrackFromDevice,
    exportUserData,
    getAlbums,
    getAlbumTracks,
    getArtists,
    getArtistTracks,
    getFolderSources,
    getLibraryHealth,
    getLibraryStats,
    getLibraryTracks,
    getRecentlyPlayedTracks,
    getTrackDetails,
    getTrackDetailsByUri,
    getUserPreference,
    importUserData,
    listPlaylistItems,
    listPlaylists,
    movePlaylistItem,
    playAlbum,
    playArtist,
    playLibraryQueue,
    playLibraryShuffled,
    playLibrarySorted,
    playPlaylist,
    playSearchResults,
    readSortPreference,
    rebuildLibraryIndex,
    recordListeningSession,
    removeFolderSource,
    removePlaylistItem,
    renamePlaylist,
    rescanRegisteredFolders,
    saveSortPreference,
    scanFolder,
    scanLibrary,
    searchAlbums,
    searchArtists,
    searchLibrary,
    searchPlaylists,
    searchTracks,
    setFavorite,
    setUserPreference,
    syncFolderGrants,
    syncPlaybackHistory,
    updateTrackMetadata,
    type FolderSource,
    type LibraryAlbum,
    type LibraryArtist,
    type LibraryHealthReport,
    type LibraryStats,
    type LibraryTrack,
    type Playlist,
    type PlaylistItem,
    type TrackDetails,
    type TrackMetadataUpdate,
    type TrackSort,
    type UserDataBackup,
  } from './lib/library';
  import MoteLogo from './lib/MoteLogo.svelte';
  import BottomNavigation, { type Tab } from './lib/BottomNavigation.svelte';
  import BrandArtworkFallback from './lib/BrandArtworkFallback.svelte';
  import Artwork from './lib/Artwork.svelte';
  import PlaylistCover from './lib/PlaylistCover.svelte';
  import SongRow from './lib/SongRow.svelte';
  import ProgressBar from './lib/ProgressBar.svelte';
  import PlayPauseIcon from './lib/PlayPauseIcon.svelte';
  import AudioVisualizer from './lib/AudioVisualizer.svelte';
  import ArtistDirectory from './lib/ArtistDirectory.svelte';
  import ArtistAlbums from './lib/ArtistAlbums.svelte';
  import CustomSelect, { type SelectOption } from './lib/CustomSelect.svelte';
  import WelcomeDialog from './lib/WelcomeDialog.svelte';
  import { clearArtworkCache, prepareArtwork } from './lib/artwork';
  import { readBrowserAudioMetadata, sanitizeTagText } from './lib/browser-audio-metadata';
  import { MAX_BACKUP_BYTES, parseBackup, summarizeBackup, type BackupSummary } from './lib/backup';
  import { animateSharedRect, EASING, isReducedMotion, MOTION_DURATION } from './lib/motion';
  import { isNativeFeatureUnavailable } from './lib/native-bridge';
  import { dialogFocus, listReorderGesture, sheetDismissGesture } from './lib/ui-actions';
  import { registerAndroidBack } from './lib/android-back';

  type LibraryCategory = 'Hub' | 'Songs' | 'Albums' | 'Artists' | 'Playlists';
  type AlbumSort = 'title' | 'artist' | 'year' | 'tracks';
  type ArtistSort = 'name' | 'tracks' | 'albums';
  type PlaylistSort = 'name' | 'tracks' | 'recent';
  type SettingsPage = 'playback' | 'library' | 'backup';

  const PLAYLIST_PAGE_SIZE = 100;
  const EQ_BAND_LABELS = ['60 Hz', '250 Hz', '1 kHz', '4 kHz', '12 kHz'];
  const EQ_PRESETS: { name: string; bands: number[] }[] = [
    { name: 'Flat', bands: [0, 0, 0, 0, 0] },
    { name: 'Warm', bands: [3, 2, 0, -1, -2] },
    { name: 'Acoustic', bands: [2, 1, 1, 2, 1] },
    { name: 'Vocal', bands: [-2, 0, 3, 2, 0] },
    { name: 'Bass', bands: [5, 3, 0, 0, 1] },
  ];
  const SLEEP_PRESETS = [10, 20, 30, 45, 60];
  const COVER_PRESETS: { value: string; label: string }[] = [
    { value: 'default', label: 'Album art' },
    { value: 'mote', label: 'MOTE mark' },
    { value: 'charcoal', label: 'Charcoal' },
    { value: 'ivory', label: 'Ivory' },
  ];
  const nativeOnlyNotice = 'This action is available in the installed MOTE Android app.';

  // Navigation & View State
  let tab = $state<Tab>('Home');
  let libraryCategory = $state<LibraryCategory>('Hub');
  let settings = $state(false);
  let settingsPage = $state<SettingsPage | null>(null);
  let tabPageEnter = $state(false);
  let tabPageEnterFrame = 0;
  let contentElement = $state<HTMLElement>();
  let documentHidden = $state(typeof document !== 'undefined' ? document.hidden : false);

  // Preferences
  let hapticsEnabled = $state(typeof localStorage !== 'undefined' ? localStorage.getItem('mote-haptics') !== 'false' : true);
  let userReducedMotion = $state(typeof localStorage !== 'undefined' ? localStorage.getItem('mote-reduced-motion') === 'true' : false);
  let systemReducedMotion = $state(typeof window !== 'undefined' ? window.matchMedia('(prefers-reduced-motion: reduce)').matches : false);
  const motionReduced = $derived(userReducedMotion || systemReducedMotion);
  let onboardingOpen = $state(typeof localStorage !== 'undefined' && localStorage.getItem('mote-onboarded') !== 'true');
  let onboardingScanDone = $state(false);
  let onboardingError = $state('');

  $effect(() => {
    if (typeof document === 'undefined') return;
    document.documentElement.classList.toggle('reduce-motion', userReducedMotion);
    document.body.classList.toggle('reduce-motion', userReducedMotion);
  });

  function triggerHaptic(duration = 12) {
    if (!hapticsEnabled) return;
    try { navigator.vibrate?.(duration); } catch {}
  }

  function greetingLabel() {
    const h = new Date().getHours();
    if (h >= 5 && h < 12) return 'good morning';
    if (h >= 12 && h < 17) return 'good afternoon';
    if (h >= 17 && h < 22) return 'good evening';
    return 'good night';
  }

  // Browser Preview Audio Engine & Real-Time Spectrum Sampler
  let browserAudioInput = $state<HTMLInputElement | null>(null);
  let previewAudio: HTMLAudioElement | null = null;
  let previewAudioUrls = new Map<number, string>();
  let previewArtworkUrls = new Map<number, string>();
  let previewFileKeys = new Set<string>();
  let nextPreviewTrackId = 9_000_000_000_000;
  let previewQueue = $state<LibraryTrack[]>([]);
  let previewQueueIndex = -1;
  let previewShuffleOrder: number[] = [];
  let previewShuffleCursor = -1;
  let previewRepeatMode: PlaybackState['repeatMode'] = 'off';
  let previewShuffle = false;
  let previewAudioCtx: AudioContext | null = null;
  let previewAnalyser: AnalyserNode | null = null;
  let previewSpectrum = $state<number[] | null>(null);
  let spectrumFrameId = 0;

  // Playback State
  let playback = $state<PlaybackState | null>(null);
  let playerArtwork = $state<string | null>(null);
  let previousPlayerArtwork = $state<string | null>(null);
  let playerArtworkResolvedKey = $state('');
  let artworkCrossfadeTimer: number | null = null;
  let playerError = $state('');
  let queueNotice = $state('');
  let queueNoticeTimer: number | null = null;
  let busy = $state(false);
  let repeatBusy = $state(false);
  let shuffleBusy = $state(false);
  let refreshPending: Promise<void> | null = null;
  let favoritePending = $state<number[]>([]);

  function showQueueNotice(msg: string) {
    queueNotice = msg;
    if (queueNoticeTimer !== null) window.clearTimeout(queueNoticeTimer);
    queueNoticeTimer = window.setTimeout(() => {
      queueNotice = '';
      queueNoticeTimer = null;
    }, 3200);
  }

  // Shared-Element Transition Refs (Mini Player -> Home Player)
  let miniArtEl = $state<HTMLElement | null>(null);
  let miniLabelEl = $state<HTMLElement | null>(null);
  let miniPlayEl = $state<HTMLElement | null>(null);
  let homeArtEl = $state<HTMLElement | null>(null);
  let homeMetaEl = $state<HTMLElement | null>(null);
  let homePlayEl = $state<HTMLElement | null>(null);

  // Clean titles / subtitles for current playback
  const displayTrackTitle = $derived.by(() => {
    if (!playback?.hasTrack) return greetingLabel();
    return sanitizeTagText(playback.title) || playback.title || 'Selected audio';
  });
  const displayTrackArtist = $derived.by(() => {
    if (!playback?.hasTrack) return 'sound, without noise.';
    return sanitizeTagText(playback.artist) || playback.artist || 'Unknown artist';
  });
  const currentPlayingLibraryTrack = $derived.by(() => {
    if (!playback?.hasTrack) return null;
    const tid = playback.trackId;
    if (typeof tid === 'number') {
      return [...songs, ...recentlyPlayed, ...collectionTracks].find(t => t.id === tid) ?? null;
    }
    if (playback.artworkKey.startsWith('browser-preview://')) {
      const pid = Number(playback.artworkKey.slice('browser-preview://'.length));
      return songs.find(t => t.id === pid) ?? null;
    }
    return null;
  });

  // Resolve and crossfade Home artwork over 350ms
  $effect(() => {
    const key = playback?.hasTrack ? playback.artworkKey : '';
    const commitArtwork = (nextArt: string | null, resolvedKey: string) => {
      const currentArt = playerArtwork;
      if (artworkCrossfadeTimer !== null) {
        window.clearTimeout(artworkCrossfadeTimer);
        artworkCrossfadeTimer = null;
      }
      if (currentArt && nextArt && currentArt !== nextArt && !motionReduced && !documentHidden) {
        previousPlayerArtwork = currentArt;
        artworkCrossfadeTimer = window.setTimeout(() => {
          previousPlayerArtwork = null;
          artworkCrossfadeTimer = null;
        }, MOTION_DURATION.artwork);
      } else {
        previousPlayerArtwork = null;
      }
      playerArtwork = nextArt;
      playerArtworkResolvedKey = resolvedKey;
    };

    if (!key) {
      commitArtwork(null, '');
      return;
    }
    if (key.startsWith('browser-preview://')) {
      const id = Number(key.slice('browser-preview://'.length));
      const previewArt = songs.find(t => t.id === id)?.previewArtwork ?? null;
      commitArtwork(previewArt, key);
      return;
    }
    if (!nativeAudioAvailable) {
      commitArtwork(null, key);
      return;
    }
    let cancelled = false;
    void getCurrentArtwork()
      .then(prepareArtwork)
      .then(src => {
        if (!cancelled) commitArtwork(src, key);
      })
      .catch(() => {
        if (!cancelled) commitArtwork(null, key);
      });
    return () => { cancelled = true; };
  });

  // Home artwork swipe left/right to skip track
  let artSwipeStartX = 0;
  let artSwipeStartY = 0;
  let artSwiping = false;
  function onArtPointerDown(e: PointerEvent) {
    if (!playback?.hasTrack || !e.isPrimary) return;
    artSwipeStartX = e.clientX;
    artSwipeStartY = e.clientY;
    artSwiping = true;
  }
  function onArtPointerUp(e: PointerEvent) {
    if (!artSwiping) return;
    artSwiping = false;
    const dx = e.clientX - artSwipeStartX;
    const dy = e.clientY - artSwipeStartY;
    if (Math.abs(dx) < 48 || Math.abs(dx) <= Math.abs(dy) * 1.4) return;
    const rtl = typeof document !== 'undefined' && getComputedStyle(document.documentElement).direction === 'rtl';
    const goNext = rtl ? dx > 0 : dx < 0;
    void skipTrack(goNext);
  }
  function onArtPointerCancel() { artSwiping = false; }

  // Listening session logger
  type ListeningProgress = { id: string; trackId: number; uri: string; startedAt: number; durationMs: number; lastPositionMs: number; lastSampleAt: number; lastSavedAt: number };
  let listeningProgress: ListeningProgress | null = null;
  let listeningSessionLookupUri = '';
  let listeningSessionLookupRevision = 0;
  let listeningSessionWriteChain = Promise.resolve();

  function createListeningSessionId() {
    if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') return crypto.randomUUID();
    return `mote-${Date.now()}-${Math.random().toString(36).slice(2, 12)}`;
  }

  function persistListeningSession(progress: ListeningProgress, completed = false, skipped = false) {
    if (progress.durationMs <= 0) return Promise.resolve();
    const snapshot = { ...progress };
    if (listeningProgress?.id === progress.id) listeningProgress.lastSavedAt = Date.now();
    listeningSessionWriteChain = listeningSessionWriteChain.catch(() => {}).then(async () => {
      const started = new Date(snapshot.startedAt);
      await recordListeningSession(snapshot.id, snapshot.trackId, snapshot.startedAt, Math.round(snapshot.durationMs), completed, skipped, started.getHours(), `tab:${tab}`);
    }).catch(() => {});
    return listeningSessionWriteChain;
  }

  async function startListeningSession(uri: string, snapshot: PlaybackState) {
    if (listeningSessionLookupUri === uri) return;
    listeningSessionLookupUri = uri;
    const revision = ++listeningSessionLookupRevision;
    try {
      const details = await getTrackDetailsByUri(uri);
      if (revision !== listeningSessionLookupRevision || playback?.artworkKey !== uri || !playback.playing || !details?.available) return;
      const now = Date.now();
      listeningProgress = {
        id: createListeningSessionId(),
        trackId: details.id,
        uri,
        startedAt: now,
        durationMs: 0,
        lastPositionMs: snapshot.positionMs,
        lastSampleAt: now,
        lastSavedAt: 0,
      };
    } catch {} finally {
      if (revision === listeningSessionLookupRevision) listeningSessionLookupUri = '';
    }
  }

  function addListeningDelta(progress: ListeningProgress, positionMs: number, wasPlaying: boolean, now: number) {
    const elapsed = Math.max(0, now - progress.lastSampleAt);
    const delta = positionMs - progress.lastPositionMs;
    if (wasPlaying && delta > 0 && delta <= elapsed * 1.75 + 1000) progress.durationMs += delta;
    progress.lastPositionMs = positionMs;
    progress.lastSampleAt = now;
  }

  async function updateListeningSession(previous: PlaybackState | null, current: PlaybackState) {
    const now = Date.now();
    const currentUri = current.hasTrack ? current.artworkKey : '';
    const previousUri = previous?.hasTrack ? previous.artworkKey : '';
    const progress = listeningProgress;
    if (progress && currentUri === progress.uri) {
      addListeningDelta(progress, current.positionMs, !!previous?.playing && previousUri === currentUri, now);
      if (current.playing && (progress.lastSavedAt === 0 || now - progress.lastSavedAt >= 15000)) void persistListeningSession(progress);
      else if (previous?.playing && !current.playing) void persistListeningSession(progress);
      return;
    }
    if (progress) {
      const gapMs = now - progress.lastSampleAt;
      if (gapMs > 8000) {
        listeningProgress = null;
      } else {
        if (previousUri === progress.uri) addListeningDelta(progress, previous?.positionMs ?? progress.lastPositionMs, !!previous?.playing, now);
        const duration = previousUri === progress.uri ? previous?.durationMs ?? 0 : 0;
        const completed = duration > 0 && (progress.lastPositionMs >= duration - 1500 || progress.durationMs >= duration * 0.9);
        const skipped = !!currentUri && !completed && duration > 0;
        void persistListeningSession(progress, completed, skipped);
        listeningProgress = null;
      }
    }
    if (current.playing && currentUri) void startListeningSession(currentUri, current);
  }

  // Library State
  let songs = $state<LibraryTrack[]>([]);
  let moreSongs = $state(false);
  let songsFilterFavorites = $state(false);
  let sort = $state<TrackSort>(readSortPreference());
  let libraryBusy = $state(false);
  let libraryInitialized = $state(false);
  let libraryMessage = $state('');
  let scanning = $state(false);
  let recentlyPlayed = $state<LibraryTrack[]>([]);
  let favoriteRevision = 0;

  let albums = $state<LibraryAlbum[]>([]);
  let moreAlbums = $state(false);
  let albumSort = $state<AlbumSort>((localStorage.getItem('mote-albums-sort') as AlbumSort) || 'title');
  let artists = $state<LibraryArtist[]>([]);
  let moreArtists = $state(false);
  let artistSort = $state<ArtistSort>((localStorage.getItem('mote-artists-sort') as ArtistSort) || 'name');
  let playlists = $state<Playlist[]>([]);
  let playlistSort = $state<PlaylistSort>((localStorage.getItem('mote-playlists-sort') as PlaylistSort) || 'name');
  let playlistCovers = $state<Record<string, string>>({});

  let selectedAlbum = $state<LibraryAlbum | null>(null);
  let selectedArtist = $state<LibraryArtist | null>(null);
  let selectedPlaylist = $state<Playlist | null>(null);
  let collectionTracks = $state<LibraryTrack[]>([]);
  let moreCollectionTracks = $state(false);
  let collectionBusy = $state(false);
  let collectionDetailRevision = 0;

  let playlistName = $state('');
  let playlistItems = $state<PlaylistItem[]>([]);
  let morePlaylistItems = $state(false);
  let playlistBusy = $state(false);
  let playlistMessage = $state('');
  let playlistOrderAnnouncement = $state('');
  let playlistLoadRevision = 0;
  let coverPickerOpen = $state(false);

  // Derived sorted views
  const displayedAlbums = $derived.by(() => {
    const list = [...albums];
    if (albumSort === 'artist') list.sort((a, b) => (a.artist || '').localeCompare(b.artist || ''));
    else if (albumSort === 'year') list.sort((a, b) => (b.year ?? 0) - (a.year ?? 0));
    else if (albumSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else list.sort((a, b) => a.title.localeCompare(b.title));
    return list;
  });

  const displayedArtists = $derived.by(() => {
    const list = [...artists];
    if (artistSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else if (artistSort === 'albums') list.sort((a, b) => b.albumCount - a.albumCount);
    else list.sort((a, b) => a.name.localeCompare(b.name));
    return list;
  });

  const displayedPlaylists = $derived.by(() => {
    const list = [...playlists];
    if (playlistSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else if (playlistSort === 'recent') list.sort((a, b) => b.id - a.id);
    else list.sort((a, b) => a.name.localeCompare(b.name));
    return list;
  });

  const displayedSongs = $derived(songsFilterFavorites ? songs.filter(s => s.favorite) : songs);

  // Library Category Sliding Indicator
  const subCategories: { id: Exclude<LibraryCategory, 'Hub'>; label: string }[] = [
    { id: 'Songs', label: 'songs' },
    { id: 'Albums', label: 'albums' },
    { id: 'Artists', label: 'artists' },
    { id: 'Playlists', label: 'playlists' },
  ];
  const activeSubCategoryIndex = $derived(Math.max(0, subCategories.findIndex(c => c.id === libraryCategory)));

  // Search State
  let query = $state('');
  let searchInput = $state<HTMLInputElement>();
  let searchComposing = $state(false);
  let searchBusy = $state(false);
  let searchMessage = $state('');
  let searchResults = $state<LibraryTrack[]>([]);
  let searchAlbumMatches = $state<LibraryAlbum[]>([]);
  let searchArtistMatches = $state<LibraryArtist[]>([]);
  let searchPlaylistMatches = $state<Playlist[]>([]);
  let moreSearch = $state(false);
  let searchSequence = 0;

  function normalizeSearchText(value: string) {
    return value.normalize('NFKC').replace(/[يى]/g, 'ی').replace(/ك/g, 'ک').toLocaleLowerCase();
  }

  $effect(() => {
    const text = query.trim();
    const composing = searchComposing;
    const active = tab === 'Search' && !settings;
    const sequence = ++searchSequence;
    searchResults = [];
    searchAlbumMatches = [];
    searchArtistMatches = [];
    searchPlaylistMatches = [];
    searchMessage = '';
    moreSearch = false;
    searchBusy = false;
    if (!active || !text) return;
    if (!nativeAudioAvailable) {
      const needle = normalizeSearchText(text);
      searchResults = songs.filter(t => normalizeSearchText(`${t.title} ${t.artist ?? ''} ${t.album ?? ''}`).includes(needle));
      return;
    }
    searchBusy = true;
    if (composing) return;
    const timer = window.setTimeout(() => void performSearch(text, sequence), 180);
    return () => window.clearTimeout(timer);
  });

  async function performSearch(text: string, sequence: number, append = false) {
    try {
      const results = await searchLibrary(text, append ? searchResults.length : 0, !append);
      if (sequence !== searchSequence) return;
      searchResults = append ? [...searchResults, ...results.tracks] : results.tracks;
      if (!append) {
        searchAlbumMatches = results.albums;
        searchArtistMatches = results.artists;
        searchPlaylistMatches = results.playlists;
      }
      moreSearch = results.tracks.length === 50;
      searchMessage = '';
    } catch {
      if (sequence === searchSequence) searchMessage = 'Could not search your local library.';
    } finally {
      if (sequence === searchSequence) searchBusy = false;
    }
  }

  // Sheets & Modals (accessible from subtle Menu & actions)
  let menuSheetOpen = $state(false);
  let queueOpen = $state(false);
  let queueDialog = $state<HTMLDivElement>();
  let queuePage = $state<QueuePage | null>(null);
  let queueItems = $state<QueueItem[]>([]);
  let queueBusy = $state(false);
  let queueSelecting = $state(false);
  let queueAdding = $state(false);
  let queueError = $state('');
  let queueOrderAnnouncement = $state('');
  let queueSequence = 0;

  let sleepTimerModalOpen = $state(false);
  let detailsOpen = $state(false);
  let detailsLoading = $state(false);
  let selectedTrackDetails = $state<TrackDetails | null>(null);
  let metadataEditorOpen = $state(false);
  let metadataSaving = $state(false);
  let metadataMessage = $state('');
  let metadataDraft = $state({ title: '', artist: '', album: '', genre: '', trackNumber: '', discNumber: '', year: '' });

  let playlistPickerTrack = $state<LibraryTrack | null>(null);
  let newPlaylistNameInPicker = $state('');
  let playlistPickerBusy = $state(false);

  let deleteTargetTrack = $state<LibraryTrack | null>(null);
  let deleteBusy = $state(false);
  let deleteError = $state('');

  // Equalizer, Folders, Health, Stats, Backup (in Settings)
  let audioLabEnabled = $state(false);
  let audioLabBands = $state<number[]>([0, 0, 0, 0, 0]);
  let audioLabBusy = $state(false);
  let audioLabMessage = $state('');
  let folderSources = $state<FolderSource[]>([]);
  let folderSourceMessage = $state('');
  let removingFolderSourceId = $state<number | null>(null);
  let libraryStatsData = $state<LibraryStats | null>(null);
  let healthReport = $state<LibraryHealthReport | null>(null);

  let backupBusy = $state(false);
  let backupMessage = $state('');
  let backupJsonModalOpen = $state(false);
  let backupJsonContent = $state('');
  let backupExportSummary = $state<BackupSummary | null>(null);
  let backupExportMessage = $state('');
  let backupShareAvailable = $state(false);
  let backupTransferBusy = $state(false);
  let restoreOpen = $state(false);
  let restoreText = $state('');
  let restoreData = $state<UserDataBackup | null>(null);
  let restoreMessage = $state('');
  let restoreReading = $state(false);
  let restoreCompleted = $state(false);
  let restoreFileRevision = $state(0);

  // Navigation helpers & Mini Player -> Full Player shared-element expansion (450ms)
  function switchTab(next: Tab) {
    if (next === tab && !settings) return;
    settings = false;
    tab = next;
    if (tab === 'Library' && libraryCategory === 'Hub') {
      void loadRecentlyPlayed();
    } else if (tab === 'Search') {
      void tick().then(() => searchInput?.focus({ preventScroll: true }));
    }
    triggerTabEntrance();
    contentElement?.scrollTo({ top: 0, behavior: 'auto' });
  }

  function triggerTabEntrance() {
    if (tabPageEnterFrame) window.cancelAnimationFrame(tabPageEnterFrame);
    tabPageEnter = false;
    if (motionReduced) return;
    tabPageEnterFrame = window.requestAnimationFrame(() => {
      tabPageEnter = true;
      tabPageEnterFrame = 0;
    });
  }

  async function expandMiniPlayer() {
    if (!playback?.hasTrack) return;
    const artRect = miniArtEl?.getBoundingClientRect() ?? null;
    const artRadius = miniArtEl ? getComputedStyle(miniArtEl).borderRadius : '12px';
    const labelRect = miniLabelEl?.getBoundingClientRect() ?? null;
    const playRect = miniPlayEl?.getBoundingClientRect() ?? null;
    const playRadius = miniPlayEl ? getComputedStyle(miniPlayEl).borderRadius : '50%';

    settings = false;
    tab = 'Home';
    await tick();
    contentElement?.scrollTo({ top: 0, behavior: 'auto' });

    if (motionReduced || documentHidden) return;
    if (artRect && homeArtEl) {
      animateSharedRect(artRect, homeArtEl, { duration: MOTION_DURATION.player, easing: EASING.standard, sourceBorderRadius: artRadius });
    }
    if (labelRect && homeMetaEl) {
      animateSharedRect(labelRect, homeMetaEl, { duration: MOTION_DURATION.player, easing: EASING.standard, sourceBorderRadius: '8px' });
    }
    if (playRect && homePlayEl) {
      animateSharedRect(playRect, homePlayEl, { duration: MOTION_DURATION.player, easing: EASING.standard, sourceBorderRadius: playRadius });
    }
  }

  async function openLibraryCategory(cat: Exclude<LibraryCategory, 'Hub'>) {
    libraryCategory = cat;
    selectedAlbum = null;
    selectedArtist = null;
    selectedPlaylist = null;
    collectionTracks = [];
    if (cat === 'Songs' && !songs.length) await loadSongs();
    else if (cat === 'Albums' && !albums.length && nativeAudioAvailable) albums = await getAlbums();
    else if (cat === 'Artists' && !artists.length && nativeAudioAvailable) artists = await getArtists();
    else if (cat === 'Playlists' && !playlists.length && nativeAudioAvailable) await refreshPlaylists();
    contentElement?.scrollTo({ top: 0, behavior: 'auto' });
  }

  // Library Data Loaders
  async function loadSongs(append = false) {
    if (!nativeAudioAvailable || libraryBusy) return;
    libraryBusy = true;
    const revision = favoriteRevision;
    try {
      const page = await getLibraryTracks(append ? songs.length : 0, songsFilterFavorites, sort);
      if (revision !== favoriteRevision) return;
      songs = append ? [...songs, ...page] : page;
      moreSongs = page.length === 100;
    } catch (error) {
      libraryMessage = String(error);
    } finally {
      libraryBusy = false;
      libraryInitialized = true;
    }
  }

  async function loadRecentlyPlayed() {
    if (!nativeAudioAvailable) return;
    try { recentlyPlayed = (await getRecentlyPlayedTracks(0)).slice(0, 12); } catch {}
  }

  async function loadStats() {
    if (!nativeAudioAvailable) return;
    try { libraryStatsData = await getLibraryStats(); } catch {}
  }

  async function loadFolderSources() {
    if (!nativeAudioAvailable) return;
    try { folderSources = await getFolderSources(); } catch {}
  }

  async function loadLibraryHealth() {
    if (!nativeAudioAvailable) return;
    try { healthReport = await getLibraryHealth(); } catch {}
  }

  function formatLibraryDuration(ms: number) {
    const mins = Math.floor(ms / 60_000);
    const hrs = Math.floor(mins / 60);
    if (hrs > 0) return `${hrs}h ${mins % 60}m`;
    return `${mins}m`;
  }

  async function refreshPlaylists() {
    if (!nativeAudioAvailable) { playlists = []; return; }
    playlists = await listPlaylists();
    if (selectedPlaylist) {
      const updated = playlists.find(p => p.id === selectedPlaylist?.id);
      if (updated) selectedPlaylist = { ...selectedPlaylist, ...updated };
    }
  }

  async function loadPlaylistCoverPreferences() {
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
        playlistCovers = mapped;
      }
    } catch {}
  }

  async function setPlaylistCoverPreset(choice: string) {
    if (!selectedPlaylist) return;
    try {
      const next = { ...playlistCovers, [String(selectedPlaylist.id)]: choice };
      await setUserPreference('playlist-covers-v1', JSON.stringify(next));
      playlistCovers = next;
      coverPickerOpen = false;
    } catch (error) {
      playlistMessage = String(error);
    }
  }

  async function openAlbum(album: LibraryAlbum) {
    const rev = ++collectionDetailRevision;
    selectedArtist = null;
    selectedPlaylist = null;
    selectedAlbum = album;
    collectionBusy = true;
    collectionTracks = [];
    moreCollectionTracks = false;
    contentElement?.scrollTo({ top: 0, behavior: 'auto' });
    try {
      const page = await getAlbumTracks(album.title, album.artist ?? null);
      if (rev !== collectionDetailRevision) return;
      collectionTracks = page;
      moreCollectionTracks = page.length === 200;
    } catch (error) {
      if (rev === collectionDetailRevision) libraryMessage = String(error);
    } finally {
      if (rev === collectionDetailRevision) collectionBusy = false;
    }
  }

  async function openArtist(artist: LibraryArtist) {
    const rev = ++collectionDetailRevision;
    selectedAlbum = null;
    selectedPlaylist = null;
    selectedArtist = artist;
    collectionBusy = true;
    collectionTracks = [];
    moreCollectionTracks = false;
    contentElement?.scrollTo({ top: 0, behavior: 'auto' });
    try {
      const page = await getArtistTracks(artist.name);
      if (rev !== collectionDetailRevision) return;
      collectionTracks = page;
      moreCollectionTracks = page.length === 200;
    } catch (error) {
      if (rev === collectionDetailRevision) libraryMessage = String(error);
    } finally {
      if (rev === collectionDetailRevision) collectionBusy = false;
    }
  }

  async function loadMoreCollectionTracks() {
    if (collectionBusy || !moreCollectionTracks) return;
    const rev = collectionDetailRevision;
    collectionBusy = true;
    try {
      const page = selectedAlbum
        ? await getAlbumTracks(selectedAlbum.title, selectedAlbum.artist ?? null, collectionTracks.length)
        : selectedArtist
          ? await getArtistTracks(selectedArtist.name, collectionTracks.length)
          : [];
      if (rev !== collectionDetailRevision) return;
      collectionTracks = [...collectionTracks, ...page];
      moreCollectionTracks = page.length === 200;
    } finally {
      if (rev === collectionDetailRevision) collectionBusy = false;
    }
  }

  async function openPlaylist(playlist: Playlist) {
    const rev = ++playlistLoadRevision;
    selectedAlbum = null;
    selectedArtist = null;
    selectedPlaylist = playlist;
    playlistName = playlist.name;
    playlistItems = [];
    coverPickerOpen = false;
    playlistBusy = true;
    playlistMessage = '';
    contentElement?.scrollTo({ top: 0, behavior: 'auto' });
    try {
      const items = await listPlaylistItems(playlist.id, 0, PLAYLIST_PAGE_SIZE);
      if (rev !== playlistLoadRevision) return;
      playlistItems = items;
      morePlaylistItems = items.length < playlist.trackCount;
    } catch (error) {
      if (rev === playlistLoadRevision) playlistMessage = String(error);
    } finally {
      if (rev === playlistLoadRevision) playlistBusy = false;
    }
  }

  async function refreshVisiblePlaylistItems() {
    if (!selectedPlaylist) return;
    const pid = selectedPlaylist.id;
    const count = Math.max(PLAYLIST_PAGE_SIZE, playlistItems.length);
    const items = await listPlaylistItems(pid, 0, count);
    if (selectedPlaylist?.id !== pid) return;
    playlistItems = items;
    morePlaylistItems = items.length < selectedPlaylist.trackCount;
  }

  async function savePlaylist() {
    if (!nativeAudioAvailable) { playlistMessage = nativeOnlyNotice; return; }
    if (playlistBusy || !playlistName.trim()) return;
    playlistBusy = true;
    playlistMessage = '';
    try {
      if (selectedPlaylist) {
        await renamePlaylist(selectedPlaylist.id, playlistName);
        selectedPlaylist = { ...selectedPlaylist, name: playlistName.trim() };
      } else {
        await createPlaylist(playlistName);
        playlistName = '';
      }
      await refreshPlaylists();
    } catch (error) {
      playlistMessage = String(error);
    } finally {
      playlistBusy = false;
    }
  }

  async function deleteCurrentPlaylist() {
    if (!selectedPlaylist || playlistBusy || !window.confirm(`Delete "${selectedPlaylist.name}"? Your audio files will remain untouched.`)) return;
    playlistBusy = true;
    try {
      await deletePlaylist(selectedPlaylist.id);
      selectedPlaylist = null;
      playlistItems = [];
      playlistName = '';
      await refreshPlaylists();
    } catch (error) {
      playlistMessage = String(error);
    } finally {
      playlistBusy = false;
    }
  }

  async function movePlaylistEntryBy(item: PlaylistItem, steps: number) {
    if (!selectedPlaylist || playlistBusy) return;
    const pid = selectedPlaylist.id;
    const dir = Math.sign(steps);
    const count = Math.min(20, Math.abs(Math.trunc(steps)));
    if (!dir || !count) return;
    playlistBusy = true;
    let moved = 0;
    try {
      for (let i = 0; i < count; i++) {
        if (selectedPlaylist?.id !== pid) break;
        if (!(await movePlaylistItem(pid, item.id, dir > 0))) break;
        moved++;
      }
      await refreshVisiblePlaylistItems();
      playlistOrderAnnouncement = moved ? `Moved ${item.title}.` : `${item.title} cannot move further.`;
    } catch (error) {
      playlistMessage = String(error);
    } finally {
      playlistBusy = false;
    }
  }

  async function removeFromPlaylist(item: PlaylistItem) {
    if (!selectedPlaylist || playlistBusy) return;
    playlistBusy = true;
    try {
      await removePlaylistItem(selectedPlaylist.id, item.id);
      await refreshPlaylists();
      await refreshVisiblePlaylistItems();
    } catch (error) {
      playlistMessage = String(error);
    } finally {
      playlistBusy = false;
    }
  }

  // Scanning & Folders
  async function scanMusic() {
    if (!nativeAudioAvailable) {
      libraryMessage = nativeOnlyNotice;
      if (onboardingOpen) onboardingError = libraryMessage;
      return;
    }
    if (scanning || removingFolderSourceId !== null) return;
    scanning = true;
    libraryMessage = '';
    try {
      const count = await scanLibrary();
      await Promise.allSettled([loadSongs(), loadRecentlyPlayed(), loadStats()]);
      if (nativeAudioAvailable) {
        albums = await getAlbums().catch(() => albums);
        artists = await getArtists().catch(() => artists);
      }
      if (!onboardingOpen) {
        settings = false;
        tab = 'Library';
        libraryCategory = 'Songs';
      }
      if (count === 0) libraryMessage = songs.length ? 'No new audio files found.' : 'No local music found on this device.';
    } catch (error) {
      libraryMessage = String(error);
    } finally {
      scanning = false;
    }
  }

  async function scanFolderMusic() {
    if (!nativeAudioAvailable) {
      libraryMessage = nativeOnlyNotice;
      if (onboardingOpen) onboardingError = libraryMessage;
      return;
    }
    if (scanning || removingFolderSourceId !== null) return;
    scanning = true;
    libraryMessage = '';
    try {
      const count = await scanFolder();
      if (count === null || count === undefined) return;
      await Promise.allSettled([loadSongs(), loadFolderSources(), loadRecentlyPlayed(), loadStats()]);
      if (nativeAudioAvailable) {
        albums = await getAlbums().catch(() => albums);
        artists = await getArtists().catch(() => artists);
      }
      if (!onboardingOpen) {
        settings = false;
        tab = 'Library';
        libraryCategory = 'Songs';
      }
      libraryMessage = count === 0 ? 'No audio files found in that folder.' : `Added ${count} audio files.`;
    } catch (error) {
      libraryMessage = String(error);
    } finally {
      scanning = false;
    }
  }

  async function handleRescanFolders() {
    if (!nativeAudioAvailable || scanning) return;
    scanning = true;
    folderSourceMessage = '';
    try {
      const count = await rescanRegisteredFolders();
      await Promise.allSettled([loadSongs(), loadFolderSources(), loadStats(), loadRecentlyPlayed()]);
      folderSourceMessage = `Rescanned folders (${count} songs indexed).`;
    } catch (error) {
      folderSourceMessage = String(error);
    } finally {
      scanning = false;
    }
  }

  async function removeFolderMusicSource(source: FolderSource) {
    if (!nativeAudioAvailable || scanning || libraryBusy || removingFolderSourceId !== null) return;
    if (!window.confirm(`Remove "${source.displayName}" from MOTE? Files on storage are untouched.`)) return;
    removingFolderSourceId = source.id;
    folderSourceMessage = '';
    try {
      const res = await removeFolderSource(source.id);
      folderSources = await getFolderSources();
      await Promise.allSettled([loadSongs(), loadStats(), loadRecentlyPlayed()]);
      folderSourceMessage = res.grantCleanup.deferredCount > 0
        ? 'Folder removed; Android keeps access until queued playback finishes.'
        : 'Folder removed from your MOTE library.';
    } catch (error) {
      folderSourceMessage = String(error);
    } finally {
      removingFolderSourceId = null;
    }
  }

  async function handleClearHistory() {
    if (!nativeAudioAvailable || !window.confirm('Clear playback history and recently played list?')) return;
    try {
      await clearPlaybackHistory();
      recentlyPlayed = [];
      showQueueNotice('Playback history cleared.');
    } catch (error) {
      playerError = String(error);
    }
  }

  async function handleRebuildIndex() {
    if (!nativeAudioAvailable || !window.confirm('Reset library index and re-scan your device music?')) return;
    try {
      await rebuildLibraryIndex();
      songs = [];
      albums = [];
      artists = [];
      recentlyPlayed = [];
      await scanMusic();
    } catch (error) {
      playerError = String(error);
    }
  }

  // Playback Controls
  function applyPlaybackSnapshot(next: PlaybackState | null) {
    playback = next;
  }

  async function refreshPlayback(afterAction = false): Promise<void> {
    if (!nativeAudioAvailable || documentHidden) return;
    if (refreshPending) {
      await refreshPending;
      if (!afterAction || documentHidden) return;
    }
    const request = (async () => {
      try {
        const previous = playback;
        const current = await getPlaybackState();
        applyPlaybackSnapshot(current);
        void updateListeningSession(previous, current);
        if (current.error) playerError = current.error;
        if (queueOpen && !current.hasTrack) closeQueue();
        if (queueOpen && (previous?.queueRevision !== current.queueRevision || previous?.queueIndex !== current.queueIndex || previous?.queueCount !== current.queueCount)) {
          void loadQueue();
        }
      } catch (error) {
        playerError = String(error);
      }
    })();
    refreshPending = request;
    try { await request; } finally {
      if (refreshPending === request) refreshPending = null;
    }
  }

  function isCurrentTrack(song: LibraryTrack) {
    if (!playback?.hasTrack) return false;
    if (typeof playback.trackId === 'number' && playback.trackId === song.id) return true;
    return playback.artworkKey === `browser-preview://${song.id}`;
  }

  async function playSong(id: number, sourceList: readonly LibraryTrack[] = displayedSongs) {
    triggerHaptic(10);
    if (!nativeAudioAvailable) {
      await playBrowserPreviewTrack(id, sourceList);
      return;
    }
    try {
      if (tab === 'Library' && libraryCategory === 'Songs' && !selectedAlbum && !selectedArtist) {
        await playLibrarySorted(sort, songsFilterFavorites, id);
      } else {
        await playLibraryQueue(sourceList.map(t => t.id), Math.max(0, sourceList.findIndex(t => t.id === id)));
      }
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function shuffleAllSongs() {
    triggerHaptic(12);
    if (!nativeAudioAvailable) {
      if (!songs.length) return;
      previewShuffle = true;
      await playBrowserPreviewTrack(songs[Math.floor(Math.random() * songs.length)].id, songs);
      return;
    }
    try {
      await playLibraryShuffled();
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function playCollectionTrack(trackId: number) {
    try {
      if (selectedAlbum) await playAlbum(selectedAlbum.title, selectedAlbum.artist ?? null, trackId);
      else if (selectedArtist) await playArtist(selectedArtist.name, trackId);
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function playCollectionShuffled() {
    if (!collectionTracks.length) return;
    try {
      const startId = collectionTracks[Math.floor(Math.random() * collectionTracks.length)].id;
      if (selectedAlbum) await playAlbum(selectedAlbum.title, selectedAlbum.artist ?? null, startId);
      else if (selectedArtist) await playArtist(selectedArtist.name, startId);
      await setShuffle(true);
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function playSearchTrack(id: number) {
    if (!nativeAudioAvailable) {
      await playBrowserPreviewTrack(id, searchResults);
      return;
    }
    try {
      await playSearchResults(query.trim(), id);
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function openAudio() {
    if (busy) return;
    if (!nativeAudioAvailable) {
      browserAudioInput?.click();
      return;
    }
    busy = true;
    playerError = '';
    try {
      await chooseAudio();
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    } finally {
      busy = false;
    }
  }

  async function toggle() {
    triggerHaptic(12);
    if (!nativeAudioAvailable) {
      if (!previewAudio || !playback?.hasTrack) {
        openAudio();
        return;
      }
      try {
        if (previewAudio.paused) {
          ensureBrowserAnalyser();
          if (previewAudioCtx?.state === 'suspended') await previewAudioCtx.resume();
          await previewAudio.play();
        } else {
          previewAudio.pause();
        }
        syncBrowserPreviewPlayback();
      } catch (error) {
        playerError = String(error);
      }
      return;
    }
    try {
      await togglePlayback();
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function skipTrack(next: boolean) {
    triggerHaptic(10);
    if (!nativeAudioAvailable) {
      if (!previewAudio || previewQueueIndex < 0 || !previewQueue.length) return;
      if (next && previewRepeatMode === 'one') {
        previewAudio.currentTime = 0;
        syncBrowserPreviewPlayback();
        return;
      }
      if (!next && previewAudio.currentTime > 3) {
        previewAudio.currentTime = 0;
        syncBrowserPreviewPlayback();
        return;
      }
      let nextIdx: number;
      if (previewShuffle) {
        if (previewShuffleCursor < 0) resetPreviewOrder(previewQueueIndex);
        if (next) {
          if (previewShuffleCursor >= previewShuffleOrder.length - 1) resetPreviewOrder(previewQueueIndex);
          previewShuffleCursor = Math.min(previewShuffleOrder.length - 1, previewShuffleCursor + 1);
        } else {
          previewShuffleCursor = Math.max(0, previewShuffleCursor - 1);
        }
        nextIdx = previewShuffleOrder[previewShuffleCursor];
      } else {
        nextIdx = previewQueueIndex + (next ? 1 : -1);
        if (next && nextIdx >= previewQueue.length) nextIdx = previewRepeatMode === 'all' ? 0 : -1;
        if (!next && nextIdx < 0) nextIdx = previewRepeatMode === 'all' ? previewQueue.length - 1 : -1;
      }
      if (nextIdx >= 0 && nextIdx < previewQueue.length) await startBrowserPreviewQueueIndex(nextIdx);
      return;
    }
    try {
      if (next) await skipNext();
      else await skipPrevious();
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function toggleRepeat() {
    if (!playback || repeatBusy) return;
    repeatBusy = true;
    const nextMode: PlaybackState['repeatMode'] =
      playback.repeatMode === 'off' ? 'all' : playback.repeatMode === 'all' ? 'one' : 'off';
    if (!nativeAudioAvailable) {
      previewRepeatMode = nextMode;
      syncBrowserPreviewPlayback();
      repeatBusy = false;
      return;
    }
    try {
      await setRepeatMode(nextMode);
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    } finally {
      repeatBusy = false;
    }
  }

  async function toggleShuffle() {
    if (!playback || shuffleBusy) return;
    shuffleBusy = true;
    if (!nativeAudioAvailable) {
      previewShuffle = !previewShuffle;
      if (previewQueueIndex >= 0) resetPreviewOrder(previewQueueIndex);
      syncBrowserPreviewPlayback();
      shuffleBusy = false;
      return;
    }
    try {
      await setShuffle(!playback.shuffleEnabled);
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    } finally {
      shuffleBusy = false;
    }
  }

  async function seekToMs(positionMs: number) {
    if (!nativeAudioAvailable) {
      if (!previewAudio || !Number.isFinite(positionMs)) return;
      previewAudio.currentTime = Math.max(0, positionMs / 1000);
      syncBrowserPreviewPlayback();
      return;
    }
    try {
      await seekPlayback(positionMs);
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  // Favorite, Queue, Add to Playlist, Track Details & Delete
  async function favoriteSong(song: LibraryTrack) {
    if (favoritePending.includes(song.id)) return;
    const nextVal = !song.favorite;
    const updateList = (arr: LibraryTrack[]) => arr.map(t => t.id === song.id ? { ...t, favorite: nextVal } : t);
    songs = updateList(songs);
    recentlyPlayed = updateList(recentlyPlayed);
    collectionTracks = updateList(collectionTracks);
    searchResults = updateList(searchResults);
    if (!nativeAudioAvailable) return;
    favoritePending = [...favoritePending, song.id];
    try {
      await setFavorite(song.id, nextVal);
    } catch (error) {
      playerError = String(error);
    } finally {
      favoritePending = favoritePending.filter(id => id !== song.id);
    }
  }

  async function addSongToQueue(song: LibraryTrack, playNext = false) {
    if (!nativeAudioAvailable) {
      previewQueue = [...previewQueue, song];
      showQueueNotice(`Added "${song.title}" to queue.`);
      return;
    }
    if (queueAdding || !playback?.hasTrack) return;
    queueAdding = true;
    try {
      await appendLibraryTrack(song.id, playNext);
      showQueueNotice(playNext ? `Playing "${song.title}" next.` : `Added "${song.title}" to queue.`);
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    } finally {
      queueAdding = false;
    }
  }

  async function loadQueue() {
    if (!nativeAudioAvailable) {
      queueItems = previewQueue.map((t, index) => ({ index, title: t.title, artist: t.artist || 'Unknown artist' }));
      queuePage = { items: queueItems, count: queueItems.length, currentIndex: previewQueueIndex, revision: 1 };
      return;
    }
    const seq = ++queueSequence;
    queueBusy = true;
    queueError = '';
    try {
      const page = await getQueuePage(0, null);
      if (seq !== queueSequence) return;
      queuePage = page;
      queueItems = page.items;
    } catch (error) {
      if (seq === queueSequence) queueError = String(error);
    } finally {
      if (seq === queueSequence) queueBusy = false;
    }
  }

  async function openQueue() {
    menuSheetOpen = false;
    queueOpen = true;
    void loadQueue();
    await tick();
    queueDialog?.focus();
  }

  function closeQueue() {
    queueOpen = false;
    queueSequence++;
    queueBusy = false;
  }

  async function playQueueItem(item: QueueItem) {
    if (!nativeAudioAvailable) {
      await startBrowserPreviewQueueIndex(item.index);
      return;
    }
    if (!queuePage || queueBusy || queueSelecting) return;
    queueSelecting = true;
    try {
      await selectQueueItem(item.index, queuePage.revision);
      await refreshPlayback(true);
      await loadQueue();
    } catch (error) {
      queueError = String(error);
    } finally {
      queueSelecting = false;
    }
  }

  async function editQueueItem(item: QueueItem, action: 'up' | 'down' | 'remove') {
    if (!nativeAudioAvailable || !queuePage || queueBusy || queueSelecting) return;
    queueSelecting = true;
    try {
      if (action === 'remove') await removeQueueItem(item.index, queuePage.revision);
      else await moveQueueItem(item.index, queuePage.revision, action === 'down');
      await refreshPlayback(true);
      await loadQueue();
    } catch (error) {
      queueError = String(error);
    } finally {
      queueSelecting = false;
    }
  }

  async function moveQueueItemBy(index: number, steps: number) {
    if (!nativeAudioAvailable || !queuePage || queueBusy || queueSelecting || !queueOpen) return;
    const dir = Math.sign(steps);
    const maxMoves = dir > 0 ? queueItems.length - 1 - index : index;
    const count = Math.min(20, Math.abs(Math.trunc(steps)), Math.max(0, maxMoves));
    if (!dir || !count) return;
    queueSelecting = true;
    let cur = index;
    try {
      for (let i = 0; i < count && queueOpen; i++) {
        const latest = await getQueuePage(0, null);
        if (cur < 0 || cur >= latest.count || (dir > 0 && cur >= latest.count - 1)) break;
        await moveQueueItem(cur, latest.revision, dir > 0);
        cur += dir;
      }
      await refreshPlayback(true);
      await loadQueue();
      queueOrderAnnouncement = 'Queue order updated.';
    } catch (error) {
      queueError = String(error);
    } finally {
      queueSelecting = false;
    }
  }

  async function clearPlaybackQueue() {
    if (!nativeAudioAvailable || !queuePage || !window.confirm('Clear playback queue?')) return;
    try {
      await clearQueue(queuePage.revision);
      await refreshPlayback(true);
      closeQueue();
    } catch (error) {
      queueError = String(error);
    }
  }

  function openAddToPlaylist(song: LibraryTrack) {
    menuSheetOpen = false;
    playlistPickerTrack = song;
    newPlaylistNameInPicker = '';
  }

  function closeAddToPlaylist() {
    if (!playlistPickerBusy) playlistPickerTrack = null;
  }

  async function addTrackToSpecificPlaylist(playlistId: number, name: string) {
    if (!playlistPickerTrack || playlistPickerBusy || !nativeAudioAvailable) return;
    playlistPickerBusy = true;
    try {
      await addPlaylistTrack(playlistId, playlistPickerTrack.id);
      await refreshPlaylists();
      if (selectedPlaylist?.id === playlistId) await refreshVisiblePlaylistItems();
      showQueueNotice(`Added "${playlistPickerTrack.title}" to ${name}.`);
      playlistPickerTrack = null;
    } catch (error) {
      showQueueNotice(String(error));
    } finally {
      playlistPickerBusy = false;
    }
  }

  async function createPlaylistWithCurrentTrack() {
    const name = newPlaylistNameInPicker.trim();
    if (!name || !playlistPickerTrack || playlistPickerBusy || !nativeAudioAvailable) return;
    playlistPickerBusy = true;
    try {
      const newId = await createPlaylist(name);
      await addPlaylistTrack(newId, playlistPickerTrack.id);
      await refreshPlaylists();
      showQueueNotice(`Created "${name}".`);
      playlistPickerTrack = null;
    } catch (error) {
      showQueueNotice(String(error));
    } finally {
      playlistPickerBusy = false;
    }
  }

  async function openTrackDetails(target: LibraryTrack | number | string) {
    menuSheetOpen = false;
    if (!nativeAudioAvailable) {
      const id = typeof target === 'number'
        ? target
        : typeof target === 'string' && target.startsWith('browser-preview://')
          ? Number(target.slice('browser-preview://'.length))
          : typeof target !== 'string' ? target.id : NaN;
      const track = songs.find(t => t.id === id);
      if (!track) return;
      detailsOpen = true;
      detailsLoading = false;
      metadataEditorOpen = false;
      selectedTrackDetails = {
        id: track.id,
        uri: `Browser preview · ${track.title}`,
        title: track.title,
        artist: track.artist,
        album: track.album,
        genre: track.genre,
        trackNumber: track.trackNumber,
        discNumber: track.discNumber,
        year: track.year,
        durationMs: track.durationMs,
        available: true,
        sourceName: 'Browser preview',
      };
      return;
    }
    detailsOpen = true;
    detailsLoading = true;
    metadataEditorOpen = false;
    metadataMessage = '';
    selectedTrackDetails = null;
    try {
      selectedTrackDetails = typeof target === 'string'
        ? await getTrackDetailsByUri(target)
        : await getTrackDetails(typeof target === 'number' ? target : target.id);
    } catch (error) {
      playerError = String(error);
      detailsOpen = false;
    } finally {
      detailsLoading = false;
    }
  }

  function beginMetadataEdit() {
    if (!selectedTrackDetails) return;
    const t = selectedTrackDetails;
    metadataDraft = {
      title: t.title,
      artist: t.artist ?? '',
      album: t.album ?? '',
      genre: t.genre ?? '',
      trackNumber: t.trackNumber ? String(t.trackNumber) : '',
      discNumber: t.discNumber ? String(t.discNumber) : '',
      year: t.year ? String(t.year) : '',
    };
    metadataMessage = '';
    metadataEditorOpen = true;
  }

  async function saveMetadataEdit() {
    if (!selectedTrackDetails || metadataSaving || !nativeAudioAvailable) return;
    const title = metadataDraft.title.trim();
    if (!title) { metadataMessage = 'A title is required.'; return; }
    const toNum = (v: string) => (v.trim() ? Number.parseInt(v, 10) : null);
    const update: TrackMetadataUpdate = {
      title,
      artist: metadataDraft.artist.trim() || null,
      album: metadataDraft.album.trim() || null,
      genre: metadataDraft.genre.trim() || null,
      trackNumber: toNum(metadataDraft.trackNumber),
      discNumber: toNum(metadataDraft.discNumber),
      year: toNum(metadataDraft.year),
    };
    if (
      [update.trackNumber, update.discNumber].some(v => v !== null && (!Number.isInteger(v) || v < 1 || v > 9999)) ||
      (update.year !== null && (!Number.isInteger(update.year) || update.year < 1000 || update.year > 9999))
    ) {
      metadataMessage = 'Track and disc must be 1–9999; year must be 1000–9999.';
      return;
    }
    metadataSaving = true;
    metadataMessage = '';
    try {
      const saved = await updateTrackMetadata(selectedTrackDetails.id, update);
      selectedTrackDetails = saved;
      metadataEditorOpen = false;
      metadataMessage = 'Saved to your MOTE library.';
      const patch = (list: LibraryTrack[]) =>
        list.map(item =>
          item.id === saved.id
            ? { ...item, title: saved.title, artist: saved.artist, album: saved.album, genre: saved.genre, trackNumber: saved.trackNumber, discNumber: saved.discNumber, year: saved.year }
            : item
        );
      songs = patch(songs);
      recentlyPlayed = patch(recentlyPlayed);
      collectionTracks = patch(collectionTracks);
      searchResults = patch(searchResults);
    } catch (error) {
      metadataMessage = String(error);
    } finally {
      metadataSaving = false;
    }
  }

  async function confirmDeleteTrack() {
    const target = deleteTargetTrack;
    if (!target || deleteBusy) return;
    deleteBusy = true;
    deleteError = '';
    try {
      if (!nativeAudioAvailable) {
        previewQueue = previewQueue.filter(t => t.id !== target.id);
        songs = songs.filter(t => t.id !== target.id);
        deleteTargetTrack = null;
        showQueueNotice(`Removed "${target.title}".`);
        return;
      }
      await deleteTrackFromDevice(target.id);
      songs = songs.filter(t => t.id !== target.id);
      recentlyPlayed = recentlyPlayed.filter(t => t.id !== target.id);
      collectionTracks = collectionTracks.filter(t => t.id !== target.id);
      searchResults = searchResults.filter(t => t.id !== target.id);
      if (selectedTrackDetails?.id === target.id) { detailsOpen = false; selectedTrackDetails = null; }
      deleteTargetTrack = null;
      showQueueNotice(`Deleted "${target.title}".`);
      void loadStats();
    } catch (error) {
      deleteError = String(error);
    } finally {
      deleteBusy = false;
    }
  }

  // Sleep Timer & Equalizer
  async function applySleepTimer(minutes: number | null, endOfTrack = false) {
    if (!nativeAudioAvailable) return;
    try {
      await setSleepTimer(minutes, endOfTrack);
      sleepTimerModalOpen = false;
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function clearSleepTimer() {
    if (!nativeAudioAvailable) return;
    try {
      await cancelSleepTimer();
      sleepTimerModalOpen = false;
      await refreshPlayback(true);
    } catch (error) {
      playerError = String(error);
    }
  }

  async function loadAudioLabPreference() {
    try {
      const raw = await getUserPreference('audio-lab-eq');
      if (!raw) return;
      const val = JSON.parse(raw) as { enabled?: boolean; bandsDb?: number[] };
      if (typeof val.enabled === 'boolean' && Array.isArray(val.bandsDb) && val.bandsDb.length === 5) {
        audioLabEnabled = val.enabled;
        audioLabBands = val.bandsDb;
        await setAudioEqualizer(audioLabEnabled, audioLabBands).catch(() => {});
      }
    } catch {}
  }

  async function saveAudioLab() {
    if (audioLabBusy || !nativeAudioAvailable) return;
    audioLabBusy = true;
    audioLabMessage = '';
    try {
      await setAudioEqualizer(audioLabEnabled, audioLabBands);
      await setUserPreference('audio-lab-eq', JSON.stringify({ enabled: audioLabEnabled, bandsDb: audioLabBands }));
      audioLabMessage = audioLabEnabled ? 'Equalizer active.' : 'Equalizer off.';
    } catch (error) {
      audioLabMessage = String(error);
    } finally {
      audioLabBusy = false;
    }
  }

  // Backups
  async function handleExportUserData() {
    if (!nativeAudioAvailable || backupBusy) return;
    backupBusy = true;
    backupMessage = '';
    try {
      const data = await exportUserData();
      backupJsonContent = JSON.stringify(data, null, 2);
      backupExportSummary = summarizeBackup(data);
      backupExportMessage = '';
      try {
        backupShareAvailable = !!navigator.canShare?.({ files: [new File([backupJsonContent], 'mote-backup.json', { type: 'application/json' })] });
      } catch {
        backupShareAvailable = false;
      }
      backupJsonModalOpen = true;
    } catch {
      backupMessage = 'Could not export backup.';
    } finally {
      backupBusy = false;
    }
  }

  async function copyBackup() {
    if (backupTransferBusy) return;
    backupTransferBusy = true;
    try {
      await navigator.clipboard.writeText(backupJsonContent);
      backupExportMessage = 'Copied JSON to clipboard.';
    } catch {
      backupExportMessage = 'Select and copy the JSON text manually.';
    } finally {
      backupTransferBusy = false;
    }
  }

  async function shareBackup() {
    if (backupTransferBusy) return;
    backupTransferBusy = true;
    try {
      const file = new File([backupJsonContent], `mote-backup-${new Date().toISOString().slice(0, 10)}.json`, { type: 'application/json' });
      await navigator.share({ files: [file], title: 'MOTE backup' });
      backupExportMessage = 'Backup shared.';
    } catch {
      backupExportMessage = 'Could not open share sheet.';
    } finally {
      backupTransferBusy = false;
    }
  }

  function reviewBackup() {
    restoreMessage = '';
    if (!restoreText.trim()) { restoreData = null; return; }
    try { restoreData = parseBackup(restoreText); }
    catch (error) { restoreData = null; restoreMessage = error instanceof Error ? error.message : String(error); }
  }

  async function readBackupFile(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    if (file.size > MAX_BACKUP_BYTES) { restoreMessage = 'Backup must be smaller than 20 MB.'; return; }
    restoreReading = true;
    try {
      restoreText = await file.text();
      reviewBackup();
    } catch {
      restoreMessage = 'Could not read selected file.';
    } finally {
      restoreReading = false;
    }
  }

  async function restoreBackup() {
    if (!restoreData || backupBusy || !nativeAudioAvailable) return;
    backupBusy = true;
    restoreMessage = '';
    try {
      const sum = await importUserData(restoreData);
      backupMessage = `Restored ${sum.favoritesRestored} favorites, ${sum.playlistsRestored} playlists.`;
      restoreCompleted = true;
      restoreData = null;
      restoreText = '';
      await Promise.allSettled([refreshPlaylists(), loadSongs(), loadStats()]);
    } catch {
      restoreMessage = 'Could not restore this backup.';
    } finally {
      backupBusy = false;
    }
  }

  // Browser Preview Helpers
  function resetPreviewOrder(currentIndex: number) {
    const indices = previewQueue.map((_, i) => i).filter(i => i !== currentIndex);
    for (let i = indices.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [indices[i], indices[j]] = [indices[j], indices[i]];
    }
    previewShuffleOrder = currentIndex >= 0 ? [currentIndex, ...indices] : indices;
    previewShuffleCursor = currentIndex >= 0 ? 0 : -1;
  }

  function browserPreviewSnapshot(): PlaybackState | null {
    const current = previewQueue[previewQueueIndex];
    if (!current) return null;
    const durationMs = previewAudio && Number.isFinite(previewAudio.duration)
      ? Math.round(previewAudio.duration * 1000)
      : current.durationMs ?? 0;
    const hasNext = previewRepeatMode === 'all' || previewRepeatMode === 'one' || (previewQueueIndex < previewQueue.length - 1);
    const hasPrevious = previewRepeatMode === 'all' || previewQueueIndex > 0 || (previewAudio?.currentTime ?? 0) > 3;
    return {
      hasTrack: true,
      trackId: current.id,
      artworkKey: `browser-preview://${current.id}`,
      queueRevision: 1,
      queueUpdating: false,
      queueCount: previewQueue.length,
      queueIndex: previewQueueIndex,
      title: current.title,
      artist: current.artist || 'On this computer',
      playing: !!previewAudio && !previewAudio.paused && !previewAudio.ended,
      repeatMode: previewRepeatMode,
      shuffleEnabled: previewShuffle,
      hasNext,
      hasPrevious,
      positionMs: Math.max(0, Math.round((previewAudio?.currentTime ?? 0) * 1000)),
      durationMs,
      error: null,
    };
  }

  function syncBrowserPreviewPlayback() {
    if (nativeAudioAvailable || previewQueueIndex < 0) return;
    applyPlaybackSnapshot(browserPreviewSnapshot());
  }

  function handleBrowserPreviewEnded() {
    if (previewRepeatMode === 'one' && previewAudio) {
      previewAudio.currentTime = 0;
      void previewAudio.play().catch(() => {});
      return;
    }
    if (browserPreviewSnapshot()?.hasNext) void skipTrack(true);
    else syncBrowserPreviewPlayback();
  }

  function readBrowserAudioDuration(url: string): Promise<number> {
    return new Promise(resolve => {
      const probe = document.createElement('audio');
      probe.preload = 'metadata';
      const done = (v: number) => { probe.removeAttribute('src'); probe.load(); resolve(v); };
      probe.addEventListener('loadedmetadata', () => done(Number.isFinite(probe.duration) ? Math.round(probe.duration * 1000) : 0), { once: true });
      probe.addEventListener('error', () => done(0), { once: true });
      probe.src = url;
    });
  }

  function ensureBrowserAnalyser() {
    if (previewAnalyser || !previewAudio || typeof AudioContext === 'undefined') return;
    try {
      const ctx = new AudioContext();
      const src = ctx.createMediaElementSource(previewAudio);
      const analyser = ctx.createAnalyser();
      analyser.fftSize = 64;
      analyser.smoothingTimeConstant = 0.78;
      src.connect(analyser);
      analyser.connect(ctx.destination);
      previewAudioCtx = ctx;
      previewAnalyser = analyser;
    } catch {}
  }

  $effect(() => {
    const active = !nativeAudioAvailable && playback?.playing && tab === 'Home' && !settings && !motionReduced && !documentHidden && !!previewAnalyser;
    if (!active) {
      if (spectrumFrameId) { cancelAnimationFrame(spectrumFrameId); spectrumFrameId = 0; }
      previewSpectrum = null;
      return;
    }
    const bins = new Uint8Array(previewAnalyser!.frequencyBinCount);
    const sample = () => {
      previewAnalyser?.getByteFrequencyData(bins);
      const step = Math.max(1, Math.floor(bins.length / 5));
      previewSpectrum = [0, 1, 2, 3, 4].map(i => (bins[Math.min(bins.length - 1, i * step + 1)] ?? 0) / 255);
      spectrumFrameId = requestAnimationFrame(sample);
    };
    spectrumFrameId = requestAnimationFrame(sample);
    return () => {
      if (spectrumFrameId) { cancelAnimationFrame(spectrumFrameId); spectrumFrameId = 0; }
    };
  });

  async function importBrowserAudio(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const files = Array.from(input.files ?? []);
    input.value = '';
    if (nativeAudioAvailable || !files.length) return;
    scanning = true;
    const supported = files.filter(f => f.type.startsWith('audio/') || /\.(mp3|m4a|aac|wav|ogg|opus|flac|webm)$/i.test(f.name));
    const additions: LibraryTrack[] = [];
    for (const file of supported) {
      const key = `${file.name}:${file.size}:${file.lastModified}`;
      if (previewFileKeys.has(key)) continue;
      previewFileKeys.add(key);
      const url = URL.createObjectURL(file);
      const [durationMs, meta] = await Promise.all([
        readBrowserAudioDuration(url),
        readBrowserAudioMetadata(file).catch(() => ({ title: undefined, artist: undefined, album: undefined, artwork: undefined })),
      ]);
      const id = nextPreviewTrackId++;
      previewAudioUrls.set(id, url);
      const art = meta.artwork ? URL.createObjectURL(meta.artwork) : undefined;
      if (art) previewArtworkUrls.set(id, art);
      additions.push({
        id,
        title: meta.title || file.name.replace(/\.[^.]+$/, ''),
        artist: meta.artist || null,
        album: meta.album || null,
        genre: null,
        trackNumber: null,
        discNumber: null,
        year: null,
        durationMs,
        favorite: false,
        playCount: 0,
        previewArtwork: art,
      });
    }
    if (additions.length) {
      songs = [...songs, ...additions];
      libraryInitialized = true;
      if (!playback?.hasTrack) {
        await playBrowserPreviewTrack(additions[0].id, songs);
      }
      showQueueNotice(`Added ${additions.length} ${additions.length === 1 ? 'song' : 'songs'}.`);
    }
    scanning = false;
  }

  async function playBrowserPreviewTrack(id: number, sourceList: readonly LibraryTrack[] = songs) {
    const queue = sourceList.filter(t => previewAudioUrls.has(t.id));
    const idx = queue.findIndex(t => t.id === id);
    if (idx < 0 || !previewAudio) return;
    previewQueue = queue;
    previewQueueIndex = idx;
    resetPreviewOrder(idx);
    await startBrowserPreviewQueueIndex(idx);
  }

  async function startBrowserPreviewQueueIndex(index: number) {
    const track = previewQueue[index];
    const url = track ? previewAudioUrls.get(track.id) : null;
    if (!track || !url || !previewAudio) return;
    previewQueueIndex = index;
    previewAudio.pause();
    previewAudio.src = url;
    previewAudio.currentTime = 0;
    ensureBrowserAnalyser();
    applyPlaybackSnapshot(browserPreviewSnapshot());
    try {
      if (previewAudioCtx?.state === 'suspended') await previewAudioCtx.resume();
      await previewAudio.play();
    } catch (error) {
      playerError = String(error);
    }
    syncBrowserPreviewPlayback();
  }

  // Android Back & Hardware Navigation
  function handleBackAction(): boolean {
    if (deleteTargetTrack) { deleteTargetTrack = null; return true; }
    if (restoreOpen) { restoreOpen = false; return true; }
    if (backupJsonModalOpen) { backupJsonModalOpen = false; return true; }
    if (playlistPickerTrack) { closeAddToPlaylist(); return true; }
    if (sleepTimerModalOpen) { sleepTimerModalOpen = false; return true; }
    if (metadataEditorOpen) { metadataEditorOpen = false; return true; }
    if (detailsOpen) { detailsOpen = false; return true; }
    if (queueOpen) { closeQueue(); return true; }
    if (menuSheetOpen) { menuSheetOpen = false; return true; }
    if (onboardingOpen) { onboardingOpen = false; try { localStorage.setItem('mote-onboarded', 'true'); } catch {} return true; }
    if (settings) {
      if (settingsPage) settingsPage = null;
      else settings = false;
      return true;
    }
    if (tab === 'Library') {
      if (selectedAlbum || selectedArtist || selectedPlaylist) {
        selectedAlbum = null;
        selectedArtist = null;
        selectedPlaylist = null;
        coverPickerOpen = false;
        return true;
      }
      if (libraryCategory !== 'Hub') {
        libraryCategory = 'Hub';
        void loadRecentlyPlayed();
        return true;
      }
      tab = 'Home';
      return true;
    }
    if (tab === 'Search') {
      if (query) { query = ''; return true; }
      tab = 'Home';
      return true;
    }
    return false;
  }

  onMount(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && handleBackAction()) e.preventDefault();
    };
    const onVisibilityChange = () => {
      documentHidden = document.hidden;
      if (!document.hidden && nativeAudioAvailable) {
        void syncPlaybackHistory().catch(() => {}).then(() => refreshPlayback(true));
      }
    };
    const motionPref = window.matchMedia('(prefers-reduced-motion: reduce)');
    const onMotionPrefChange = (e: MediaQueryListEvent) => { systemReducedMotion = e.matches; };

    window.addEventListener('keydown', onKeyDown);
    document.addEventListener('visibilitychange', onVisibilityChange);
    motionPref.addEventListener('change', onMotionPrefChange);
    const unlistenBack = nativeAudioAvailable ? registerAndroidBack(handleBackAction) : null;

    if (!nativeAudioAvailable) {
      libraryInitialized = true;
      previewAudio = new Audio();
      previewAudio.preload = 'metadata';
      const sync = () => syncBrowserPreviewPlayback();
      const ended = () => handleBrowserPreviewEnded();
      previewAudio.addEventListener('timeupdate', sync);
      previewAudio.addEventListener('loadedmetadata', sync);
      previewAudio.addEventListener('play', sync);
      previewAudio.addEventListener('pause', sync);
      previewAudio.addEventListener('ended', ended);
      return () => {
        previewAudio?.pause();
        previewAudio?.removeEventListener('timeupdate', sync);
        previewAudio?.removeEventListener('loadedmetadata', sync);
        previewAudio?.removeEventListener('play', sync);
        previewAudio?.removeEventListener('pause', sync);
        previewAudio?.removeEventListener('ended', ended);
        previewAudioCtx?.close().catch(() => {});
        previewAudio = null;
        window.removeEventListener('keydown', onKeyDown);
        document.removeEventListener('visibilitychange', onVisibilityChange);
        motionPref.removeEventListener('change', onMotionPrefChange);
        unlistenBack?.();
      };
    }

    void loadAudioLabPreference();
    void loadPlaylistCoverPreferences();
    void syncFolderGrants().catch(() => {});
    void loadSongs();
    void loadRecentlyPlayed();
    void loadStats();
    void refreshPlaylists().catch(() => {});
    void syncPlaybackHistory().catch(() => {}).then(() => refreshPlayback(true));

    const pollPlayback = window.setInterval(() => void refreshPlayback(), 1000);
    const pollHistory = window.setInterval(() => {
      if (!documentHidden) void syncPlaybackHistory().catch(() => {});
    }, 15000);

    return () => {
      window.clearInterval(pollPlayback);
      window.clearInterval(pollHistory);
      window.removeEventListener('keydown', onKeyDown);
      document.removeEventListener('visibilitychange', onVisibilityChange);
      motionPref.removeEventListener('change', onMotionPrefChange);
      unlistenBack?.();
    };
  });

  onDestroy(() => {
    if (artworkCrossfadeTimer !== null) window.clearTimeout(artworkCrossfadeTimer);
    if (queueNoticeTimer !== null) window.clearTimeout(queueNoticeTimer);
    if (tabPageEnterFrame) window.cancelAnimationFrame(tabPageEnterFrame);
  });

  const sortSelectOptions: SelectOption[] = [
    { value: 'recent', label: 'Recent' },
    { value: 'title', label: 'Title' },
    { value: 'artist', label: 'Artist' },
    { value: 'album', label: 'Album' },
    { value: 'duration', label: 'Duration' },
  ];

  const albumSortOptions: SelectOption[] = [
    { value: 'title', label: 'Title' },
    { value: 'artist', label: 'Artist' },
    { value: 'year', label: 'Year' },
    { value: 'tracks', label: 'Songs' },
  ];

  const artistSortOptions: SelectOption[] = [
    { value: 'name', label: 'A–Z' },
    { value: 'tracks', label: 'Most songs' },
    { value: 'albums', label: 'Most albums' },
  ];

  const playlistSortOptions: SelectOption[] = [
    { value: 'name', label: 'A–Z' },
    { value: 'tracks', label: 'Songs' },
    { value: 'recent', label: 'Newest' },
  ];

  const hasMiniPlayer = $derived(tab !== 'Home' && !settings && !!playback?.hasTrack);
</script>

<input
  type="file"
  accept="audio/*"
  multiple
  class="sr-only"
  bind:this={browserAudioInput}
  onchange={importBrowserAudio}
/>

{#if onboardingOpen}
  <WelcomeDialog
    {scanning}
    folderActionDisabled={removingFolderSourceId !== null}
    {libraryMessage}
    {onboardingScanDone}
    songsCount={songs.length}
    {nativeAudioAvailable}
    {nativeOnlyNotice}
    {onboardingError}
    onStartScan={scanMusic}
    onScanFolder={scanFolderMusic}
    onDismiss={() => {
      onboardingOpen = false;
      try { localStorage.setItem('mote-onboarded', 'true'); } catch {}
    }}
  />
{/if}

<div class="app-shell">
  <main
    class="content"
    class:in-home={tab === 'Home' && !settings}
    class:with-mini-player={hasMiniPlayer}
    class:in-settings={settings}
    class:tab-page-enter={tabPageEnter}
    bind:this={contentElement}
  >
    {#if settings}
      <!-- Full-screen Settings View (opened via ⋮ menu, never a navbar tab) -->
      <header class="page-header">
        <div class="page-header-left">
          <button
            type="button"
            class="icon-button-ghost"
            aria-label="Back"
            onclick={() => { if (settingsPage) settingsPage = null; else settings = false; }}
          >
            <ArrowLeft size={22} weight="regular" />
          </button>
          <h1 id="settings-title" tabindex="-1">
            {settingsPage === 'playback' ? 'equalizer' : settingsPage === 'library' ? 'library data' : settingsPage === 'backup' ? 'backups' : 'settings'}
          </h1>
        </div>
      </header>

      {#if settingsPage === null}
        <section class="settings-section">
          <h2>player</h2>
          <div class="setting-card">
            <button type="button" class="toggle-row" onclick={() => settingsPage = 'playback'}>
              <div>
                <strong>Equalizer</strong>
                <small>{audioLabEnabled ? '5-band EQ active' : 'Off'}</small>
              </div>
              <CaretRight size={16} weight="regular" />
            </button>
            <button
              type="button"
              class="toggle-row"
              onclick={() => {
                hapticsEnabled = !hapticsEnabled;
                try { localStorage.setItem('mote-haptics', String(hapticsEnabled)); } catch {}
                if (hapticsEnabled) triggerHaptic(15);
              }}
            >
              <div>
                <strong>Tactile feedback</strong>
                <small>Subtle vibration on playback controls</small>
              </div>
              <span class="switch" class:on={hapticsEnabled} role="switch" aria-checked={hapticsEnabled}>
                <span class="switch-knob"></span>
              </span>
            </button>
            <button
              type="button"
              class="toggle-row"
              onclick={() => {
                userReducedMotion = !userReducedMotion;
                try { localStorage.setItem('mote-reduced-motion', String(userReducedMotion)); } catch {}
              }}
            >
              <div>
                <strong>Reduce motion</strong>
                <small>Disable continuous orbital &amp; transition motion</small>
              </div>
              <span class="switch" class:on={userReducedMotion} role="switch" aria-checked={userReducedMotion}>
                <span class="switch-knob"></span>
              </span>
            </button>
          </div>
        </section>

        <section class="settings-section">
          <h2>collection</h2>
          <div class="setting-card">
            <button type="button" class="toggle-row" onclick={() => {
              settingsPage = 'library';
              void loadFolderSources();
              void loadStats();
              void loadLibraryHealth();
            }}>
              <div>
                <strong>Music sources &amp; index</strong>
                <small>Folders, scan media, library health</small>
              </div>
              <CaretRight size={16} weight="regular" />
            </button>
            <button type="button" class="toggle-row" onclick={() => settingsPage = 'backup'}>
              <div>
                <strong>Backup &amp; restore</strong>
                <small>Export or import favorites, playlists &amp; edits</small>
              </div>
              <CaretRight size={16} weight="regular" />
            </button>
          </div>
        </section>

        <div class="about">
          <MoteLogo size={28} showWordmark wordmarkSize={15} wordmarkBelow />
          <p>Sound, without noise.</p>
          <span>Version 1.0.0 · Offline player</span>
        </div>

      {:else if settingsPage === 'playback'}
        <section class="settings-section">
          <div class="setting-card">
            <button
              type="button"
              class="toggle-row"
              onclick={() => { audioLabEnabled = !audioLabEnabled; void saveAudioLab(); }}
            >
              <div>
                <strong>Enable 5-band equalizer</strong>
                <small>Applied directly to Media3 audio output</small>
              </div>
              <span class="switch" class:on={audioLabEnabled} role="switch" aria-checked={audioLabEnabled}>
                <span class="switch-knob"></span>
              </span>
            </button>
            <div class="eq-panel">
              {#each audioLabBands as gain, index (index)}
                <label class="eq-band">
                  <span>{EQ_BAND_LABELS[index]}</span>
                  <input
                    type="range"
                    min="-12"
                    max="12"
                    step="0.5"
                    disabled={!audioLabEnabled || !nativeAudioAvailable}
                    value={gain}
                    oninput={(e) => {
                      const next = Number((e.currentTarget as HTMLInputElement).value);
                      audioLabBands = audioLabBands.map((v, i) => i === index ? next : v);
                    }}
                    onchange={saveAudioLab}
                  />
                  <span>{gain > 0 ? `+${gain}` : gain} dB</span>
                </label>
              {/each}
              <div class="filter-pills" style="flex-wrap: wrap; margin-top: 6px;">
                {#each EQ_PRESETS as preset (preset.name)}
                  <button
                    type="button"
                    class="filter-pill"
                    class:active={preset.bands.every((b, i) => b === audioLabBands[i])}
                    disabled={!nativeAudioAvailable}
                    onclick={() => { audioLabBands = [...preset.bands]; audioLabEnabled = true; void saveAudioLab(); }}
                  >
                    {preset.name}
                  </button>
                {/each}
              </div>
              {#if audioLabMessage}<p class="inline-message">{audioLabMessage}</p>{/if}
              {#if !nativeAudioAvailable}<p class="inline-message">{nativeOnlyNotice}</p>{/if}
            </div>
          </div>
        </section>

      {:else if settingsPage === 'library'}
        <section class="settings-section">
          <h2>overview</h2>
          <div class="stats-grid">
            <div class="stat-card"><strong>{libraryStatsData?.trackCount ?? songs.length}</strong><span>Songs</span></div>
            <div class="stat-card"><strong>{libraryStatsData?.albumCount ?? albums.length}</strong><span>Albums</span></div>
            <div class="stat-card"><strong>{libraryStatsData?.artistCount ?? artists.length}</strong><span>Artists</span></div>
            <div class="stat-card"><strong>{libraryStatsData ? formatLibraryDuration(libraryStatsData.totalDurationMs) : '0m'}</strong><span>Duration</span></div>
          </div>
          {#if healthReport && healthReport.totalTracks > 0}
            <p class="inline-message">
              Missing metadata: {healthReport.missingArtist} artist, {healthReport.missingAlbum} album, {healthReport.missingYear} year tags.
            </p>
          {/if}
          <div class="settings-actions-grid">
            <button type="button" class="secondary-btn" disabled={scanning || !nativeAudioAvailable} onclick={scanMusic}>
              <Scan size={16} weight="regular" /><span>Scan device</span>
            </button>
            <button type="button" class="secondary-btn" disabled={scanning || !nativeAudioAvailable} onclick={scanFolderMusic}>
              <FolderOpen size={16} weight="regular" /><span>Add folder</span>
            </button>
            <button type="button" class="secondary-btn" disabled={scanning || !nativeAudioAvailable} onclick={handleRescanFolders}>
              <ArrowsClockwise size={16} weight="regular" /><span>Rescan folders</span>
            </button>
            <button type="button" class="secondary-btn" disabled={!nativeAudioAvailable} onclick={handleClearHistory}>
              <Trash size={16} weight="regular" /><span>Clear history</span>
            </button>
          </div>
          <div style="margin-top: 12px;">
            <button type="button" class="danger-btn" disabled={!nativeAudioAvailable || scanning} onclick={handleRebuildIndex}>
              Rebuild library index
            </button>
          </div>
          {#if folderSources.length}
            <div style="margin-top: 22px;">
              <h2>added folders</h2>
              <div class="setting-card">
                {#each folderSources as src (src.id)}
                  <div class="toggle-row">
                    <div>
                      <strong dir="auto">{src.displayName}</strong>
                      <small>{src.trackCount} {src.trackCount === 1 ? 'song' : 'songs'}</small>
                    </div>
                    <button
                      type="button"
                      class="secondary-btn"
                      disabled={removingFolderSourceId === src.id}
                      onclick={() => removeFolderMusicSource(src)}
                    >
                      Remove
                    </button>
                  </div>
                {/each}
              </div>
            </div>
          {/if}
          {#if folderSourceMessage || libraryMessage}
            <p class="inline-message">{folderSourceMessage || libraryMessage}</p>
          {/if}
        </section>

      {:else if settingsPage === 'backup'}
        <section class="settings-section">
          <h2>export &amp; import</h2>
          <div class="settings-actions-grid">
            <button type="button" class="primary-btn" disabled={!nativeAudioAvailable || backupBusy} onclick={handleExportUserData}>
              <DownloadSimple size={16} weight="regular" /><span>Export backup</span>
            </button>
            <button type="button" class="secondary-btn" disabled={!nativeAudioAvailable || backupBusy} onclick={() => { restoreOpen = true; restoreCompleted = false; restoreMessage = ''; }}>
              <UploadSimple size={16} weight="regular" /><span>Import backup</span>
            </button>
          </div>
          {#if backupMessage}<p class="inline-message">{backupMessage}</p>{/if}
          {#if !nativeAudioAvailable}<p class="inline-message">{nativeOnlyNotice}</p>{/if}
        </section>
      {/if}

    {:else if tab === 'Home'}
      <!-- TAB 01: HOME (MAIN PLAYER SCREEN) -->
      <div class="home-screen" style="display:flex;flex-direction:column;flex:1;min-height:0;justify-content:space-between;">
        <header class="home-header">
          <MoteLogo size={22} showWordmark wordmarkSize={15} />
          <div class="header-actions">
            <button
              type="button"
              class="icon-button-ghost"
              class:active-icon={playback?.sleepTimerActive}
              aria-label="Playback queue"
              onclick={openQueue}
            >
              <Queue size={22} weight="regular" />
            </button>
            <button
              type="button"
              class="icon-button-ghost"
              aria-label="Player options"
              onclick={() => menuSheetOpen = true}
            >
              <DotsThreeVertical size={22} weight="bold" />
            </button>
          </div>
        </header>

        <section class="player-stage" aria-label="Now playing">
          <div
            class="player-art-frame"
            class:idle={!playback?.hasTrack || !playerArtwork}
            role="region"
            aria-label="Current track artwork"
            bind:this={homeArtEl}
            onpointerdown={onArtPointerDown}
            onpointerup={onArtPointerUp}
            onpointercancel={onArtPointerCancel}
          >
            {#if playback?.hasTrack && playerArtwork}
              {#if previousPlayerArtwork}
                <img class="player-art-crossfade-prev" src={previousPlayerArtwork} alt="" />
              {/if}
              {#key playback.artworkKey}
                <img
                  class="player-art-image art-image"
                  class:artwork-crossfade-in={!motionReduced}
                  src={playerArtwork}
                  alt={displayTrackTitle}
                />
              {/key}
            {:else}
              <BrandArtworkFallback
                variant="hero"
                seed={playback?.trackId ?? playback?.artworkKey ?? 'mote'}
                playing={playback?.playing ?? false}
                active={tab === 'Home' && !settings && !documentHidden}
                motionReduced={motionReduced}
              />
            {/if}
          </div>

          <div class="player-meta" bind:this={homeMetaEl}>
            <div class="player-meta-head">
              <h1 class:idle-greeting={!playback?.hasTrack} dir="auto">{displayTrackTitle}</h1>
              {#if playback?.hasTrack}
                <AudioVisualizer
                  playing={playback.playing}
                  active={tab === 'Home' && !settings && !documentHidden}
                  spectrum={previewSpectrum}
                  motionReduced={motionReduced}
                />
              {/if}
            </div>
            <p class:idle-tagline={!playback?.hasTrack} dir="auto">{displayTrackArtist}</p>
          </div>

          <ProgressBar
            positionMs={playback?.positionMs ?? 0}
            durationMs={playback?.durationMs ?? 0}
            playing={playback?.playing ?? false}
            active={tab === 'Home' && !settings && !documentHidden}
            disabled={!playback?.hasTrack}
            motionReduced={motionReduced}
            onSeek={seekToMs}
          />

          <div class="player-controls">
            <button
              type="button"
              class="player-mode"
              aria-label="Shuffle"
              aria-pressed={playback?.shuffleEnabled ?? false}
              disabled={!playback?.hasTrack || shuffleBusy}
              onclick={toggleShuffle}
            >
              <Shuffle size={20} weight="regular" />
            </button>

            <button
              type="button"
              class="player-skip"
              aria-label="Previous track"
              disabled={!playback?.hasTrack || !playback.hasPrevious}
              onclick={() => skipTrack(false)}
            >
              <SkipBack size={22} weight="fill" />
            </button>

            <button
              type="button"
              class="player-main-control"
              bind:this={homePlayEl}
              aria-label={playback?.playing ? 'Pause' : 'Play'}
              onclick={toggle}
            >
              <PlayPauseIcon playing={playback?.playing ?? false} size={24} {motionReduced} />
            </button>

            <button
              type="button"
              class="player-skip"
              aria-label="Next track"
              disabled={!playback?.hasTrack || !playback.hasNext}
              onclick={() => skipTrack(true)}
            >
              <SkipForward size={22} weight="fill" />
            </button>

            <button
              type="button"
              class="player-mode"
              aria-label="Repeat"
              aria-pressed={!!playback && playback.repeatMode !== 'off'}
              disabled={!playback?.hasTrack || repeatBusy}
              onclick={toggleRepeat}
            >
              {#if playback?.repeatMode === 'one'}
                <RepeatOnce size={20} weight="regular" />
              {:else}
                <Repeat size={20} weight="regular" />
              {/if}
            </button>
          </div>

          {#if !playback?.hasTrack && libraryInitialized && songs.length === 0}
            <div class="idle-cta-row">
              {#if nativeAudioAvailable}
                <button type="button" class="primary-btn" disabled={scanning} onclick={scanMusic}>
                  <Scan size={16} weight="regular" /><span>Find music</span>
                </button>
                <button type="button" class="secondary-btn" disabled={scanning} onclick={scanFolderMusic}>
                  <FolderOpen size={16} weight="regular" /><span>Choose folder</span>
                </button>
              {:else}
                <button type="button" class="primary-btn" onclick={openAudio}>
                  <FolderOpen size={16} weight="regular" /><span>Open audio files</span>
                </button>
              {/if}
            </div>
          {/if}
        </section>
      </div>

    {:else if tab === 'Library'}
      <!-- TAB 02: LIBRARY (HUB + COMPACT SECTIONS) -->
      <div class="library-screen">
        {#if libraryCategory === 'Hub'}
          <header class="page-header">
            <div class="page-header-left">
              <h1>library</h1>
            </div>
            <div class="header-actions">
              <button type="button" class="icon-button-ghost" aria-label="Library options" onclick={() => menuSheetOpen = true}>
                <DotsThreeVertical size={22} weight="bold" />
              </button>
            </div>
          </header>

          <div class="library-hub-grid" role="list">
            <button type="button" class="library-tile" onclick={() => openLibraryCategory('Songs')}>
              <span class="library-tile-icon"><MusicNote size={22} weight="regular" /></span>
              <span class="library-tile-foot">
                <span>songs</span>
                <CaretRight size={14} weight="regular" />
              </span>
            </button>
            <button type="button" class="library-tile" onclick={() => openLibraryCategory('Albums')}>
              <span class="library-tile-icon"><VinylRecord size={22} weight="regular" /></span>
              <span class="library-tile-foot">
                <span>albums</span>
                <CaretRight size={14} weight="regular" />
              </span>
            </button>
            <button type="button" class="library-tile" onclick={() => openLibraryCategory('Artists')}>
              <span class="library-tile-icon"><User size={22} weight="regular" /></span>
              <span class="library-tile-foot">
                <span>artists</span>
                <CaretRight size={14} weight="regular" />
              </span>
            </button>
            <button type="button" class="library-tile" onclick={() => openLibraryCategory('Playlists')}>
              <span class="library-tile-icon"><PlaylistIcon size={22} weight="regular" /></span>
              <span class="library-tile-foot">
                <span>playlists</span>
                <CaretRight size={14} weight="regular" />
              </span>
            </button>
          </div>

          <section aria-label="Recently played">
            <div class="section-heading">
              <h2>recently played</h2>
              {#if songs.length > 0}
                <button type="button" class="section-heading-action" onclick={() => openLibraryCategory('Songs')}>
                  <span>all</span>
                  <CaretRight size={14} weight="regular" />
                </button>
              {/if}
            </div>

            {#if recentlyPlayed.length > 0}
              <div class="song-list library-section-fade">
                {#each recentlyPlayed as song (song.id)}
                  <SongRow
                    {song}
                    active={isCurrentTrack(song)}
                    isPlaying={playback?.playing ?? false}
                    pending={favoritePending.includes(song.id)}
                    queuePending={queueAdding}
                    onPlay={(id) => playSong(id, recentlyPlayed)}
                    onFavorite={favoriteSong}
                    onAdd={openAddToPlaylist}
                    onQueue={(s) => addSongToQueue(s, false)}
                    onQueueNext={(s) => addSongToQueue(s, true)}
                    onDetails={openTrackDetails}
                    onDelete={(s) => deleteTargetTrack = s}
                  />
                {/each}
              </div>
            {:else if songs.length > 0}
              <div class="song-list library-section-fade">
                {#each songs.slice(0, 8) as song (song.id)}
                  <SongRow
                    {song}
                    active={isCurrentTrack(song)}
                    isPlaying={playback?.playing ?? false}
                    pending={favoritePending.includes(song.id)}
                    queuePending={queueAdding}
                    onPlay={(id) => playSong(id, songs)}
                    onFavorite={favoriteSong}
                    onAdd={openAddToPlaylist}
                    onQueue={(s) => addSongToQueue(s, false)}
                    onQueueNext={(s) => addSongToQueue(s, true)}
                    onDetails={openTrackDetails}
                    onDelete={(s) => deleteTargetTrack = s}
                  />
                {/each}
              </div>
            {:else if libraryInitialized}
              <div class="center-empty">
                <h2>No local music yet</h2>
                <p>Scan your device storage or choose a folder to build your offline collection.</p>
                <button
                  type="button"
                  class="primary-btn"
                  disabled={scanning}
                  onclick={nativeAudioAvailable ? scanMusic : openAudio}
                >
                  {nativeAudioAvailable ? 'Scan device music' : 'Open audio files'}
                </button>
              </div>
            {/if}
          </section>

        {:else}
          <!-- Drill-down into Songs / Albums / Artists / Playlists -->
          <header class="page-header">
            <div class="page-header-left">
              <button
                type="button"
                class="icon-button-ghost"
                aria-label="Back to library"
                onclick={() => {
                  if (selectedAlbum || selectedArtist || selectedPlaylist) {
                    selectedAlbum = null;
                    selectedArtist = null;
                    selectedPlaylist = null;
                    coverPickerOpen = false;
                  } else {
                    libraryCategory = 'Hub';
                    void loadRecentlyPlayed();
                  }
                }}
              >
                <ArrowLeft size={22} weight="regular" />
              </button>
              <h1 dir="auto">
                {selectedAlbum ? selectedAlbum.title : selectedArtist ? selectedArtist.name : selectedPlaylist ? selectedPlaylist.name : libraryCategory.toLowerCase()}
              </h1>
            </div>
            <button type="button" class="icon-button-ghost" aria-label="Library options" onclick={() => menuSheetOpen = true}>
              <DotsThreeVertical size={22} weight="bold" />
            </button>
          </header>

          {#if !selectedAlbum && !selectedArtist && !selectedPlaylist}
            <div class="library-subtabs" role="tablist" aria-label="Library sections">
              <span
                class="library-subtabs-indicator"
                style:transform={`translateX(${activeSubCategoryIndex * 100}%)`}
                aria-hidden="true"
              ></span>
              {#each subCategories as sub (sub.id)}
                <button
                  type="button"
                  role="tab"
                  class="library-subtab"
                  class:active={libraryCategory === sub.id}
                  aria-selected={libraryCategory === sub.id}
                  onclick={() => openLibraryCategory(sub.id)}
                >
                  {sub.label}
                </button>
              {/each}
            </div>
          {/if}

          {#key libraryCategory}
            <div class="library-section-fade">
              {#if libraryCategory === 'Songs'}
                <div class="library-toolbar">
                  <div class="filter-pills">
                    <button
                      type="button"
                      class="filter-pill"
                      class:active={!songsFilterFavorites}
                      onclick={() => { songsFilterFavorites = false; void loadSongs(); }}
                    >
                      All
                    </button>
                    <button
                      type="button"
                      class="filter-pill"
                      class:active={songsFilterFavorites}
                      onclick={() => { songsFilterFavorites = true; void loadSongs(); }}
                    >
                      Favorites
                    </button>
                  </div>
                  <div class="library-toolbar-actions">
                    <CustomSelect
                      options={sortSelectOptions}
                      value={sort}
                      compact
                      label="Sort songs"
                      onChange={(v) => { sort = v as TrackSort; saveSortPreference(sort); void loadSongs(); }}
                    />
                    <button type="button" class="secondary-btn" style="min-height:30px;padding:0 12px;font-size:12px;" disabled={!displayedSongs.length} onclick={shuffleAllSongs}>
                      <Shuffle size={14} weight="regular" /><span>Shuffle</span>
                    </button>
                  </div>
                </div>

                {#if displayedSongs.length}
                  <div class="song-list">
                    {#each displayedSongs as song (song.id)}
                      <SongRow
                        {song}
                        active={isCurrentTrack(song)}
                        isPlaying={playback?.playing ?? false}
                        pending={favoritePending.includes(song.id)}
                        queuePending={queueAdding}
                        onPlay={(id) => playSong(id, displayedSongs)}
                        onFavorite={favoriteSong}
                        onAdd={openAddToPlaylist}
                        onQueue={(s) => addSongToQueue(s, false)}
                        onQueueNext={(s) => addSongToQueue(s, true)}
                        onDetails={openTrackDetails}
                        onDelete={(s) => deleteTargetTrack = s}
                      />
                    {/each}
                  </div>
                  {#if moreSongs}
                    <button type="button" class="secondary-btn load-more" disabled={libraryBusy} onclick={() => loadSongs(true)}>
                      Load more songs
                    </button>
                  {/if}
                {:else}
                  <div class="center-empty">
                    <h2>{songsFilterFavorites ? 'No favorites yet' : 'No songs indexed'}</h2>
                    <p>{songsFilterFavorites ? 'Heart a track from its menu or player options to find it here.' : 'Scan your device or open local audio files.'}</p>
                  </div>
                {/if}

              {:else if libraryCategory === 'Albums'}
                {#if selectedAlbum}
                  <div class="collection-hero">
                    <div class="collection-art-large">
                      <Artwork id={selectedAlbum.coverTrackId} className="player-art-image" iconSize={34} />
                    </div>
                    <div class="collection-copy">
                      <p class="eyebrow">album</p>
                      <h3 dir="auto">{selectedAlbum.title}</h3>
                      <p dir="auto">
                        {selectedAlbum.artist || 'Unknown artist'} · {selectedAlbum.trackCount} {selectedAlbum.trackCount === 1 ? 'song' : 'songs'}{selectedAlbum.year ? ` · ${selectedAlbum.year}` : ''}
                      </p>
                    </div>
                  </div>
                  <div class="collection-hero-actions">
                    <button type="button" class="primary-btn" disabled={!collectionTracks.length} onclick={() => collectionTracks[0] && playCollectionTrack(collectionTracks[0].id)}>
                      <Play size={15} weight="fill" /><span>Play</span>
                    </button>
                    <button type="button" class="secondary-btn" disabled={!collectionTracks.length} onclick={playCollectionShuffled}>
                      <Shuffle size={15} weight="regular" /><span>Shuffle</span>
                    </button>
                  </div>
                  <div class="song-list">
                    {#each collectionTracks as song, i (song.id)}
                      <SongRow
                        {song}
                        indexLabel={String(song.trackNumber ?? i + 1)}
                        active={isCurrentTrack(song)}
                        isPlaying={playback?.playing ?? false}
                        pending={favoritePending.includes(song.id)}
                        queuePending={queueAdding}
                        onPlay={playCollectionTrack}
                        onFavorite={favoriteSong}
                        onAdd={openAddToPlaylist}
                        onQueue={(s) => addSongToQueue(s, false)}
                        onQueueNext={(s) => addSongToQueue(s, true)}
                        onDetails={openTrackDetails}
                        onDelete={(s) => deleteTargetTrack = s}
                      />
                    {/each}
                  </div>
                  {#if moreCollectionTracks}
                    <button type="button" class="secondary-btn load-more" disabled={collectionBusy} onclick={loadMoreCollectionTracks}>
                      Load more tracks
                    </button>
                  {/if}
                {:else}
                  <div class="library-toolbar">
                    <span class="menu-list-value">{displayedAlbums.length} {displayedAlbums.length === 1 ? 'album' : 'albums'}</span>
                    <CustomSelect
                      options={albumSortOptions}
                      value={albumSort}
                      compact
                      label="Sort albums"
                      onChange={(v) => { albumSort = v as AlbumSort; try { localStorage.setItem('mote-albums-sort', albumSort); } catch {} }}
                    />
                  </div>
                  {#if displayedAlbums.length}
                    <div class="collection-list">
                      {#each displayedAlbums as album (`${album.title}\0${album.artist ?? ''}`)}
                        <button type="button" class="collection-row" onclick={() => openAlbum(album)}>
                          <span class="collection-row-art">
                            <Artwork id={album.coverTrackId} className="player-art-image" iconSize={18} />
                          </span>
                          <span class="collection-meta">
                            <strong dir="auto">{album.title}</strong>
                            <small dir="auto">{album.artist || 'Unknown artist'} · {album.trackCount} {album.trackCount === 1 ? 'song' : 'songs'}</small>
                          </span>
                          <CaretRight size={16} weight="regular" />
                        </button>
                      {/each}
                    </div>
                    {#if moreAlbums}
                      <button type="button" class="secondary-btn load-more" onclick={async () => { const next = await getAlbums(albums.length); albums = [...albums, ...next]; moreAlbums = next.length === 100; }}>
                        Load more albums
                      </button>
                    {/if}
                  {:else}
                    <div class="center-empty">
                      <h2>No albums found</h2>
                      <p>Albums appear once music files are scanned.</p>
                    </div>
                  {/if}
                {/if}

              {:else if libraryCategory === 'Artists'}
                {#if selectedArtist}
                  <div class="collection-hero">
                    <span class="artist-avatar" style="width:72px;height:72px;background:var(--mote-surface);border:1px solid var(--mote-border);">
                      <User size={28} weight="regular" />
                    </span>
                    <div class="collection-copy">
                      <p class="eyebrow">artist</p>
                      <h3 dir="auto">{selectedArtist.name}</h3>
                      <p>{selectedArtist.albumCount} albums · {selectedArtist.trackCount} songs</p>
                    </div>
                  </div>
                  <div class="collection-hero-actions">
                    <button type="button" class="primary-btn" disabled={!collectionTracks.length} onclick={() => collectionTracks[0] && playCollectionTrack(collectionTracks[0].id)}>
                      <Play size={15} weight="fill" /><span>Play</span>
                    </button>
                    <button type="button" class="secondary-btn" disabled={!collectionTracks.length} onclick={playCollectionShuffled}>
                      <Shuffle size={15} weight="regular" /><span>Shuffle</span>
                    </button>
                  </div>
                  <ArtistAlbums
                    artistName={selectedArtist.name}
                    tracks={collectionTracks}
                    onPlayAlbum={(albumTitle, startId) => { void playAlbum(albumTitle, selectedArtist?.name ?? null, startId); void refreshPlayback(true); }}
                  />
                  <div class="song-list">
                    {#each collectionTracks as song (song.id)}
                      <SongRow
                        {song}
                        active={isCurrentTrack(song)}
                        isPlaying={playback?.playing ?? false}
                        pending={favoritePending.includes(song.id)}
                        queuePending={queueAdding}
                        onPlay={playCollectionTrack}
                        onFavorite={favoriteSong}
                        onAdd={openAddToPlaylist}
                        onQueue={(s) => addSongToQueue(s, false)}
                        onQueueNext={(s) => addSongToQueue(s, true)}
                        onDetails={openTrackDetails}
                        onDelete={(s) => deleteTargetTrack = s}
                      />
                    {/each}
                  </div>
                {:else}
                  <div class="library-toolbar">
                    <span class="menu-list-value">{displayedArtists.length} {displayedArtists.length === 1 ? 'artist' : 'artists'}</span>
                    <CustomSelect
                      options={artistSortOptions}
                      value={artistSort}
                      compact
                      label="Sort artists"
                      onChange={(v) => { artistSort = v as ArtistSort; try { localStorage.setItem('mote-artists-sort', artistSort); } catch {} }}
                    />
                  </div>
                  {#if displayedArtists.length}
                    <ArtistDirectory
                      artists={displayedArtists}
                      alphabetical={artistSort === 'name'}
                      onSelect={(artist) => openArtist(artist)}
                    />
                    {#if moreArtists}
                      <button type="button" class="secondary-btn load-more" onclick={async () => { const next = await getArtists(artists.length); artists = [...artists, ...next]; moreArtists = next.length === 100; }}>
                        Load more artists
                      </button>
                    {/if}
                  {:else}
                    <div class="center-empty">
                      <h2>No artists found</h2>
                      <p>Artists appear once music files are scanned.</p>
                    </div>
                  {/if}
                {/if}

              {:else if libraryCategory === 'Playlists'}
                {#if selectedPlaylist}
                  <div class="collection-hero">
                    <button
                      type="button"
                      class="collection-art-large"
                      style="padding:0;"
                      aria-label="Change playlist cover style"
                      onclick={() => coverPickerOpen = !coverPickerOpen}
                    >
                      <PlaylistCover
                        choice={playlistCovers[String(selectedPlaylist.id)] ?? 'default'}
                        trackId={playlistItems[0]?.trackId ?? null}
                        large
                      />
                    </button>
                    <div class="collection-copy">
                      <p class="eyebrow">playlist</p>
                      <h3 dir="auto">{selectedPlaylist.name}</h3>
                      <p>{selectedPlaylist.trackCount} {selectedPlaylist.trackCount === 1 ? 'song' : 'songs'}</p>
                    </div>
                  </div>

                  {#if coverPickerOpen}
                    <div class="filter-pills" style="margin-top:12px;flex-wrap:wrap;">
                      {#each COVER_PRESETS as preset (preset.value)}
                        <button
                          type="button"
                          class="filter-pill"
                          class:active={(playlistCovers[String(selectedPlaylist.id)] ?? 'default') === preset.value}
                          onclick={() => setPlaylistCoverPreset(preset.value)}
                        >
                          {preset.label}
                        </button>
                      {/each}
                    </div>
                  {/if}

                  <form class="playlist-form" onsubmit={(e) => { e.preventDefault(); void savePlaylist(); }}>
                    <input type="text" placeholder="Rename playlist" bind:value={playlistName} />
                    <button type="submit" class="primary-btn" disabled={playlistBusy || !playlistName.trim()}>Save</button>
                    <button type="button" class="secondary-btn" aria-label="Delete playlist" onclick={deleteCurrentPlaylist}>
                      <Trash size={16} weight="regular" />
                    </button>
                  </form>

                  <div class="collection-hero-actions">
                    <button
                      type="button"
                      class="primary-btn"
                      disabled={!playlistItems.length}
                      onclick={() => selectedPlaylist && playPlaylist(selectedPlaylist.id, null).then(() => refreshPlayback(true))}
                    >
                      <Play size={15} weight="fill" /><span>Play</span>
                    </button>
                    <button
                      type="button"
                      class="secondary-btn"
                      disabled={!playlistItems.length}
                      onclick={async () => {
                        if (!selectedPlaylist || !playlistItems.length) return;
                        const rand = playlistItems[Math.floor(Math.random() * playlistItems.length)];
                        await playPlaylist(selectedPlaylist.id, rand.id);
                        await setShuffle(true);
                        await refreshPlayback(true);
                      }}
                    >
                      <Shuffle size={15} weight="regular" /><span>Shuffle</span>
                    </button>
                  </div>

                  <p class="sr-only" aria-live="polite">{playlistOrderAnnouncement}</p>
                  {#if playlistMessage}<p class="inline-message">{playlistMessage}</p>{/if}

                  <div style="margin-top:12px;">
                    {#each playlistItems as item, idx (item.id)}
                      <div class="playlist-row" animate:flip={{ duration: motionReduced ? 0 : 140 }} use:listReorderGesture={(steps) => void movePlaylistEntryBy(item, steps)}>
                        <span class="queue-number">{idx + 1}</span>
                        <button
                          type="button"
                          class="playlist-open"
                          dir="auto"
                          disabled={!item.available}
                          onclick={() => selectedPlaylist && playPlaylist(selectedPlaylist.id, item.id).then(() => refreshPlayback(true))}
                        >
                          {item.title}
                        </button>
                        <button type="button" class="playlist-move" aria-label={`Move ${item.title} up`} disabled={idx === 0 || playlistBusy} onclick={() => movePlaylistEntryBy(item, -1)}>
                          <CaretUp size={15} weight="regular" />
                        </button>
                        <button type="button" class="playlist-move" aria-label={`Move ${item.title} down`} disabled={idx === playlistItems.length - 1 || playlistBusy} onclick={() => movePlaylistEntryBy(item, 1)}>
                          <CaretDown size={15} weight="regular" />
                        </button>
                        <button type="button" class="playlist-move" aria-label={`Remove ${item.title}`} disabled={playlistBusy} onclick={() => removeFromPlaylist(item)}>
                          <X size={15} weight="regular" />
                        </button>
                      </div>
                    {/each}
                  </div>
                {:else}
                  <form class="playlist-form" onsubmit={(e) => { e.preventDefault(); void savePlaylist(); }}>
                    <input type="text" placeholder="New playlist name" bind:value={playlistName} />
                    <button type="submit" class="primary-btn" disabled={playlistBusy || !playlistName.trim() || !nativeAudioAvailable}>
                      <Plus size={16} weight="regular" /><span>Create</span>
                    </button>
                  </form>
                  <div class="library-toolbar">
                    <span class="menu-list-value">{displayedPlaylists.length} {displayedPlaylists.length === 1 ? 'playlist' : 'playlists'}</span>
                    <CustomSelect
                      options={playlistSortOptions}
                      value={playlistSort}
                      compact
                      label="Sort playlists"
                      onChange={(v) => { playlistSort = v as PlaylistSort; try { localStorage.setItem('mote-playlists-sort', playlistSort); } catch {} }}
                    />
                  </div>
                  {#if playlistMessage}<p class="inline-message">{playlistMessage}</p>{/if}
                  {#if displayedPlaylists.length}
                    <div class="collection-list">
                      {#each displayedPlaylists as pl (pl.id)}
                        <button type="button" class="playlist-list-row" onclick={() => openPlaylist(pl)}>
                          <PlaylistCover choice={playlistCovers[String(pl.id)] ?? 'default'} />
                          <span dir="auto">{pl.name}</span>
                          <small>{pl.trackCount}</small>
                          <CaretRight size={16} weight="regular" />
                        </button>
                      {/each}
                    </div>
                  {:else}
                    <div class="center-empty">
                      <h2>No playlists yet</h2>
                      <p>Create a personal playlist above to organize tracks your way.</p>
                    </div>
                  {/if}
                {/if}
              {/if}
            </div>
          {/key}
        {/if}
      </div>

    {:else if tab === 'Search'}
      <!-- TAB 03: SEARCH (LOCAL MUSIC ONLY) -->
      <div class="search-screen">
        <header class="page-header">
          <div class="page-header-left">
            <h1>search</h1>
          </div>
          <button type="button" class="icon-button-ghost" aria-label="Search options" onclick={() => menuSheetOpen = true}>
            <DotsThreeVertical size={22} weight="bold" />
          </button>
        </header>

        <label class="search-box">
          <MagnifyingGlass size={18} weight="regular" />
          <input
            type="search"
            bind:this={searchInput}
            placeholder="Songs, albums, artists"
            bind:value={query}
            oncompositionstart={() => searchComposing = true}
            oncompositionend={() => searchComposing = false}
          />
          {#if query}
            <button type="button" aria-label="Clear search" onclick={() => { query = ''; searchInput?.focus(); }}>
              <X size={18} weight="regular" />
            </button>
          {/if}
        </label>

        {#if searchBusy}
          <div class="search-linear-progress" role="status" aria-label="Searching local music"></div>
        {/if}

        {#if searchMessage}
          <p class="inline-message" role="alert">{searchMessage}</p>
        {/if}

        {#if !query.trim()}
          <div class="center-empty">
            <MoteLogo size={36} />
            <h2>search your library</h2>
            <p>Find songs, albums, artists, and playlists stored locally on your device.</p>
          </div>
        {:else if !searchBusy && !searchResults.length && !searchAlbumMatches.length && !searchArtistMatches.length && !searchPlaylistMatches.length}
          <div class="center-empty">
            <MagnifyingGlass size={28} weight="light" />
            <h2>nothing found</h2>
            <p>No local music matched “{query.trim()}”.</p>
          </div>
        {:else}
          <div class="search-results-fade">
            {#if searchResults.length}
              <div class="section-heading"><h2>songs</h2></div>
              <div class="song-list">
                {#each searchResults as song (song.id)}
                  <SongRow
                    {song}
                    active={isCurrentTrack(song)}
                    isPlaying={playback?.playing ?? false}
                    pending={favoritePending.includes(song.id)}
                    queuePending={queueAdding}
                    onPlay={playSearchTrack}
                    onFavorite={favoriteSong}
                    onAdd={openAddToPlaylist}
                    onQueue={(s) => addSongToQueue(s, false)}
                    onQueueNext={(s) => addSongToQueue(s, true)}
                    onDetails={openTrackDetails}
                    onDelete={(s) => deleteTargetTrack = s}
                  />
                {/each}
              </div>
              {#if moreSearch}
                <button type="button" class="secondary-btn load-more" onclick={() => performSearch(query.trim(), searchSequence, true)}>
                  More results
                </button>
              {/if}
            {/if}

            {#if searchAlbumMatches.length}
              <div class="section-heading"><h2>albums</h2></div>
              <div class="collection-list">
                {#each searchAlbumMatches as album (`${album.title}\0${album.artist ?? ''}`)}
                  <button type="button" class="collection-row" onclick={() => { tab = 'Library'; libraryCategory = 'Albums'; void openAlbum(album); }}>
                    <span class="collection-row-art">
                      <Artwork id={album.coverTrackId} className="player-art-image" iconSize={18} />
                    </span>
                    <span class="collection-meta">
                      <strong dir="auto">{album.title}</strong>
                      <small dir="auto">{album.artist || 'Unknown artist'} · {album.trackCount} songs</small>
                    </span>
                    <CaretRight size={16} weight="regular" />
                  </button>
                {/each}
              </div>
            {/if}

            {#if searchArtistMatches.length}
              <div class="section-heading"><h2>artists</h2></div>
              <div class="collection-list">
                {#each searchArtistMatches as artist (artist.name)}
                  <button type="button" class="collection-row" onclick={() => { tab = 'Library'; libraryCategory = 'Artists'; void openArtist(artist); }}>
                    <span class="collection-meta">
                      <strong dir="auto">{artist.name}</strong>
                      <small>{artist.albumCount} albums · {artist.trackCount} songs</small>
                    </span>
                    <CaretRight size={16} weight="regular" />
                  </button>
                {/each}
              </div>
            {/if}

            {#if searchPlaylistMatches.length}
              <div class="section-heading"><h2>playlists</h2></div>
              <div class="collection-list">
                {#each searchPlaylistMatches as pl (pl.id)}
                  <button type="button" class="collection-row" onclick={() => { tab = 'Library'; libraryCategory = 'Playlists'; void openPlaylist(pl); }}>
                    <PlaylistCover choice={playlistCovers[String(pl.id)] ?? 'default'} />
                    <span class="collection-meta">
                      <strong dir="auto">{pl.name}</strong>
                      <small>{pl.trackCount} songs</small>
                    </span>
                    <CaretRight size={16} weight="regular" />
                  </button>
                {/each}
              </div>
            {/if}
          </div>
        {/if}
      </div>
    {/if}
  </main>

  <!-- PERSISTENT MINI PLAYER (ONLY ON LIBRARY & SEARCH WHEN MUSIC ACTIVE) -->
  {#if hasMiniPlayer && playback}
    <div class="mini-player" role="region" aria-label="Mini player">
      <button type="button" class="mini-open" onclick={expandMiniPlayer} aria-label={`Open player for ${displayTrackTitle}`}>
        <span class="mini-art" bind:this={miniArtEl}>
          {#if playerArtwork}
            <img class="art-image" src={playerArtwork} alt="" />
          {:else}
            <BrandArtworkFallback variant="compact" seed={playback.trackId ?? playback.artworkKey} />
          {/if}
        </span>
        <span class="mini-label" bind:this={miniLabelEl}>
          <strong dir="auto">{displayTrackTitle}</strong>
          <small dir="auto">{displayTrackArtist}</small>
        </span>
      </button>
      <button
        type="button"
        class="play-control"
        bind:this={miniPlayEl}
        aria-label={playback.playing ? 'Pause' : 'Play'}
        onclick={toggle}
      >
        <PlayPauseIcon playing={playback.playing} size={18} {motionReduced} />
      </button>
    </div>
  {/if}

  {#if playerError}
    <div class="player-error" role="alert">
      <span>{playerError}</span>
      <button type="button" aria-label="Dismiss error" onclick={() => playerError = ''}><X size={16} weight="regular" /></button>
    </div>
  {/if}

  {#if queueNotice}
    <div class="queue-notice" role="status">{queueNotice}</div>
  {/if}

  {#if !settings}
    <BottomNavigation activeTab={tab} onSelect={switchTab} />
  {/if}
</div>

<!-- SUBTLE ⋮ MENU SHEET -->
{#if menuSheetOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) menuSheetOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Player and library options"
      tabindex="-1"
      use:dialogFocus={() => menuSheetOpen = false}
      use:sheetDismissGesture={() => menuSheetOpen = false}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>options</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => menuSheetOpen = false}>
          <X size={20} weight="regular" />
        </button>
      </div>

      {#if playback?.hasTrack}
        <div class="menu-list" style="margin-bottom: 12px;">
          {#if currentPlayingLibraryTrack}
            <button type="button" class="menu-list-item" onclick={() => { const t = currentPlayingLibraryTrack; menuSheetOpen = false; if (t) void favoriteSong(t); }}>
              <span class="menu-list-left">
                <Heart size={18} weight={currentPlayingLibraryTrack.favorite ? 'fill' : 'regular'} />
                <span>{currentPlayingLibraryTrack.favorite ? 'Remove from favorites' : 'Add to favorites'}</span>
              </span>
            </button>
            <button type="button" class="menu-list-item" onclick={() => { const t = currentPlayingLibraryTrack; if (t) openAddToPlaylist(t); }}>
              <span class="menu-list-left">
                <FolderPlus size={18} weight="regular" />
                <span>Add to playlist</span>
              </span>
            </button>
          {/if}
          <button type="button" class="menu-list-item" onclick={openQueue}>
            <span class="menu-list-left">
              <Queue size={18} weight="regular" />
              <span>Playback queue</span>
            </span>
            <span class="menu-list-value">{playback.queueCount}</span>
          </button>
          <button type="button" class="menu-list-item" onclick={() => void openTrackDetails(playback?.trackId ?? playback?.artworkKey ?? '')}>
            <span class="menu-list-left">
              <Info size={18} weight="regular" />
              <span>Song details &amp; tags</span>
            </span>
          </button>
          <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; sleepTimerModalOpen = true; }}>
            <span class="menu-list-left">
              <Timer size={18} weight="regular" />
              <span>Sleep timer</span>
            </span>
            <span class="menu-list-value">{playback.sleepTimerActive ? (playback.sleepTimerEndOfTrack ? 'End of track' : 'Active') : 'Off'}</span>
          </button>
        </div>
      {/if}

      <div class="menu-list">
        {#if nativeAudioAvailable}
          <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; void scanMusic(); }}>
            <span class="menu-list-left">
              <Scan size={18} weight="regular" />
              <span>Scan device music</span>
            </span>
          </button>
          <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; void scanFolderMusic(); }}>
            <span class="menu-list-left">
              <FolderOpen size={18} weight="regular" />
              <span>Choose music folder</span>
            </span>
          </button>
        {/if}
        <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; void openAudio(); }}>
          <span class="menu-list-left">
            <MusicNote size={18} weight="regular" />
            <span>Open audio file</span>
          </span>
        </button>
        <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; settings = true; settingsPage = null; }}>
          <span class="menu-list-left">
            <Gear size={18} weight="regular" />
            <span>Settings &amp; Equalizer</span>
          </span>
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- PLAYBACK QUEUE SHEET -->
{#if queueOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) closeQueue(); }}>
    <div
      class="sheet-panel"
      bind:this={queueDialog}
      role="dialog"
      aria-modal="true"
      aria-label="Playback queue"
      tabindex="-1"
      use:dialogFocus={closeQueue}
      use:sheetDismissGesture={closeQueue}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>queue</h2>
        <div class="header-actions">
          {#if queueItems.length && nativeAudioAvailable}
            <button type="button" class="text-action" onclick={clearPlaybackQueue}>Clear</button>
          {/if}
          <button type="button" class="icon-button-ghost" aria-label="Close queue" onclick={closeQueue}>
            <CaretDown size={20} weight="regular" />
          </button>
        </div>
      </div>

      <p class="sr-only" aria-live="polite">{queueOrderAnnouncement}</p>
      {#if queueError}<p class="inline-message" role="alert">{queueError}</p>{/if}

      {#if queueItems.length}
        <div class="queue-list">
          {#each queueItems as item (item.index)}
            <div
              class="queue-item"
              class:current={queuePage?.currentIndex === item.index}
              animate:flip={{ duration: motionReduced ? 0 : 140 }}
              use:listReorderGesture={(steps) => void moveQueueItemBy(item.index, steps)}
            >
              <button type="button" class="queue-item-main" disabled={queueSelecting} onclick={() => playQueueItem(item)}>
                <span class="queue-number">{item.index + 1}</span>
                <span class="queue-meta">
                  <strong dir="auto">{sanitizeTagText(item.title) || item.title}</strong>
                  <small dir="auto">{sanitizeTagText(item.artist) || item.artist || 'Unknown artist'}</small>
                </span>
              </button>
              {#if nativeAudioAvailable}
                <button type="button" class="queue-edit" aria-label="Move up" disabled={item.index === 0 || queueSelecting} onclick={() => editQueueItem(item, 'up')}>
                  <CaretUp size={15} weight="regular" />
                </button>
                <button type="button" class="queue-edit" aria-label="Move down" disabled={item.index === queueItems.length - 1 || queueSelecting} onclick={() => editQueueItem(item, 'down')}>
                  <CaretDown size={15} weight="regular" />
                </button>
                <button type="button" class="queue-edit" aria-label="Remove from queue" disabled={queueSelecting} onclick={() => editQueueItem(item, 'remove')}>
                  <X size={15} weight="regular" />
                </button>
              {/if}
            </div>
          {/each}
        </div>
      {:else if !queueBusy}
        <p class="inline-message">Playback queue is empty.</p>
      {/if}
    </div>
  </div>
{/if}

<!-- SLEEP TIMER SHEET -->
{#if sleepTimerModalOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) sleepTimerModalOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Sleep timer"
      tabindex="-1"
      use:dialogFocus={() => sleepTimerModalOpen = false}
      use:sheetDismissGesture={() => sleepTimerModalOpen = false}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>sleep timer</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => sleepTimerModalOpen = false}>
          <X size={20} weight="regular" />
        </button>
      </div>
      {#if !nativeAudioAvailable}
        <p class="inline-message">{nativeOnlyNotice}</p>
      {:else}
        <div class="timer-presets">
          {#each SLEEP_PRESETS as mins (mins)}
            <button type="button" onclick={() => applySleepTimer(mins, false)}>
              {mins} minutes
            </button>
          {/each}
          <button type="button" class:chosen={playback?.sleepTimerEndOfTrack} onclick={() => applySleepTimer(null, true)}>
            End of track
          </button>
          {#if playback?.sleepTimerActive}
            <button type="button" class="span-full danger-btn" onclick={clearSleepTimer}>
              Cancel timer
            </button>
          {/if}
        </div>
      {/if}
    </div>
  </div>
{/if}

<!-- TRACK DETAILS & METADATA EDITOR SHEET -->
{#if detailsOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) detailsOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Song details"
      tabindex="-1"
      use:dialogFocus={() => detailsOpen = false}
      use:sheetDismissGesture={() => detailsOpen = false}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>{metadataEditorOpen ? 'edit tags' : 'song details'}</h2>
        <div class="header-actions">
          {#if selectedTrackDetails && nativeAudioAvailable && !metadataEditorOpen}
            <button type="button" class="icon-button-ghost" aria-label="Edit metadata" onclick={beginMetadataEdit}>
              <PencilSimple size={18} weight="regular" />
            </button>
          {/if}
          <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => detailsOpen = false}>
            <X size={20} weight="regular" />
          </button>
        </div>
      </div>

      {#if detailsLoading}
        <p class="inline-message">Loading track info…</p>
      {:else if selectedTrackDetails && metadataEditorOpen}
        <form class="details-form" onsubmit={(e) => { e.preventDefault(); void saveMetadataEdit(); }}>
          <label class="details-field"><span>Title</span><input type="text" bind:value={metadataDraft.title} /></label>
          <label class="details-field"><span>Artist</span><input type="text" bind:value={metadataDraft.artist} /></label>
          <label class="details-field"><span>Album</span><input type="text" bind:value={metadataDraft.album} /></label>
          <label class="details-field"><span>Year</span><input type="text" inputmode="numeric" bind:value={metadataDraft.year} /></label>
          <label class="details-field"><span>Track number</span><input type="text" inputmode="numeric" bind:value={metadataDraft.trackNumber} /></label>
          {#if metadataMessage}<p class="inline-message">{metadataMessage}</p>{/if}
          <div style="display:flex;gap:10px;margin-top:6px;">
            <button type="button" class="secondary-btn" style="flex:1;" onclick={() => metadataEditorOpen = false}>Cancel</button>
            <button type="submit" class="primary-btn" style="flex:1;" disabled={metadataSaving}>Save</button>
          </div>
        </form>
      {:else if selectedTrackDetails}
        <div class="details-grid">
          <div class="details-item"><span>Title</span><strong dir="auto">{selectedTrackDetails.title}</strong></div>
          <div class="details-item"><span>Artist</span><strong dir="auto">{selectedTrackDetails.artist || '—'}</strong></div>
          <div class="details-item"><span>Album</span><strong dir="auto">{selectedTrackDetails.album || '—'}</strong></div>
          <div class="details-item"><span>Duration</span><strong>{selectedTrackDetails.durationMs ? formatTime(selectedTrackDetails.durationMs) : '—'}</strong></div>
          <div class="details-item"><span>Year</span><strong>{selectedTrackDetails.year ?? '—'}</strong></div>
          <div class="details-item"><span>Source</span><strong>{selectedTrackDetails.sourceName || 'Device'}</strong></div>
        </div>
        {#if metadataMessage}<p class="inline-message">{metadataMessage}</p>{/if}
        <div style="margin-top:14px;">
          <button type="button" class="danger-btn" onclick={() => {
            if (!selectedTrackDetails) return;
            deleteTargetTrack = {
              id: selectedTrackDetails.id,
              title: selectedTrackDetails.title,
              artist: selectedTrackDetails.artist,
              album: selectedTrackDetails.album,
              genre: selectedTrackDetails.genre,
              trackNumber: selectedTrackDetails.trackNumber,
              discNumber: selectedTrackDetails.discNumber,
              year: selectedTrackDetails.year,
              durationMs: selectedTrackDetails.durationMs,
              favorite: false,
            };
            detailsOpen = false;
          }}>
            Delete from device
          </button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<!-- ADD TO PLAYLIST SHEET -->
{#if playlistPickerTrack}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) closeAddToPlaylist(); }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Add to playlist"
      tabindex="-1"
      use:dialogFocus={closeAddToPlaylist}
      use:sheetDismissGesture={closeAddToPlaylist}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>add to playlist</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={closeAddToPlaylist}><X size={20} weight="regular" /></button>
      </div>
      {#if !nativeAudioAvailable}
        <p class="inline-message">{nativeOnlyNotice}</p>
      {:else}
        <form class="playlist-form" style="margin-top:0;margin-bottom:14px;" onsubmit={(e) => { e.preventDefault(); void createPlaylistWithCurrentTrack(); }}>
          <input type="text" placeholder="Create new playlist" bind:value={newPlaylistNameInPicker} />
          <button type="submit" class="primary-btn" disabled={playlistPickerBusy || !newPlaylistNameInPicker.trim()}>Add</button>
        </form>
        <div class="menu-list">
          {#each playlists as pl (pl.id)}
            <button type="button" class="menu-list-item" disabled={playlistPickerBusy} onclick={() => addTrackToSpecificPlaylist(pl.id, pl.name)}>
              <span dir="auto">{pl.name}</span>
              <span class="menu-list-value">{pl.trackCount}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </div>
{/if}

<!-- DELETE CONFIRMATION SHEET -->
{#if deleteTargetTrack}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget && !deleteBusy) deleteTargetTrack = null; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Delete track"
      tabindex="-1"
      use:dialogFocus={() => { if (!deleteBusy) deleteTargetTrack = null; }}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>delete track</h2>
      </div>
      <p class="inline-message" style="margin-top:0;">
        Delete <strong dir="auto">{deleteTargetTrack.title}</strong>? {nativeAudioAvailable ? 'This permanently removes the file from your device storage.' : 'This removes it from this browser preview.'}
      </p>
      {#if deleteError}<p class="inline-message" role="alert">{deleteError}</p>{/if}
      <div style="display:flex;gap:10px;margin-top:16px;">
        <button type="button" class="secondary-btn" style="flex:1;" disabled={deleteBusy} onclick={() => deleteTargetTrack = null}>Cancel</button>
        <button type="button" class="primary-btn" style="flex:1;" disabled={deleteBusy} onclick={confirmDeleteTrack}>Delete</button>
      </div>
    </div>
  </div>
{/if}

<!-- BACKUP EXPORT SHEET -->
{#if backupJsonModalOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) backupJsonModalOpen = false; }}>
    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label="Export backup" tabindex="-1" use:dialogFocus={() => backupJsonModalOpen = false}>
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>export backup</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => backupJsonModalOpen = false}><X size={20} weight="regular" /></button>
      </div>
      {#if backupExportSummary}
        <p class="inline-message" style="margin-top:0;">
          {backupExportSummary.favorites} favorites, {backupExportSummary.playlists} playlists ({backupExportSummary.tracks} tracks).
        </p>
      {/if}
      <textarea class="backup-modal-text" readonly value={backupJsonContent}></textarea>
      <div style="display:flex;gap:10px;margin-top:12px;">
        <button type="button" class="primary-btn" style="flex:1;" disabled={backupTransferBusy} onclick={copyBackup}>Copy JSON</button>
        {#if backupShareAvailable}
          <button type="button" class="secondary-btn" style="flex:1;" disabled={backupTransferBusy} onclick={shareBackup}>Share file</button>
        {/if}
      </div>
      {#if backupExportMessage}<p class="inline-message">{backupExportMessage}</p>{/if}
    </div>
  </div>
{/if}

<!-- BACKUP RESTORE SHEET -->
{#if restoreOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget && !backupBusy) restoreOpen = false; }}>
    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label="Import backup" tabindex="-1" use:dialogFocus={() => { if (!backupBusy) restoreOpen = false; }}>
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>import backup</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => { if (!backupBusy) restoreOpen = false; }}><X size={20} weight="regular" /></button>
      </div>
      {#key restoreFileRevision}
        <input type="file" accept=".json,application/json" onchange={readBackupFile} disabled={backupBusy || restoreReading} />
      {/key}
      <textarea class="backup-modal-text" placeholder="Or paste MOTE backup JSON here" bind:value={restoreText} oninput={reviewBackup}></textarea>
      {#if restoreMessage}<p class="inline-message">{restoreMessage}</p>{/if}
      <div style="display:flex;gap:10px;margin-top:12px;">
        <button type="button" class="secondary-btn" style="flex:1;" disabled={backupBusy} onclick={() => restoreOpen = false}>Close</button>
        <button type="button" class="primary-btn" style="flex:1;" disabled={backupBusy || !restoreData || restoreCompleted} onclick={restoreBackup}>Restore</button>
      </div>
    </div>
  </div>
{/if}

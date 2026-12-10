<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import { flip } from 'svelte/animate';
  import { SvelteSet } from 'svelte/reactivity';
  import {
    ArrowLeft,
    ArrowsClockwise,
    Books,
    CaretDown,
    CaretRight,
    CaretUp,
    Check,
    DotsThreeVertical,
    DownloadSimple,
    FolderOpen,
    FolderPlus,
    Gear,
    Heart,
    Info,
    ListPlus,
    MagnifyingGlass,
    Moon,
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
    Sun,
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
    addPlaylistTracks,
    appendLibraryTrack,
    appendLibraryTracks,
    autoSyncLibrary,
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
  import MoteWave from './lib/MoteWave.svelte';
  import RadialTimerDial from './lib/RadialTimerDial.svelte';
  import DotMatrixText from './lib/DotMatrixText.svelte';
  import BottomNavigation, { type Tab } from './lib/BottomNavigation.svelte';
  import BrandArtworkFallback from './lib/BrandArtworkFallback.svelte';
  import Artwork from './lib/Artwork.svelte';
  import PlaylistCover from './lib/PlaylistCover.svelte';
  import SongRow from './lib/SongRow.svelte';
  import VirtualSongList from './lib/VirtualSongList.svelte';
  import ProgressBar from './lib/ProgressBar.svelte';
  import PlayPauseIcon from './lib/PlayPauseIcon.svelte';
  import MiniPlayer, { type MiniPlayerRefs } from './lib/MiniPlayer.svelte';
  import LiquidThemeToggle from './lib/LiquidThemeToggle.svelte';
  import ArtistDirectory from './lib/ArtistDirectory.svelte';
  import ArtistAlbums from './lib/ArtistAlbums.svelte';
  import type { SelectOption } from './lib/CustomSelect.svelte';
  import WelcomeDialog from './lib/WelcomeDialog.svelte';
  import {
    clearArtworkCache,
    evictArtworkCacheKey,
    extractArtworkAnalysis,
    getCurrentArtworkUrl,
    prepareArtworkImage,
    type ArtworkAnalysis,
  } from './lib/artwork';
  import { readBrowserAudioMetadata, sanitizeTagText } from './lib/browser-audio-metadata';
  import { MAX_BACKUP_BYTES, parseBackup, summarizeBackup, type BackupSummary } from './lib/backup';
  import { animateSharedRect, EASING, isReducedMotion, MOTION_DURATION } from './lib/motion';
  import { isNativeFeatureUnavailable } from './lib/native-bridge';
  import { dialogFocus, listReorderGesture, longPress, sheetDismissGesture } from './lib/ui-actions';
  import { registerAndroidBack } from './lib/android-back';

  type LibraryCategory = 'Hub' | 'Songs' | 'Albums' | 'Artists' | 'Playlists';
  type SearchCategory = 'All' | 'Songs' | 'Albums' | 'Artists';
  type SongSortChoice = TrackSort | 'played';
  type AlbumSort = 'title' | 'artist' | 'year' | 'tracks';
  type ArtistSort = 'name' | 'tracks' | 'albums';
  type PlaylistSort = 'name' | 'tracks' | 'recent';
  type SettingsPage = 'playback' | 'library' | 'backup';

  const PLAYLIST_PAGE_SIZE = 100;
  const EQ_BAND_LABELS = ['60 hz', '250 hz', '1 khz', '4 khz', '12 khz'];
  const EQ_BAND_SHORT = ['60', '250', '1k', '4k', '12k'];
  const EQ_BAND_UNITS = ['hz', 'hz', 'khz', 'khz', 'khz'];
  const EQ_PRESETS: { name: string; bands: number[] }[] = [
    { name: 'flat', bands: [0, 0, 0, 0, 0] },
    { name: 'warm', bands: [3, 2, 0, -1, -2] },
    { name: 'acoustic', bands: [2, 1, 1, 2, 1] },
    { name: 'vocal', bands: [-2, 0, 3, 2, 0] },
    { name: 'bass', bands: [5, 3, 0, 0, 1] },
  ];
  const SLEEP_PRESETS = [10, 20, 30, 45, 60];
  const COVER_PRESETS: { value: string; label: string }[] = [
    { value: 'default', label: 'album art' },
    { value: 'mote', label: 'mote mark' },
    { value: 'charcoal', label: 'charcoal' },
    { value: 'ivory', label: 'ivory' },
  ];
  const nativeOnlyNotice = 'this action is available in the installed mote android app.';

  // Navigation & View State (Always opens on Home; Library opens on Hub with 4 tiles; Now Playing is a separate full-screen destination)
  let tab = $state<Tab>('Home');
  let libraryCategory = $state<LibraryCategory>('Hub');
  let libraryOptionsOpen = $state(false);
  let nowPlayingOpen = $state(false);

  $effect(() => {
    void tab;
    void libraryCategory;
    libraryOptionsOpen = false;
  });
  let nowPlayingClosing = $state(false);
  let nowPlayingOpening = $state(false);
  let nowPlayingCloseTimer: number | null = null;
  let nowPlayingOpenTimer: number | null = null;
  let themeMode = $state<'dark' | 'light'>(
    typeof localStorage !== 'undefined' && localStorage.getItem('mote-theme') === 'light' ? 'light' : 'dark'
  );

  $effect(() => {
    if (typeof document === 'undefined') return;
    document.documentElement.dataset.theme = themeMode;
    const metaTheme = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
    if (metaTheme) metaTheme.content = themeMode === 'light' ? '#F2F4F8' : '#06070A';
  });

  function setThemeMode(next: 'dark' | 'light') {
    if (themeMode === next) return;
    themeMode = next;
    try { localStorage.setItem('mote-theme', themeMode); } catch {}
    triggerHaptic(10);
  }

  function toggleThemeMode() {
    setThemeMode(themeMode === 'dark' ? 'light' : 'dark');
  }

  function closeNowPlaying(immediate = false) {
    if (nowPlayingOpenTimer !== null) { window.clearTimeout(nowPlayingOpenTimer); nowPlayingOpenTimer = null; }
    nowPlayingOpening = false;
    if (!nowPlayingOpen) {
      nowPlayingClosing = false;
      return;
    }
    if (immediate || motionReduced || documentHidden) {
      if (nowPlayingCloseTimer !== null) { window.clearTimeout(nowPlayingCloseTimer); nowPlayingCloseTimer = null; }
      nowPlayingClosing = false;
      nowPlayingOpen = false;
      npSwipeOffsetY = 0;
      return;
    }
    if (nowPlayingClosing) return;
    nowPlayingClosing = true;
    if (nowPlayingCloseTimer !== null) window.clearTimeout(nowPlayingCloseTimer);
    nowPlayingCloseTimer = window.setTimeout(() => {
      nowPlayingCloseTimer = null;
      nowPlayingClosing = false;
      nowPlayingOpen = false;
      npSwipeOffsetY = 0;
    }, 220);
  }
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
  let initialScanDone = $state(typeof localStorage !== 'undefined' && localStorage.getItem('mote-initial-scan-done') === 'true');
  let autoSyncInFlight = false;
  let lastBackgroundSyncAt = 0;
  const textCollator = new Intl.Collator(undefined, { sensitivity: 'base' });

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
    return 'good evening';
  }

  // Browser Preview Audio Engine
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

  // Playback State
  let playback = $state<PlaybackState | null>(null);
  let playerArtwork = $state<string | null>(null);
  let playerBackdropArtwork = $state<string | null>(null);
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
  const favoritePendingSet = new SvelteSet<number>();

  // Granular playback primitives so positionMs ticks never re-evaluate SongRows or track lookups
  const activeTrackId = $derived.by<number | null>(() => {
    if (!playback?.hasTrack) return null;
    if (typeof playback.trackId === 'number' && playback.trackId > 0) return playback.trackId;
    if (playback.artworkKey.startsWith('browser-preview://')) {
      const pid = Number(playback.artworkKey.slice('browser-preview://'.length));
      return Number.isFinite(pid) ? pid : null;
    }
    return null;
  });
  const isPlaybackPlaying = $derived(Boolean(playback?.hasTrack && playback.playing));
  const playbackPositionMs = $derived(playback?.positionMs ?? 0);
  const playbackDurationMs = $derived(playback?.durationMs ?? 0);

  function showQueueNotice(msg: string) {
    queueNotice = msg;
    if (queueNoticeTimer !== null) window.clearTimeout(queueNoticeTimer);
    queueNoticeTimer = window.setTimeout(() => {
      queueNotice = '';
      queueNoticeTimer = null;
    }, 3200);
  }

  // Shared-Element Transition Refs (Mini Player -> Full Now Playing Screen)
  let nowPlayingArtEl = $state<HTMLElement | null>(null);
  let nowPlayingMetaEl = $state<HTMLElement | null>(null);
  let nowPlayingPlayEl = $state<HTMLElement | null>(null);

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
    const tid = activeTrackId;
    if (tid === null) return null;
    return songs.find(t => t.id === tid)
      ?? recentlyPlayed.find(t => t.id === tid)
      ?? collectionTracks.find(t => t.id === tid)
      ?? null;
  });

  // Featured track for Home -> "Continue listening" (single featured item)
  const continueListeningTrack = $derived.by(() => {
    return currentPlayingLibraryTrack ?? recentlyPlayed[0] ?? songs[0] ?? null;
  });

  // Deduplicated "Recently played" list for Home (excludes the featured continue-listening track so it never duplicates on Home)
  const homeRecentTracks = $derived.by(() => {
    const featuredId = continueListeningTrack?.id ?? null;
    const seen = new Set<number>();
    if (featuredId !== null) seen.add(featuredId);
    const list: LibraryTrack[] = [];
    for (const track of [...recentlyPlayed, ...songs]) {
      if (!seen.has(track.id)) {
        seen.add(track.id);
        list.push(track);
        if (list.length >= 3) break;
      }
    }
    return list;
  });

  // Optional "Recently added" albums on Home — only distinct albums not already shown in Continue Listening / Recently Played above
  const homeRecentAlbums = $derived.by(() => {
    if (!albums.length) return [];
    const shownTrackIds = new Set<number>();
    if (continueListeningTrack) shownTrackIds.add(continueListeningTrack.id);
    for (const t of homeRecentTracks) shownTrackIds.add(t.id);
    return albums.filter(a => a.coverTrackId === null || !shownTrackIds.has(a.coverTrackId)).slice(0, 8);
  });

  // Ambient editorial subtitle under Home greeting
  const homeAmbientSubtitle = $derived.by(() => {
    const totalTracks = libraryStatsData?.trackCount ?? songs.length;
    if (totalTracks <= 0) return 'sound, without noise.';
    const parts: string[] = [`${totalTracks} ${totalTracks === 1 ? 'song' : 'songs'}`];
    const totalAlbums = libraryStatsData?.albumCount ?? albums.length;
    if (totalAlbums > 0) {
      parts.push(`${totalAlbums} ${totalAlbums === 1 ? 'album' : 'albums'}`);
    }
    const totalDuration = libraryStatsData?.totalDurationMs ?? songs.reduce((acc, s) => acc + (s.durationMs ?? 0), 0);
    if (totalDuration >= 60_000) {
      parts.push(formatLibraryDuration(totalDuration));
    }
    return parts.join(' · ');
  });

  // Automatically close Now Playing if active playback stops/clears completely
  $effect(() => {
    if (nowPlayingOpen && !playback?.hasTrack) {
      nowPlayingOpen = false;
    }
  });

  const currentArtworkIdentity = $derived.by(() => {
    if (!playback?.hasTrack || !playback.artworkKey) return null;
    return {
      trackId: playback.trackId ?? null,
      artworkKey: playback.artworkKey,
    };
  });

  // Resolve, analyze (palette + pre-blurred backdrop), and crossfade active artwork once per track change
  $effect(() => {
    const identity = currentArtworkIdentity;
    const key = identity?.artworkKey ?? '';
    const trackId = identity?.trackId ?? null;
    const seed = String(trackId ?? key ?? 'mote');
    const fallback = getCoverlessPalette(seed);

    const commitArtwork = (
      nextArt: string | null,
      resolvedKey: string,
      analysis: ArtworkAnalysis = { ...fallback, backdrop: null },
    ) => {
      const currentArt = playerArtwork;
      if (artworkCrossfadeTimer !== null) {
        window.clearTimeout(artworkCrossfadeTimer);
        artworkCrossfadeTimer = null;
      }
      if (resolvedKey && resolvedKey !== playerArtworkResolvedKey) {
        if (pendingSlideDir && performance.now() - pendingSlideAt < 1500) {
          artTransition = pendingSlideDir;
        } else {
          artTransition = 'fade';
        }
        pendingSlideDir = null;
      }
      if (currentArt && nextArt && currentArt !== nextArt && !motionReduced && !documentHidden && artTransition === 'fade') {
        previousPlayerArtwork = currentArt;
        artworkCrossfadeTimer = window.setTimeout(() => {
          previousPlayerArtwork = null;
          artworkCrossfadeTimer = null;
        }, MOTION_DURATION.artwork);
      } else {
        previousPlayerArtwork = null;
      }
      coverParticleColors = analysis.particles;
      coverAccentStops = analysis.stops;
      playerBackdropArtwork = analysis.backdrop;
      playerArtwork = nextArt;
      playerArtworkResolvedKey = resolvedKey;
    };

    if (!key) {
      commitArtwork(null, '', { ...fallback, backdrop: null });
      return;
    }

    const sourceUrl = key.startsWith('browser-preview://')
      ? (songs.find(t => t.id === Number(key.slice('browser-preview://'.length)))?.previewArtwork ?? null)
      : (nativeAudioAvailable ? getCurrentArtworkUrl(trackId, key, 512) : null);

    if (!sourceUrl) {
      commitArtwork(null, key, { ...fallback, backdrop: null });
      return;
    }

    let cancelled = false;
    void prepareArtworkImage(sourceUrl)
      .then(prepared => {
        if (cancelled) return;
        if (!prepared) {
          commitArtwork(null, key, { ...fallback, backdrop: null });
          return;
        }
        let analysis = paletteCache.get(key);
        if (analysis) {
          paletteCache.delete(key);
          paletteCache.set(key, analysis);
        } else {
          analysis = extractArtworkAnalysis(prepared.image, fallback);
          paletteCache.set(key, analysis);
          while (paletteCache.size > 32) {
            const oldest = paletteCache.keys().next().value;
            if (oldest !== undefined) paletteCache.delete(oldest);
            else break;
          }
        }
        commitArtwork(prepared.src, key, analysis);
      })
      .catch(() => {
        if (!cancelled) commitArtwork(null, key, { ...fallback, backdrop: null });
      });
    return () => { cancelled = true; };
  });

  // Artwork swipe left/right to skip track + double-tap / double-click to like (favorite)
  let artSwipeStartX = 0;
  let artSwipeStartY = 0;
  let artSwiping = false;
  let artDragging = $state(false);
  let artDragX = $state(0);
  let pendingSlideDir: 'next' | 'prev' | null = null;
  let pendingSlideAt = 0;
  let artTransition = $state<'next' | 'prev' | 'fade' | 'none'>('none');
  let artLastTapAt = 0;
  let artLastTapX = 0;
  let artLastTapY = 0;
  let coverLikeBurst = $state<'like' | 'unlike' | null>(null);
  let coverLikeBurstTimer: number | null = null;

  function triggerCoverDoubleTapLike() {
    const track = currentPlayingLibraryTrack;
    if (!track) return;
    const willBeFavorite = !track.favorite;
    triggerHaptic(16);
    void favoriteSong(track);
    coverLikeBurst = willBeFavorite ? 'like' : 'unlike';
    if (coverLikeBurstTimer !== null) window.clearTimeout(coverLikeBurstTimer);
    coverLikeBurstTimer = window.setTimeout(() => {
      coverLikeBurst = null;
      coverLikeBurstTimer = null;
    }, 620);
  }

  function onArtPointerDown(e: PointerEvent) {
    if (!playback?.hasTrack || !e.isPrimary) return;
    artSwipeStartX = e.clientX;
    artSwipeStartY = e.clientY;
    artSwiping = true;
    artDragging = false;
    artDragX = 0;
  }
  function onArtPointerMove(e: PointerEvent) {
    if (!artSwiping || !e.isPrimary) return;
    const dx = e.clientX - artSwipeStartX;
    const dy = e.clientY - artSwipeStartY;
    if (!artDragging) {
      if (Math.abs(dx) < 8) return;
      if (Math.abs(dy) > Math.abs(dx) * 1.15) {
        artSwiping = false;
        return;
      }
      artDragging = true;
      try { nowPlayingArtEl?.setPointerCapture(e.pointerId); } catch {}
    }
    if (!motionReduced) {
      artDragX = Math.max(-96, Math.min(96, dx * 0.65));
    }
  }
  function onArtPointerUp(e: PointerEvent) {
    if (!artSwiping) return;
    if (nowPlayingArtEl?.hasPointerCapture(e.pointerId)) {
      try { nowPlayingArtEl.releasePointerCapture(e.pointerId); } catch {}
    }
    artSwiping = false;
    artDragging = false;
    const dx = e.clientX - artSwipeStartX;
    const dy = e.clientY - artSwipeStartY;
    if (Math.abs(dx) < 16 && Math.abs(dy) < 16) {
      artDragX = 0;
      const now = performance.now();
      if (now - artLastTapAt <= 320 && Math.hypot(e.clientX - artLastTapX, e.clientY - artLastTapY) <= 44) {
        artLastTapAt = 0;
        triggerCoverDoubleTapLike();
      } else {
        artLastTapAt = now;
        artLastTapX = e.clientX;
        artLastTapY = e.clientY;
      }
      return;
    }
    artLastTapAt = 0;
    if (Math.abs(dx) < 48 || Math.abs(dx) <= Math.abs(dy) * 1.4) {
      artDragX = 0;
      return;
    }
    const rtl = typeof document !== 'undefined' && getComputedStyle(document.documentElement).direction === 'rtl';
    const goNext = rtl ? dx > 0 : dx < 0;
    artDragX = 0;
    void skipTrack(goNext);
  }
  function onArtPointerCancel(e?: PointerEvent) {
    if (e && nowPlayingArtEl?.hasPointerCapture(e.pointerId)) {
      try { nowPlayingArtEl.releasePointerCapture(e.pointerId); } catch {}
    }
    artSwiping = false;
    artDragging = false;
    artDragX = 0;
  }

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
  let songSortChoice = $state<SongSortChoice>(readSortPreference());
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
    if (albumSort === 'artist') list.sort((a, b) => textCollator.compare(a.artist || '', b.artist || ''));
    else if (albumSort === 'year') list.sort((a, b) => (b.year ?? 0) - (a.year ?? 0));
    else if (albumSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else list.sort((a, b) => textCollator.compare(a.title, b.title));
    return list;
  });

  const displayedArtists = $derived.by(() => {
    const list = [...artists];
    if (artistSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else if (artistSort === 'albums') list.sort((a, b) => b.albumCount - a.albumCount);
    else list.sort((a, b) => textCollator.compare(a.name, b.name));
    return list;
  });

  const displayedPlaylists = $derived.by(() => {
    const list = [...playlists];
    if (playlistSort === 'tracks') list.sort((a, b) => b.trackCount - a.trackCount);
    else if (playlistSort === 'recent') list.sort((a, b) => b.id - a.id);
    else list.sort((a, b) => textCollator.compare(a.name, b.name));
    return list;
  });

  const displayedSongs = $derived.by(() => {
    if (songSortChoice === 'played' && recentlyPlayed.length > 0) {
      const recentIds = new Set(recentlyPlayed.map(r => r.id));
      const base = [...recentlyPlayed, ...songs.filter(s => !recentIds.has(s.id))];
      return songsFilterFavorites ? base.filter(s => s.favorite) : base;
    }
    return songsFilterFavorites ? songs.filter(s => s.favorite) : songs;
  });

  // Library Category Sliding Indicator & Horizontal Swipe Navigation
  const subCategories: { id: Exclude<LibraryCategory, 'Hub'>; label: string }[] = [
    { id: 'Songs', label: 'songs' },
    { id: 'Albums', label: 'albums' },
    { id: 'Artists', label: 'artists' },
    { id: 'Playlists', label: 'playlists' },
  ];
  const activeSubCategoryIndex = $derived(Math.max(0, subCategories.findIndex(c => c.id === libraryCategory)));

  function handleLibrarySwipeDelta(dx: number, dy: number) {
    if (libraryCategory === 'Hub' || selectedAlbum || selectedArtist || selectedPlaylist) return;
    if (Math.abs(dx) < 42 || Math.abs(dx) <= Math.abs(dy) * 1.15) return;
    const currentIndex = subCategories.findIndex(c => c.id === libraryCategory);
    if (currentIndex < 0) return;
    const rtl = typeof document !== 'undefined' && getComputedStyle(document.documentElement).direction === 'rtl';
    const step = (rtl ? dx > 0 : dx < 0) ? 1 : -1;
    const nextIndex = currentIndex + step;
    if (nextIndex >= 0 && nextIndex < subCategories.length) {
      triggerHaptic(8);
      void openLibraryCategory(subCategories[nextIndex].id);
    } else if (nextIndex < 0) {
      triggerHaptic(8);
      switchTab('Home');
    } else {
      triggerHaptic(8);
      switchTab('Search');
    }
  }

  const MAIN_TABS: Tab[] = ['Home', 'Library', 'Search'];

  function handleMainTabSwipeDelta(dx: number, dy: number) {
    if (settings || nowPlayingOpen || selectionKind !== null) return;
    if (tab === 'Library' && libraryCategory !== 'Hub' && !selectedAlbum && !selectedArtist && !selectedPlaylist) return;
    if (Math.abs(dx) < 54 || Math.abs(dx) <= Math.abs(dy) * 1.45) return;
    const rtl = typeof document !== 'undefined' && getComputedStyle(document.documentElement).direction === 'rtl';
    const step = (rtl ? dx > 0 : dx < 0) ? 1 : -1;
    const currentIndex = MAIN_TABS.indexOf(tab);
    const nextIndex = currentIndex + step;
    if (nextIndex >= 0 && nextIndex < MAIN_TABS.length) {
      triggerHaptic(8);
      switchTab(MAIN_TABS[nextIndex]);
    }
  }

  function mainTabSwipeGesture(node: HTMLElement) {
    let startX = 0;
    let startY = 0;
    let lastX = 0;
    let lastY = 0;
    let active = false;
    let pointerActive = false;

    const isIgnoredTarget = (target: EventTarget | null) =>
      target instanceof HTMLElement &&
      !!target.closest('input, textarea, select, [role="listbox"], .custom-select, .song-actions, .library-subtabs, .home-albums-strip, .filter-pills, .artist-alphabet, .eq-fader-track');

    const canSwipe = () =>
      !settings &&
      !nowPlayingOpen &&
      selectionKind === null &&
      !(tab === 'Library' && libraryCategory !== 'Hub' && !selectedAlbum && !selectedArtist && !selectedPlaylist);

    const onTouchStart = (e: TouchEvent) => {
      if (e.touches.length !== 1 || !canSwipe() || isIgnoredTarget(e.target)) {
        active = false;
        return;
      }
      startX = lastX = e.touches[0].clientX;
      startY = lastY = e.touches[0].clientY;
      active = true;
    };

    const onTouchMove = (e: TouchEvent) => {
      if (!active || e.touches.length !== 1) return;
      lastX = e.touches[0].clientX;
      lastY = e.touches[0].clientY;
    };

    const onTouchEnd = (e: TouchEvent) => {
      if (!active) return;
      active = false;
      const touch = e.changedTouches[0];
      const endX = touch ? touch.clientX : lastX;
      const endY = touch ? touch.clientY : lastY;
      handleMainTabSwipeDelta(endX - startX, endY - startY);
    };

    const onTouchCancel = () => { active = false; };

    const onPointerDown = (e: PointerEvent) => {
      if (e.pointerType === 'touch' || !e.isPrimary || !canSwipe() || isIgnoredTarget(e.target)) return;
      startX = lastX = e.clientX;
      startY = lastY = e.clientY;
      pointerActive = true;
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!pointerActive || e.pointerType === 'touch') return;
      pointerActive = false;
      handleMainTabSwipeDelta(e.clientX - startX, e.clientY - startY);
    };

    const onPointerCancel = () => { pointerActive = false; };

    node.addEventListener('touchstart', onTouchStart, { passive: true });
    node.addEventListener('touchmove', onTouchMove, { passive: true });
    node.addEventListener('touchend', onTouchEnd, { passive: true });
    node.addEventListener('touchcancel', onTouchCancel, { passive: true });
    node.addEventListener('pointerdown', onPointerDown);
    node.addEventListener('pointerup', onPointerUp);
    node.addEventListener('pointercancel', onPointerCancel);

    return {
      destroy() {
        node.removeEventListener('touchstart', onTouchStart);
        node.removeEventListener('touchmove', onTouchMove);
        node.removeEventListener('touchend', onTouchEnd);
        node.removeEventListener('touchcancel', onTouchCancel);
        node.removeEventListener('pointerdown', onPointerDown);
        node.removeEventListener('pointerup', onPointerUp);
        node.removeEventListener('pointercancel', onPointerCancel);
      },
    };
  }

  function librarySwipeGesture(node: HTMLElement) {
    let startX = 0;
    let startY = 0;
    let lastX = 0;
    let lastY = 0;
    let active = false;
    let pointerActive = false;

    const isIgnoredTarget = (target: EventTarget | null) =>
      target instanceof HTMLElement &&
      !!target.closest('input, textarea, select, [role="listbox"], .custom-select, .song-actions, .library-subtabs');

    const canSwipe = () =>
      libraryCategory !== 'Hub' && !selectedAlbum && !selectedArtist && !selectedPlaylist;

    const onTouchStart = (e: TouchEvent) => {
      if (e.touches.length !== 1 || !canSwipe() || isIgnoredTarget(e.target)) {
        active = false;
        return;
      }
      startX = lastX = e.touches[0].clientX;
      startY = lastY = e.touches[0].clientY;
      active = true;
    };

    const onTouchMove = (e: TouchEvent) => {
      if (!active || e.touches.length !== 1) return;
      lastX = e.touches[0].clientX;
      lastY = e.touches[0].clientY;
    };

    const onTouchEnd = (e: TouchEvent) => {
      if (!active) return;
      active = false;
      const touch = e.changedTouches[0];
      const endX = touch ? touch.clientX : lastX;
      const endY = touch ? touch.clientY : lastY;
      handleLibrarySwipeDelta(endX - startX, endY - startY);
    };

    const onTouchCancel = () => {
      if (!active) return;
      active = false;
      handleLibrarySwipeDelta(lastX - startX, lastY - startY);
    };

    const onPointerDown = (e: PointerEvent) => {
      if (e.pointerType === 'touch' || !e.isPrimary || !canSwipe() || isIgnoredTarget(e.target)) return;
      startX = lastX = e.clientX;
      startY = lastY = e.clientY;
      pointerActive = true;
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!pointerActive || e.pointerType === 'touch') return;
      pointerActive = false;
      handleLibrarySwipeDelta(e.clientX - startX, e.clientY - startY);
    };

    const onPointerCancel = () => {
      pointerActive = false;
    };

    node.addEventListener('touchstart', onTouchStart, { passive: true });
    node.addEventListener('touchmove', onTouchMove, { passive: true });
    node.addEventListener('touchend', onTouchEnd, { passive: true });
    node.addEventListener('touchcancel', onTouchCancel, { passive: true });
    node.addEventListener('pointerdown', onPointerDown);
    node.addEventListener('pointerup', onPointerUp);
    node.addEventListener('pointercancel', onPointerCancel);

    return {
      destroy() {
        node.removeEventListener('touchstart', onTouchStart);
        node.removeEventListener('touchmove', onTouchMove);
        node.removeEventListener('touchend', onTouchEnd);
        node.removeEventListener('touchcancel', onTouchCancel);
        node.removeEventListener('pointerdown', onPointerDown);
        node.removeEventListener('pointerup', onPointerUp);
        node.removeEventListener('pointercancel', onPointerCancel);
      },
    };
  }

  // Search State
  let query = $state('');
  let searchCategory = $state<SearchCategory>('All');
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
  const searchCategories: SearchCategory[] = ['All', 'Songs', 'Albums', 'Artists'];
  const RECENT_SEARCHES_KEY = 'mote-recent-searches';

  function readRecentSearches(): string[] {
    try {
      const raw = localStorage.getItem(RECENT_SEARCHES_KEY);
      if (!raw) return [];
      const parsed = JSON.parse(raw);
      return Array.isArray(parsed) ? parsed.filter((x): x is string => typeof x === 'string' && x.trim().length > 0).slice(0, 6) : [];
    } catch {
      return [];
    }
  }

  let recentSearches = $state<string[]>(readRecentSearches());

  function saveRecentSearches(items: string[]) {
    recentSearches = items;
    try { localStorage.setItem(RECENT_SEARCHES_KEY, JSON.stringify(items)); } catch {}
  }

  function recordRecentSearch(term: string) {
    const clean = term.trim();
    if (!clean) return;
    const needle = clean.toLocaleLowerCase();
    const next = [clean, ...recentSearches.filter(item => item.toLocaleLowerCase() !== needle)].slice(0, 6);
    saveRecentSearches(next);
  }

  function removeRecentSearch(term: string) {
    saveRecentSearches(recentSearches.filter(item => item !== term));
  }

  function clearRecentSearches() {
    saveRecentSearches([]);
  }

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

  let nowPlayingScreenEl = $state<HTMLDivElement>();
  let npSwipeOffsetY = $state(0);
  let npSwiping = $state(false);

  type CoverlessPalette = {
    stops: [string, string, string];
    particles: string[];
  };

  const COVERLESS_PALETTES: CoverlessPalette[] = [
    {
      stops: ['#3B82F6', '#38BDF8', '#818CF8'],
      particles: ['rgba(59, 130, 246, 0.55)', 'rgba(56, 189, 248, 0.5)', 'rgba(129, 140, 248, 0.5)', 'rgba(224, 242, 254, 0.45)'],
    },
    {
      stops: ['#A855F7', '#EC4899', '#F43F5E'],
      particles: ['rgba(168, 85, 247, 0.55)', 'rgba(236, 72, 153, 0.5)', 'rgba(244, 63, 94, 0.48)', 'rgba(253, 230, 244, 0.45)'],
    },
    {
      stops: ['#10B981', '#14B8A6', '#38BDF8'],
      particles: ['rgba(16, 185, 129, 0.55)', 'rgba(20, 184, 166, 0.5)', 'rgba(56, 189, 248, 0.48)', 'rgba(209, 250, 229, 0.45)'],
    },
    {
      stops: ['#F59E0B', '#F97316', '#EF4444'],
      particles: ['rgba(245, 158, 11, 0.55)', 'rgba(249, 115, 22, 0.5)', 'rgba(239, 68, 68, 0.48)', 'rgba(254, 243, 199, 0.45)'],
    },
    {
      stops: ['#6366F1', '#A855F7', '#38BDF8'],
      particles: ['rgba(99, 102, 241, 0.55)', 'rgba(168, 85, 247, 0.5)', 'rgba(56, 189, 248, 0.48)', 'rgba(224, 231, 255, 0.45)'],
    },
    {
      stops: ['#F43F5E', '#FB923C', '#FACC15'],
      particles: ['rgba(244, 63, 94, 0.55)', 'rgba(251, 146, 60, 0.5)', 'rgba(250, 204, 21, 0.48)', 'rgba(255, 237, 213, 0.45)'],
    },
  ];

  function getCoverlessPalette(seed: string): CoverlessPalette {
    let hash = 2166136261;
    for (let i = 0; i < seed.length; i++) {
      hash ^= seed.charCodeAt(i);
      hash = Math.imul(hash, 16777619);
    }
    return COVERLESS_PALETTES[(hash >>> 0) % COVERLESS_PALETTES.length];
  }

  let coverParticleColors = $state<string[]>(COVERLESS_PALETTES[0].particles);
  let coverAccentStops = $state<[string, string, string]>(COVERLESS_PALETTES[0].stops);
  const paletteCache = new Map<string, ArtworkAnalysis>();

  const NP_PARTICLES = Array.from({ length: 6 }, (_, i) => ({
    x: ((i * 37 + 11) % 88) + 6,
    y: ((i * 53 + 7) % 64) + 8,
    size: 6 + (i % 3) * 4,
    dx: ((i % 2 === 0 ? 1 : -1) * (10 + (i % 3) * 6)),
    dy: -(12 + (i % 3) * 6),
    dur: 6.5 + (i % 3) * 1.4,
    delay: -((i * 1.3) % 6),
  }));

  function nowPlayingDismissGesture(node: HTMLElement) {
    let active = false;
    let pointerActive = false;
    let startX = 0;
    let startY = 0;
    let startTime = 0;

    const isIgnored = (target: EventTarget | null) =>
      target instanceof Element && !!target.closest('button, input, .progress-hit');

    const start = (x: number, y: number) => {
      startX = x;
      startY = y;
      startTime = performance.now();
      npSwiping = false;
      npSwipeOffsetY = 0;
    };

    const move = (x: number, y: number, prevent?: () => void): 'cancel' | 'active' | 'pending' => {
      const dx = x - startX;
      const dy = y - startY;
      if (!npSwiping) {
        if (node.scrollTop > 2) return 'cancel';
        if (dy > 10 && dy > Math.abs(dx) * 1.2) {
          npSwiping = true;
        } else if (Math.abs(dx) > 16 || dy < -12) {
          return 'cancel';
        } else {
          return 'pending';
        }
      }
      prevent?.();
      npSwipeOffsetY = Math.max(0, dy * 0.72);
      return 'active';
    };

    const finish = (y: number, commit: boolean) => {
      const wasSwiping = npSwiping;
      const dy = y - startY;
      const elapsed = Math.max(1, performance.now() - startTime);
      const velocity = dy / elapsed;
      npSwiping = false;
      if (wasSwiping && commit && (dy > 64 || (dy > 24 && velocity > 0.35))) {
        closeNowPlaying();
        return;
      }
      npSwipeOffsetY = 0;
    };

    const onTouchStart = (e: TouchEvent) => {
      if (e.touches.length !== 1 || isIgnored(e.target)) { active = false; return; }
      active = true;
      start(e.touches[0].clientX, e.touches[0].clientY);
    };

    const onTouchMove = (e: TouchEvent) => {
      if (!active || e.touches.length !== 1) return;
      const state = move(e.touches[0].clientX, e.touches[0].clientY, () => {
        if (e.cancelable) e.preventDefault();
      });
      if (state === 'cancel') active = false;
    };

    const onTouchEnd = (e: TouchEvent) => {
      if (!active) return;
      active = false;
      const touch = e.changedTouches[0];
      finish(touch ? touch.clientY : startY, true);
    };

    const onTouchCancel = () => {
      if (!active) return;
      active = false;
      finish(startY, false);
    };

    const onPointerDown = (e: PointerEvent) => {
      if (e.pointerType === 'touch' || !e.isPrimary || e.button > 0 || isIgnored(e.target)) return;
      pointerActive = true;
      start(e.clientX, e.clientY);
    };

    const onPointerMove = (e: PointerEvent) => {
      if (!pointerActive || e.pointerType === 'touch') return;
      const state = move(e.clientX, e.clientY);
      if (state === 'cancel') pointerActive = false;
    };

    const onPointerUp = (e: PointerEvent) => {
      if (!pointerActive || e.pointerType === 'touch') return;
      pointerActive = false;
      finish(e.clientY, true);
    };

    const onPointerCancel = (e: PointerEvent) => {
      if (!pointerActive || e.pointerType === 'touch') return;
      pointerActive = false;
      finish(startY, false);
    };

    node.addEventListener('touchstart', onTouchStart, { passive: true });
    node.addEventListener('touchmove', onTouchMove, { passive: false });
    node.addEventListener('touchend', onTouchEnd, { passive: true });
    node.addEventListener('touchcancel', onTouchCancel, { passive: true });
    node.addEventListener('pointerdown', onPointerDown);
    node.addEventListener('pointermove', onPointerMove);
    node.addEventListener('pointerup', onPointerUp);
    node.addEventListener('pointercancel', onPointerCancel);

    return {
      destroy() {
        node.removeEventListener('touchstart', onTouchStart);
        node.removeEventListener('touchmove', onTouchMove);
        node.removeEventListener('touchend', onTouchEnd);
        node.removeEventListener('touchcancel', onTouchCancel);
        node.removeEventListener('pointerdown', onPointerDown);
        node.removeEventListener('pointermove', onPointerMove);
        node.removeEventListener('pointerup', onPointerUp);
        node.removeEventListener('pointercancel', onPointerCancel);
      },
    };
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
  let playlistPickerTrackIds = $state<number[]>([]);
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

  // Navigation helpers & Mini Player -> Full Now Playing shared-element expansion (450ms)
  interface NavSnapshot {
    tab: Tab;
    libraryCategory: LibraryCategory;
    selectedAlbum: LibraryAlbum | null;
    selectedArtist: LibraryArtist | null;
    selectedPlaylist: Playlist | null;
  }
  let navHistory: NavSnapshot[] = [];
  let settingsReturnToNowPlaying = false;

  function captureNavSnapshot(): NavSnapshot {
    return {
      tab,
      libraryCategory,
      selectedAlbum,
      selectedArtist,
      selectedPlaylist,
    };
  }

  function isSameNavSnapshot(a: NavSnapshot, b: NavSnapshot): boolean {
    return (
      a.tab === b.tab &&
      a.libraryCategory === b.libraryCategory &&
      (a.selectedAlbum?.title ?? null) === (b.selectedAlbum?.title ?? null) &&
      (a.selectedAlbum?.artist ?? null) === (b.selectedAlbum?.artist ?? null) &&
      (a.selectedArtist?.name ?? null) === (b.selectedArtist?.name ?? null) &&
      (a.selectedPlaylist?.id ?? null) === (b.selectedPlaylist?.id ?? null)
    );
  }

  function pushNavSnapshot() {
    const snap = captureNavSnapshot();
    const last = navHistory[navHistory.length - 1];
    if (!last || !isSameNavSnapshot(last, snap)) {
      navHistory = [...navHistory.slice(-23), snap];
    }
  }

  function popNavSnapshot(): boolean {
    while (navHistory.length > 0) {
      const prev = navHistory[navHistory.length - 1];
      navHistory = navHistory.slice(0, -1);
      if (!isSameNavSnapshot(prev, captureNavSnapshot())) {
        tab = prev.tab;
        libraryCategory = prev.libraryCategory;
        selectedAlbum = prev.selectedAlbum;
        selectedArtist = prev.selectedArtist;
        selectedPlaylist = prev.selectedPlaylist;
        coverPickerOpen = false;
        if (prev.selectedAlbum) {
          void openAlbum(prev.selectedAlbum, false);
        } else if (prev.selectedArtist) {
          void openArtist(prev.selectedArtist, false);
        } else if (prev.selectedPlaylist) {
          void openPlaylist(prev.selectedPlaylist, false);
        } else if (prev.tab === 'Library' && prev.libraryCategory !== 'Hub') {
          void openLibraryCategory(prev.libraryCategory, false);
        } else if (prev.tab === 'Home' || (prev.tab === 'Library' && prev.libraryCategory === 'Hub')) {
          void loadRecentlyPlayed();
        }
        contentElement?.scrollTo({ top: 0, behavior: 'auto' });
        return true;
      }
    }
    return false;
  }

  function switchTab(next: Tab) {
    nowPlayingOpen = false;
    settings = false;
    settingsReturnToNowPlaying = false;
    if (next === 'Library' && tab === 'Library' && libraryCategory !== 'Hub') {
      pushNavSnapshot();
      selectedAlbum = null;
      selectedArtist = null;
      selectedPlaylist = null;
      coverPickerOpen = false;
      libraryCategory = 'Hub';
      void loadRecentlyPlayed();
      contentElement?.scrollTo({ top: 0, behavior: 'auto' });
      return;
    }
    if (next === tab) return;
    if (next === 'Home') {
      navHistory = [];
    } else {
      pushNavSnapshot();
    }
    tab = next;
    if (tab === 'Home') {
      void loadRecentlyPlayed();
    } else if (tab === 'Library') {
      libraryCategory = 'Hub';
      selectedAlbum = null;
      selectedArtist = null;
      selectedPlaylist = null;
      coverPickerOpen = false;
      void loadRecentlyPlayed();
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

  async function expandMiniPlayer(refs?: MiniPlayerRefs) {
    if (!playback?.hasTrack) return;
    if (nowPlayingCloseTimer !== null) { window.clearTimeout(nowPlayingCloseTimer); nowPlayingCloseTimer = null; }
    if (nowPlayingOpenTimer !== null) { window.clearTimeout(nowPlayingOpenTimer); nowPlayingOpenTimer = null; }
    nowPlayingClosing = false;
    npSwipeOffsetY = 0;
    pendingSlideDir = null;
    artTransition = 'none';
    const artRect = refs?.artEl?.getBoundingClientRect() ?? null;
    const playRect = refs?.playEl?.getBoundingClientRect() ?? null;

    settings = false;
    nowPlayingOpen = true;
    nowPlayingOpening = !motionReduced && !documentHidden;
    if (nowPlayingOpening) {
      nowPlayingOpenTimer = window.setTimeout(() => {
        nowPlayingOpening = false;
        nowPlayingOpenTimer = null;
      }, 240);
    }
    await tick();

    if (motionReduced || documentHidden) return;
    if (artRect && nowPlayingArtEl) {
      animateSharedRect(artRect, nowPlayingArtEl, { duration: MOTION_DURATION.player, easing: EASING.standard });
    }
    if (playRect && nowPlayingPlayEl) {
      animateSharedRect(playRect, nowPlayingPlayEl, { duration: MOTION_DURATION.player, easing: EASING.standard });
    }
  }

  async function openLibraryCategory(cat: Exclude<LibraryCategory, 'Hub'>, recordHistory = true) {
    if (recordHistory && (tab !== 'Library' || libraryCategory === 'Hub' || selectedAlbum || selectedArtist || selectedPlaylist)) {
      pushNavSnapshot();
    }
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
      if (!append && tab === 'Library' && libraryCategory === 'Songs') {
        contentElement?.scrollTo({ top: 0, behavior: 'auto' });
      }
      if (songs.length > 0 && !initialScanDone) {
        markInitialScanComplete();
      }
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

  async function openAlbum(album: LibraryAlbum, recordHistory = true) {
    if (recordHistory) pushNavSnapshot();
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

  async function openArtist(artist: LibraryArtist, recordHistory = true) {
    if (recordHistory) pushNavSnapshot();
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

  async function openPlaylist(playlist: Playlist, recordHistory = true) {
    if (recordHistory) pushNavSnapshot();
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
  function markInitialScanComplete() {
    initialScanDone = true;
    try {
      localStorage.setItem('mote-initial-scan-done', 'true');
      localStorage.setItem('mote-onboarded', 'true');
    } catch {}
  }

  async function runBackgroundStorageSync(force = false) {
    if (!nativeAudioAvailable || !initialScanDone || scanning || autoSyncInFlight || removingFolderSourceId !== null || documentHidden) return;
    const now = Date.now();
    if (!force && lastBackgroundSyncAt > 0 && now - lastBackgroundSyncAt < 120_000) return;
    autoSyncInFlight = true;
    lastBackgroundSyncAt = now;
    try {
      const [mediaCount] = await Promise.all([
        autoSyncLibrary().catch(() => null),
        rescanRegisteredFolders().catch(() => 0),
      ]);
      if (mediaCount !== null) {
        const prevTopId = songs[0]?.id;
        const prevLen = songs.length;
        await loadSongs();
        if (songs.length !== prevLen || songs[0]?.id !== prevTopId) {
          albums = await getAlbums().catch(() => albums);
          artists = await getArtists().catch(() => artists);
          void loadStats();
        }
      }
    } finally {
      autoSyncInFlight = false;
    }
  }

  async function scanMusic() {
    if (!nativeAudioAvailable) {
      libraryMessage = nativeOnlyNotice;
      if (onboardingOpen) onboardingError = libraryMessage;
      return;
    }
    if (scanning || removingFolderSourceId !== null) return;
    scanning = true;
    libraryMessage = '';
    onboardingError = '';
    try {
      const count = await scanLibrary();
      if (count > 0) clearArtworkCache();
      await Promise.allSettled([loadSongs(), loadRecentlyPlayed(), loadStats()]);
      if (nativeAudioAvailable) {
        albums = await getAlbums().catch(() => albums);
        artists = await getArtists().catch(() => artists);
      }
      if (count > 0 || songs.length > 0) {
        markInitialScanComplete();
      }
      if (onboardingOpen) {
        onboardingScanDone = true;
      } else {
        settings = false;
        tab = 'Library';
        libraryCategory = 'Songs';
      }
      if (count === 0) libraryMessage = songs.length ? 'No new audio files found.' : 'No local music found on this device.';
    } catch (error) {
      libraryMessage = String(error);
      if (onboardingOpen) onboardingError = libraryMessage;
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
    onboardingError = '';
    try {
      const count = await scanFolder();
      if (count === null || count === undefined) return;
      clearArtworkCache();
      await Promise.allSettled([loadSongs(), loadFolderSources(), loadRecentlyPlayed(), loadStats()]);
      if (nativeAudioAvailable) {
        albums = await getAlbums().catch(() => albums);
        artists = await getArtists().catch(() => artists);
      }
      if (count > 0 || songs.length > 0) {
        markInitialScanComplete();
      }
      if (onboardingOpen) {
        onboardingScanDone = true;
      } else {
        settings = false;
        tab = 'Library';
        libraryCategory = 'Songs';
      }
      libraryMessage = count === 0 ? 'No audio files found in that folder.' : `Added ${count} audio files.`;
    } catch (error) {
      libraryMessage = String(error);
      if (onboardingOpen) onboardingError = libraryMessage;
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
      clearArtworkCache();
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
      clearArtworkCache();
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
      clearArtworkCache();
      paletteCache.clear();
      songs = [];
      albums = [];
      artists = [];
      recentlyPlayed = [];
      initialScanDone = false;
      try { localStorage.removeItem('mote-initial-scan-done'); } catch {}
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
    if (!motionReduced) {
      pendingSlideDir = next ? 'next' : 'prev';
      pendingSlideAt = performance.now();
    } else {
      pendingSlideDir = null;
    }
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
    if (favoritePendingSet.has(song.id)) return;
    const nextVal = !song.favorite;
    const updateList = (arr: LibraryTrack[]) => arr.map(t => t.id === song.id ? { ...t, favorite: nextVal } : t);
    songs = updateList(songs);
    recentlyPlayed = updateList(recentlyPlayed);
    collectionTracks = updateList(collectionTracks);
    searchResults = updateList(searchResults);
    if (!nativeAudioAvailable) return;
    favoritePendingSet.add(song.id);
    try {
      await setFavorite(song.id, nextVal);
    } catch (error) {
      playerError = String(error);
    } finally {
      favoritePendingSet.delete(song.id);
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
    playlistPickerTrackIds = [];
    newPlaylistNameInPicker = '';
  }

  function closeAddToPlaylist() {
    if (!playlistPickerBusy) {
      playlistPickerTrack = null;
      playlistPickerTrackIds = [];
    }
  }

  async function addTrackToSpecificPlaylist(playlistId: number, name: string) {
    const targetIds = playlistPickerTrackIds.length ? playlistPickerTrackIds : (playlistPickerTrack ? [playlistPickerTrack.id] : []);
    if (!targetIds.length || playlistPickerBusy || !nativeAudioAvailable) return;
    playlistPickerBusy = true;
    try {
      if (targetIds.length === 1) {
        await addPlaylistTrack(playlistId, targetIds[0]);
      } else {
        await addPlaylistTracks(playlistId, targetIds);
      }
      await refreshPlaylists();
      if (selectedPlaylist?.id === playlistId) await refreshVisiblePlaylistItems();
      showQueueNotice(
        playlistPickerTrack
          ? `Added "${playlistPickerTrack.title}" to ${name}.`
          : `Added ${targetIds.length} songs to ${name}.`
      );
      playlistPickerTrack = null;
      playlistPickerTrackIds = [];
    } catch (error) {
      showQueueNotice(String(error));
    } finally {
      playlistPickerBusy = false;
    }
  }

  async function createPlaylistWithCurrentTrack() {
    const name = newPlaylistNameInPicker.trim();
    const targetIds = playlistPickerTrackIds.length ? playlistPickerTrackIds : (playlistPickerTrack ? [playlistPickerTrack.id] : []);
    if (!name || !targetIds.length || playlistPickerBusy || !nativeAudioAvailable) return;
    playlistPickerBusy = true;
    try {
      const newId = await createPlaylist(name);
      if (targetIds.length === 1) {
        await addPlaylistTrack(newId, targetIds[0]);
      } else {
        await addPlaylistTracks(newId, targetIds);
      }
      await refreshPlaylists();
      showQueueNotice(`Created "${name}".`);
      playlistPickerTrack = null;
      playlistPickerTrackIds = [];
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
      evictArtworkCacheKey(target.id);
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
      audioLabMessage = audioLabEnabled ? 'equalizer active.' : 'equalizer off.';
    } catch (error) {
      audioLabMessage = String(error);
    } finally {
      audioLabBusy = false;
    }
  }

  function eqPoints(bands: number[]) {
    const xs = [26, 93, 160, 227, 294];
    return bands.map((db, i) => ({
      x: xs[i] ?? 160,
      y: 44 - (Math.max(-12, Math.min(12, db)) / 12) * 30,
    }));
  }

  function eqCurvePath(pts: { x: number; y: number }[]) {
    if (!pts.length) return '';
    let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
    for (let i = 0; i < pts.length - 1; i++) {
      const p0 = pts[Math.max(0, i - 1)];
      const p1 = pts[i];
      const p2 = pts[i + 1];
      const p3 = pts[Math.min(pts.length - 1, i + 2)];
      const cp1x = p1.x + (p2.x - p0.x) / 6;
      const cp1y = p1.y + (p2.y - p0.y) / 6;
      const cp2x = p2.x - (p3.x - p1.x) / 6;
      const cp2y = p2.y - (p3.y - p1.y) / 6;
      d += ` C ${cp1x.toFixed(1)} ${cp1y.toFixed(1)}, ${cp2x.toFixed(1)} ${cp2y.toFixed(1)}, ${p2.x.toFixed(1)} ${p2.y.toFixed(1)}`;
    }
    return d;
  }

  function eqAreaPath(pts: { x: number; y: number }[]) {
    if (!pts.length) return '';
    return `${eqCurvePath(pts)} L ${pts[pts.length - 1].x.toFixed(1)} 84 L ${pts[0].x.toFixed(1)} 84 Z`;
  }

  let activeEqFaderIndex: number | null = null;

  function updateEqFaderFromPointer(index: number, trackEl: HTMLElement, clientY: number) {
    const rect = trackEl.getBoundingClientRect();
    if (rect.height <= 0) return;
    const ratio = 1 - Math.max(0, Math.min(1, (clientY - rect.top) / rect.height));
    const rawDb = -12 + ratio * 24;
    const snapped = Math.round(rawDb * 2) / 2;
    const clamped = Math.max(-12, Math.min(12, snapped));
    audioLabBands = audioLabBands.map((v, i) => (i === index ? clamped : v));
  }

  function onEqFaderDown(index: number, e: PointerEvent) {
    if (!nativeAudioAvailable || !audioLabEnabled) return;
    const trackEl = e.currentTarget as HTMLElement;
    activeEqFaderIndex = index;
    trackEl.setPointerCapture?.(e.pointerId);
    updateEqFaderFromPointer(index, trackEl, e.clientY);
  }

  function onEqFaderMove(index: number, e: PointerEvent) {
    if (activeEqFaderIndex !== index) return;
    updateEqFaderFromPointer(index, e.currentTarget as HTMLElement, e.clientY);
  }

  function onEqFaderUp(index: number, e: PointerEvent) {
    if (activeEqFaderIndex !== index) return;
    activeEqFaderIndex = null;
    (e.currentTarget as HTMLElement).releasePointerCapture?.(e.pointerId);
    triggerHaptic(6);
    void saveAudioLab();
  }

  function resetEqBand(index: number) {
    if (!nativeAudioAvailable || !audioLabEnabled) return;
    audioLabBands = audioLabBands.map((v, i) => (i === index ? 0 : v));
    triggerHaptic(8);
    void saveAudioLab();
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
    const chosen = queue[idx];
    if (chosen) {
      recentlyPlayed = [chosen, ...recentlyPlayed.filter(t => t.id !== chosen.id)].slice(0, 12);
    }
  }

  async function startBrowserPreviewQueueIndex(index: number) {
    const track = previewQueue[index];
    const url = track ? previewAudioUrls.get(track.id) : null;
    if (!track || !url || !previewAudio) return;
    previewQueueIndex = index;
    previewAudio.pause();
    previewAudio.src = url;
    previewAudio.currentTime = 0;
    applyPlaybackSnapshot(browserPreviewSnapshot());
    try {
      await previewAudio.play();
    } catch (error) {
      playerError = String(error);
    }
    syncBrowserPreviewPlayback();
  }

  // Android Back & Hardware Navigation
  function closeOpenInlinePopovers(): boolean {
    if (typeof document === 'undefined') return false;
    let closed = false;
    const openDetails = document.querySelectorAll<HTMLDetailsElement>('details.song-actions[open]');
    openDetails.forEach((el) => {
      el.open = false;
      closed = true;
    });
    const openSelects = document.querySelectorAll<HTMLButtonElement>('button.custom-select-trigger.open');
    openSelects.forEach((btn) => {
      btn.click();
      closed = true;
    });
    if (libraryOptionsOpen) {
      libraryOptionsOpen = false;
      closed = true;
    }
    return closed;
  }

  type SelectionKind = 'songs' | 'albums' | 'artists' | 'playlists';
  let selectionKind = $state<SelectionKind | null>(null);
  const selectedIds = new SvelteSet<string>();
  const EMPTY_STRING_SET = new Set<string>();
  const selectedSongIdSet = $derived(selectionKind === 'songs' ? selectedIds : EMPTY_STRING_SET);
  let selectionMenuOpen = $state(false);
  let selectionBusy = $state(false);
  let batchDeleteConfirmOpen = $state(false);

  function albumKey(album: LibraryAlbum): string {
    return `${album.title}\0${album.artist ?? ''}`;
  }

  function isSelected(kind: SelectionKind, key: string): boolean {
    return selectionKind === kind && selectedIds.has(key);
  }

  function enterSelection(kind: SelectionKind, key: string) {
    triggerHaptic(15);
    selectionKind = kind;
    selectedIds.clear();
    selectedIds.add(key);
    selectionMenuOpen = false;
  }

  function toggleSelection(kind: SelectionKind, key: string) {
    if (selectionKind !== kind) {
      enterSelection(kind, key);
      return;
    }
    if (selectedIds.has(key)) {
      selectedIds.delete(key);
      if (selectedIds.size === 0) clearSelection();
    } else {
      selectedIds.add(key);
    }
  }

  function clearSelection() {
    selectionKind = null;
    selectedIds.clear();
    selectionMenuOpen = false;
    selectionBusy = false;
    batchDeleteConfirmOpen = false;
  }

  function currentSelectableKeys(): string[] {
    if (selectionKind === 'songs') {
      if (tab === 'Home') return homeRecentTracks.map(t => String(t.id));
      if (tab === 'Search') return searchResults.map(t => String(t.id));
      if (tab === 'Library') {
        if (libraryCategory === 'Albums' && selectedAlbum) return collectionTracks.map(t => String(t.id));
        if (libraryCategory === 'Artists' && selectedArtist) return collectionTracks.map(t => String(t.id));
        if (libraryCategory === 'Songs') return displayedSongs.map(t => String(t.id));
      }
    } else if (selectionKind === 'albums') {
      return displayedAlbums.map(albumKey);
    } else if (selectionKind === 'artists') {
      return displayedArtists.map(a => a.name);
    } else if (selectionKind === 'playlists') {
      return displayedPlaylists.map(p => String(p.id));
    }
    return [];
  }

  const allCurrentSelected = $derived.by(() => {
    const keys = currentSelectableKeys();
    return keys.length > 0 && keys.every(k => selectedIds.has(k));
  });

  function selectAllCurrent() {
    const keys = currentSelectableKeys();
    if (!keys.length) return;
    if (allCurrentSelected) {
      clearSelection();
    } else {
      selectedIds.clear();
      for (const k of keys) selectedIds.add(k);
    }
  }

  $effect(() => {
    void tab;
    void libraryCategory;
    void selectedAlbum;
    void selectedArtist;
    void selectedPlaylist;
    if (settings || nowPlayingOpen) clearSelection();
  });

  async function resolveSelectedTrackIds(): Promise<number[]> {
    if (!selectionKind || !selectedIds.size) return [];
    if (selectionKind === 'songs') {
      return Array.from(selectedIds, Number).filter(n => Number.isFinite(n));
    }
    const ids: number[] = [];
    const seen = new Set<number>();
    const pushTracks = (list: LibraryTrack[]) => {
      for (const t of list) {
        if (!seen.has(t.id)) {
          seen.add(t.id);
          ids.push(t.id);
        }
      }
    };
    if (selectionKind === 'albums') {
      for (const key of selectedIds) {
        const album = displayedAlbums.find(a => albumKey(a) === key);
        if (!album) continue;
        const tracks = await getAlbumTracks(album.title, album.artist ?? null, 0);
        pushTracks(tracks);
      }
    } else if (selectionKind === 'artists') {
      for (const name of selectedIds) {
        const tracks = await getArtistTracks(name, 0);
        pushTracks(tracks);
      }
    } else if (selectionKind === 'playlists') {
      for (const idStr of selectedIds) {
        const items = await listPlaylistItems(Number(idStr), 0, 500);
        for (const item of items) {
          if (item.available && !seen.has(item.trackId)) {
            seen.add(item.trackId);
            ids.push(item.trackId);
          }
        }
      }
    }
    return ids;
  }

  async function handleSelectionPlay(shuffle = false) {
    if (selectionBusy || !selectedIds.size) return;
    selectionBusy = true;
    try {
      const trackIds = await resolveSelectedTrackIds();
      if (!trackIds.length) {
        showQueueNotice('No playable tracks selected.');
        return;
      }
      if (!nativeAudioAvailable) {
        await playBrowserPreviewTrack(trackIds[0], songs);
      } else {
        const startIdx = shuffle ? Math.floor(Math.random() * trackIds.length) : 0;
        await playLibraryQueue(trackIds, startIdx);
        if (shuffle) await setShuffle(true);
        await refreshPlayback(true);
      }
      clearSelection();
    } catch (error) {
      showQueueNotice(String(error));
    } finally {
      selectionBusy = false;
    }
  }

  async function handleSelectionQueue(playNext: boolean) {
    if (selectionBusy || !selectedIds.size || !nativeAudioAvailable) return;
    selectionBusy = true;
    try {
      const trackIds = await resolveSelectedTrackIds();
      if (!trackIds.length) return;
      await appendLibraryTracks(trackIds, playNext);
      await refreshPlayback(true);
      showQueueNotice(playNext ? `Playing ${trackIds.length} next.` : `Added ${trackIds.length} to queue.`);
      clearSelection();
    } catch (error) {
      showQueueNotice(String(error));
    } finally {
      selectionBusy = false;
    }
  }

  async function handleSelectionAddToPlaylist() {
    if (selectionBusy || !selectedIds.size) return;
    selectionBusy = true;
    try {
      const trackIds = await resolveSelectedTrackIds();
      if (!trackIds.length) return;
      playlistPickerTrack = null;
      playlistPickerTrackIds = trackIds;
      newPlaylistNameInPicker = '';
      clearSelection();
    } catch (error) {
      showQueueNotice(String(error));
    } finally {
      selectionBusy = false;
    }
  }

  async function handleSelectionFavorite(favorite: boolean) {
    if (selectionBusy || selectionKind !== 'songs' || !selectedIds.size) return;
    selectionBusy = true;
    selectionMenuOpen = false;
    try {
      const ids = Array.from(selectedIds, Number).filter(n => Number.isFinite(n));
      for (const id of ids) {
        if (nativeAudioAvailable) await setFavorite(id, favorite);
      }
      const idSet = new Set(ids);
      const patch = (list: LibraryTrack[]) => list.map(t => idSet.has(t.id) ? { ...t, favorite } : t);
      songs = patch(songs);
      recentlyPlayed = patch(recentlyPlayed);
      collectionTracks = patch(collectionTracks);
      searchResults = patch(searchResults);
      showQueueNotice(favorite ? `Added ${ids.length} to favorites.` : `Removed ${ids.length} from favorites.`);
      clearSelection();
    } catch (error) {
      showQueueNotice(String(error));
    } finally {
      selectionBusy = false;
    }
  }

  async function confirmBatchDelete() {
    if (selectionBusy || !selectedIds.size) return;
    selectionBusy = true;
    try {
      if (selectionKind === 'songs') {
        const ids = Array.from(selectedIds, Number).filter(n => Number.isFinite(n));
        for (const id of ids) {
          if (nativeAudioAvailable) {
            await deleteTrackFromDevice(id);
            evictArtworkCacheKey(id);
          }
        }
        const idSet = new Set(ids);
        songs = songs.filter(t => !idSet.has(t.id));
        recentlyPlayed = recentlyPlayed.filter(t => !idSet.has(t.id));
        collectionTracks = collectionTracks.filter(t => !idSet.has(t.id));
        searchResults = searchResults.filter(t => !idSet.has(t.id));
        showQueueNotice(`Deleted ${ids.length} ${ids.length === 1 ? 'song' : 'songs'}.`);
      } else if (selectionKind === 'playlists') {
        const ids = Array.from(selectedIds, Number).filter(n => Number.isFinite(n));
        for (const id of ids) {
          await deletePlaylist(id);
        }
        await refreshPlaylists();
        showQueueNotice(`Deleted ${ids.length} ${ids.length === 1 ? 'playlist' : 'playlists'}.`);
      }
      clearSelection();
    } catch (error) {
      showQueueNotice(String(error));
    } finally {
      selectionBusy = false;
    }
  }

  function handleBackAction(): boolean {
    if (closeOpenInlinePopovers()) return true;
    if (batchDeleteConfirmOpen) { batchDeleteConfirmOpen = false; return true; }
    if (selectionMenuOpen) { selectionMenuOpen = false; return true; }
    if (selectionKind !== null) { clearSelection(); return true; }
    if (deleteTargetTrack) { deleteTargetTrack = null; return true; }
    if (restoreOpen) { restoreOpen = false; return true; }
    if (backupJsonModalOpen) { backupJsonModalOpen = false; return true; }
    if (playlistPickerTrack || playlistPickerTrackIds.length) { closeAddToPlaylist(); return true; }
    if (sleepTimerModalOpen) { sleepTimerModalOpen = false; return true; }
    if (metadataEditorOpen) { metadataEditorOpen = false; return true; }
    if (detailsOpen) { detailsOpen = false; return true; }
    if (queueOpen) { closeQueue(); return true; }
    if (menuSheetOpen) { menuSheetOpen = false; return true; }
    if (onboardingOpen) { onboardingOpen = false; try { localStorage.setItem('mote-onboarded', 'true'); } catch {} return true; }
    if (coverPickerOpen) { coverPickerOpen = false; return true; }
    if (settings) {
      if (settingsPage === 'playback' && settingsReturnToNowPlaying) {
        settingsPage = null;
        settings = false;
        settingsReturnToNowPlaying = false;
        if (playback?.hasTrack) nowPlayingOpen = true;
      } else if (settingsPage) {
        settingsPage = null;
      } else {
        settings = false;
        if (settingsReturnToNowPlaying) {
          settingsReturnToNowPlaying = false;
          if (playback?.hasTrack) nowPlayingOpen = true;
        }
      }
      return true;
    }
    if (nowPlayingOpen) { closeNowPlaying(); return true; }
    if (tab === 'Search' && query) {
      query = '';
      return true;
    }
    if (popNavSnapshot()) {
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
      tab = 'Home';
      return true;
    }
    return false;
  }

  onMount(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && handleBackAction()) e.preventDefault();
    };
    let unmounted = false;
    let secondaryStartupDone = false;
    const runSecondaryStartup = () => {
      if (unmounted || secondaryStartupDone || documentHidden || !nativeAudioAvailable) return;
      secondaryStartupDone = true;
      void loadStats();
      void refreshPlaylists().catch(() => {});
      void getAlbums().then(res => { albums = res; moreAlbums = res.length === 100; }).catch(() => {});
      void syncPlaybackHistory().catch(() => {});
    };

    const onVisibilityChange = () => {
      documentHidden = document.hidden;
      if (!document.hidden && nativeAudioAvailable) {
        if (!secondaryStartupDone) runSecondaryStartup();
        void syncPlaybackHistory().catch(() => {}).then(() => refreshPlayback(true));
        void runBackgroundStorageSync();
      }
    };
    const motionPref = window.matchMedia('(prefers-reduced-motion: reduce)');
    const onMotionPrefChange = (e: MediaQueryListEvent) => { systemReducedMotion = e.matches; };
    const onGlobalPointerDown = (e: PointerEvent) => {
      if (libraryOptionsOpen && e.target instanceof Element && !e.target.closest('.library-options-anchor')) {
        libraryOptionsOpen = false;
      }
    };

    window.addEventListener('keydown', onKeyDown);
    document.addEventListener('visibilitychange', onVisibilityChange);
    document.addEventListener('pointerdown', onGlobalPointerDown, true);
    motionPref.addEventListener('change', onMotionPrefChange);
    const unlistenBack = registerAndroidBack(handleBackAction);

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
        previewAudio = null;
        window.removeEventListener('keydown', onKeyDown);
        document.removeEventListener('visibilitychange', onVisibilityChange);
        document.removeEventListener('pointerdown', onGlobalPointerDown, true);
        motionPref.removeEventListener('change', onMotionPrefChange);
        unlistenBack?.();
      };
    }

    // Critical startup path: active playback & primary song list first
    void loadAudioLabPreference();
    void loadPlaylistCoverPreferences();
    void loadSongs();
    void loadRecentlyPlayed();
    void refreshPlayback(true);

    // Secondary collections & history deferred past first paint
    const secondaryStartupTimer = window.setTimeout(() => {
      runSecondaryStartup();
    }, 180);

    // Background MediaStore & SAF grant reconciliation deferred after interaction settles
    const backgroundSyncTimer = window.setTimeout(() => {
      if (unmounted || documentHidden) return;
      void syncFolderGrants().catch(() => {});
      void runBackgroundStorageSync(true);
    }, 1200);

    let playbackPollTimer: number | null = null;
    const schedulePlaybackPoll = () => {
      const delayMs = playback === null || playback.playing ? 1000 : 5000;
      playbackPollTimer = window.setTimeout(() => {
        void refreshPlayback().finally(() => {
          if (playbackPollTimer !== null) schedulePlaybackPoll();
        });
      }, delayMs);
    };
    schedulePlaybackPoll();

    const pollHistory = window.setInterval(() => {
      if (!documentHidden && playback?.playing) {
        void syncPlaybackHistory().catch(() => {});
      }
    }, 30000);

    return () => {
      unmounted = true;
      window.clearTimeout(secondaryStartupTimer);
      window.clearTimeout(backgroundSyncTimer);
      if (playbackPollTimer !== null) {
        window.clearTimeout(playbackPollTimer);
        playbackPollTimer = null;
      }
      window.clearInterval(pollHistory);
      window.removeEventListener('keydown', onKeyDown);
      document.removeEventListener('visibilitychange', onVisibilityChange);
      document.removeEventListener('pointerdown', onGlobalPointerDown, true);
      motionPref.removeEventListener('change', onMotionPrefChange);
      unlistenBack?.();
    };
  });

  onDestroy(() => {
    if (artworkCrossfadeTimer !== null) window.clearTimeout(artworkCrossfadeTimer);
    if (queueNoticeTimer !== null) window.clearTimeout(queueNoticeTimer);
    if (coverLikeBurstTimer !== null) window.clearTimeout(coverLikeBurstTimer);
    if (tabPageEnterFrame) window.cancelAnimationFrame(tabPageEnterFrame);
  });

  const sortSelectOptions: SelectOption[] = [
    { value: 'recent', label: 'recently added' },
    { value: 'played', label: 'recently played' },
    { value: 'title', label: 'title' },
    { value: 'artist', label: 'artist' },
  ];

  const albumSortOptions: SelectOption[] = [
    { value: 'title', label: 'title' },
    { value: 'artist', label: 'artist' },
    { value: 'year', label: 'year' },
    { value: 'tracks', label: 'songs' },
  ];

  const artistSortOptions: SelectOption[] = [
    { value: 'name', label: 'a–z' },
    { value: 'tracks', label: 'most songs' },
    { value: 'albums', label: 'most albums' },
  ];

  const playlistSortOptions: SelectOption[] = [
    { value: 'name', label: 'a–z' },
    { value: 'tracks', label: 'songs' },
    { value: 'recent', label: 'newest' },
  ];

  const hasMiniPlayer = $derived((!nowPlayingOpen || nowPlayingClosing) && !settings && !!playback?.hasTrack);
  const timeOfDayLabel = $derived.by(() => {
    const h = new Date().getHours();
    return h < 12 ? 'Morning' : h < 18 ? 'Afternoon' : 'Evening';
  });

  const derivedAlbumCount = $derived.by(() => {
    if (libraryStatsData?.albumCount) return libraryStatsData.albumCount;
    if (albums.length) return albums.length;
    return new Set(songs.map(s => (s.album || '').trim().toLowerCase()).filter(Boolean)).size;
  });

  const derivedArtistCount = $derived.by(() => {
    if (libraryStatsData?.artistCount) return libraryStatsData.artistCount;
    if (artists.length) return artists.length;
    return new Set(songs.map(s => (s.artist || '').trim().toLowerCase()).filter(Boolean)).size;
  });

  const derivedTotalDurationMs = $derived.by(() => {
    if (libraryStatsData?.totalDurationMs) return libraryStatsData.totalDurationMs;
    return songs.reduce((sum, s) => sum + (s.durationMs || 0), 0);
  });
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

<div
  class="app-shell"
  style:--cover-accent-1={coverAccentStops[0]}
  style:--cover-accent-2={coverAccentStops[1]}
  style:--cover-accent-3={coverAccentStops[2]}
  style:--cover-progress-grad={`linear-gradient(90deg, ${coverAccentStops[0]} 0%, ${coverAccentStops[1]} 50%, ${coverAccentStops[2]} 100%)`}
>
  <main
    class="content"
    class:in-home={tab === 'Home' && !settings}
    class:with-mini-player={hasMiniPlayer}
    class:in-settings={settings}
    class:tab-page-enter={tabPageEnter}
    bind:this={contentElement}
    use:mainTabSwipeGesture
  >
    {#if settings}
      <!-- Full-screen Settings View (opened via ⋮ menu, never a navbar tab) -->
      <header class="page-header">
        <div class="page-header-left">
          <button
            type="button"
            class="icon-button-ghost"
            aria-label="Back"
            onclick={() => handleBackAction()}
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
                <strong>equalizer</strong>
                <small>{audioLabEnabled ? '5-band eq active' : 'off'}</small>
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
                <strong>tactile feedback</strong>
              </div>
              <span class="switch" class:on={hapticsEnabled} role="switch" aria-checked={hapticsEnabled}>
                <span class="switch-knob"></span>
              </span>
            </button>
            <div class="toggle-row">
              <div>
                <strong>dark mode</strong>
              </div>
              <LiquidThemeToggle
                size={34}
                checked={themeMode === 'dark'}
                tone={themeMode}
                {motionReduced}
                label={themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
                onCheckedChange={(isDark) => setThemeMode(isDark ? 'dark' : 'light')}
              />
            </div>
            <button
              type="button"
              class="toggle-row"
              onclick={() => {
                userReducedMotion = !userReducedMotion;
                try { localStorage.setItem('mote-reduced-motion', String(userReducedMotion)); } catch {}
              }}
            >
              <div>
                <strong>reduce motion</strong>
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
                <strong>music sources &amp; index</strong>
              </div>
              <CaretRight size={16} weight="regular" />
            </button>
            <button type="button" class="toggle-row" onclick={() => settingsPage = 'backup'}>
              <div>
                <strong>backup &amp; restore</strong>
              </div>
              <CaretRight size={16} weight="regular" />
            </button>
          </div>
        </section>

        <div class="about">
          <MoteLogo size={28} showWordmark wordmarkSize={15} wordmarkBelow />
          <p>sound, without noise.</p>
          <span>version 1.0.0</span>
        </div>

      {:else if settingsPage === 'playback'}
        {@const eqPts = eqPoints(audioLabBands)}
        <section class="settings-section">
          <div class="setting-card eq-card">
            <button
              type="button"
              class="toggle-row"
              onclick={() => { audioLabEnabled = !audioLabEnabled; void saveAudioLab(); }}
            >
              <div>
                <strong>5-band equalizer</strong>
                <small>{audioLabEnabled ? 'active on media3 audio output' : 'off · tap to enable'}</small>
              </div>
              <span class="switch" class:on={audioLabEnabled} role="switch" aria-checked={audioLabEnabled}>
                <span class="switch-knob"></span>
              </span>
            </button>

            <div class="eq-panel" class:eq-dimmed={!audioLabEnabled || !nativeAudioAvailable}>
              <!-- Live Frequency Response Curve -->
              <div class="eq-curve-stage" aria-hidden="true">
                <svg class="eq-curve-svg" viewBox="0 0 320 88" preserveAspectRatio="none">
                  <defs>
                    <linearGradient id="eqAreaGrad" x1="0" y1="0" x2="0" y2="1">
                      <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.32" />
                      <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0.01" />
                    </linearGradient>
                  </defs>
                  <line x1="12" y1="14" x2="308" y2="14" stroke="rgba(255, 255, 255, 0.14)" stroke-width="1" />
                  <line x1="12" y1="44" x2="308" y2="44" stroke="rgba(255, 255, 255, 0.2)" stroke-width="1" stroke-dasharray="3 4" />
                  <line x1="12" y1="74" x2="308" y2="74" stroke="rgba(255, 255, 255, 0.14)" stroke-width="1" />
                  <path d={eqAreaPath(eqPts)} fill="url(#eqAreaGrad)" />
                  <path d={eqCurvePath(eqPts)} fill="none" stroke="#FFFFFF" stroke-width="2" stroke-linecap="round" />
                  {#each eqPts as pt, i (i)}
                    <circle cx={pt.x} cy={pt.y} r="3.5" fill="#FFFFFF" stroke="#241826" stroke-width="1.5" />
                  {/each}
                </svg>
                <span class="eq-scale-label top">+12</span>
                <span class="eq-scale-label mid">0 db</span>
                <span class="eq-scale-label bot">-12</span>
              </div>

              <!-- 5 Vertical Hardware Faders -->
              <div class="eq-faders">
                {#each audioLabBands as gain, index (index)}
                  {@const pct = ((gain + 12) / 24) * 100}
                  {@const fillBottom = gain >= 0 ? 50 : pct}
                  {@const fillHeight = Math.abs(pct - 50)}
                  <div class="eq-fader-col">
                    <span class="eq-db-readout" class:nonzero={gain !== 0}>
                      <DotMatrixText
                        value={gain > 0 ? `+${gain}` : String(gain)}
                        height={13}
                        color={gain !== 0 ? '#FFFFFF' : 'rgba(255, 255, 255, 0.6)'}
                      />
                    </span>
                    <div
                      class="eq-fader-track"
                      role="slider"
                      tabindex={audioLabEnabled && nativeAudioAvailable ? 0 : -1}
                      aria-label={EQ_BAND_LABELS[index]}
                      aria-valuemin={-12}
                      aria-valuemax={12}
                      aria-valuenow={gain}
                      onpointerdown={(e) => onEqFaderDown(index, e)}
                      onpointermove={(e) => onEqFaderMove(index, e)}
                      onpointerup={(e) => onEqFaderUp(index, e)}
                      onpointercancel={(e) => onEqFaderUp(index, e)}
                      ondblclick={() => resetEqBand(index)}
                    >
                      <span class="eq-fader-rail"></span>
                      <span class="eq-fader-zero"></span>
                      <span
                        class="eq-fader-fill"
                        style:bottom={`${fillBottom}%`}
                        style:height={`${fillHeight}%`}
                      ></span>
                      <span class="eq-fader-thumb" style:bottom={`${pct}%`}></span>
                    </div>
                    <span class="eq-freq-label">
                      <strong>{EQ_BAND_SHORT[index]}</strong>
                      <small>{EQ_BAND_UNITS[index]}</small>
                    </span>
                  </div>
                {/each}
              </div>

              <!-- Preset Pills -->
              <div class="eq-presets-row">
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
        {@const totalTracks = libraryStatsData?.trackCount ?? songs.length}
        {@const missingMax = healthReport ? Math.max(healthReport.missingArtist, healthReport.missingAlbum, healthReport.missingYear) : 0}
        {@const completeness = healthReport && healthReport.totalTracks > 0
          ? Math.max(0.1, Math.min(1, (healthReport.totalTracks - missingMax) / healthReport.totalTracks))
          : (totalTracks > 0 ? 1 : 0.15)}
        {@const arcX = (18 + completeness * 204).toFixed(1)}
        {@const arcY = (54 - Math.sin(completeness * Math.PI) * 34).toFixed(1)}
        <section class="settings-section">
          <h2>overview</h2>
          <div class="library-balance-card">
            <span class="balance-pill">{totalTracks > 0 ? 'collection indexed' : 'no tracks yet'}</span>
            <strong class="balance-total">{totalTracks}</strong>
            <span class="balance-sub">{Math.round(completeness * 100)}% metadata completeness</span>
            <svg class="balance-arc-svg" viewBox="0 0 240 66" fill="none" aria-hidden="true">
              <path d="M 18 54 Q 120 -14 222 54" stroke="#292521" stroke-width="1.5" stroke-linecap="round" />
              <path d={`M 18 54 Q ${(18 + completeness * 102).toFixed(1)} ${(54 - completeness * 34).toFixed(1)} ${arcX} ${arcY}`} stroke="#DCC4A5" stroke-width="2" stroke-linecap="round" />
              <circle cx="18" cy="54" r="3" fill="#68615A" />
              <circle cx="222" cy="54" r="3" fill="#68615A" />
              <circle cx={arcX} cy={arcY} r="4.5" fill="#F0E4D5" stroke="#080807" stroke-width="1.5" />
            </svg>
            <div class="metric-strip-3col">
              <div><strong>{libraryStatsData?.albumCount ?? albums.length}</strong><span>albums</span></div>
              <div><strong>{libraryStatsData?.artistCount ?? artists.length}</strong><span>artists</span></div>
              <div><strong>{libraryStatsData ? formatLibraryDuration(libraryStatsData.totalDurationMs) : '0m'}</strong><span>duration</span></div>
            </div>
          </div>
          {#if healthReport && healthReport.totalTracks > 0}
            <p class="inline-message">
              missing metadata: {healthReport.missingArtist} artist, {healthReport.missingAlbum} album, {healthReport.missingYear} year tags.
            </p>
          {/if}
          <div class="settings-actions-grid">
            {#if !initialScanDone}
              <button type="button" class="secondary-btn" disabled={scanning || !nativeAudioAvailable} onclick={scanMusic}>
                <Scan size={16} weight="regular" /><span>scan all music</span>
              </button>
            {/if}
            <button type="button" class="secondary-btn" disabled={scanning || !nativeAudioAvailable} onclick={scanFolderMusic}>
              <FolderOpen size={16} weight="regular" /><span>add folder</span>
            </button>
            <button type="button" class="secondary-btn" disabled={scanning || !nativeAudioAvailable} onclick={handleRescanFolders}>
              <ArrowsClockwise size={16} weight="regular" /><span>rescan folders</span>
            </button>
            <button type="button" class="secondary-btn" disabled={!nativeAudioAvailable} onclick={handleClearHistory}>
              <Trash size={16} weight="regular" /><span>clear history</span>
            </button>
          </div>
          <div style="margin-top: 12px;">
            <button type="button" class="danger-btn" disabled={!nativeAudioAvailable || scanning} onclick={handleRebuildIndex}>
              rebuild library index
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
                      remove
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
              <DownloadSimple size={16} weight="regular" /><span>export backup</span>
            </button>
            <button type="button" class="secondary-btn" disabled={!nativeAudioAvailable || backupBusy} onclick={() => { restoreOpen = true; restoreCompleted = false; restoreMessage = ''; }}>
              <UploadSimple size={16} weight="regular" /><span>import backup</span>
            </button>
          </div>
          {#if backupMessage}<p class="inline-message">{backupMessage}</p>{/if}
          {#if !nativeAudioAvailable}<p class="inline-message">{nativeOnlyNotice}</p>{/if}
        </section>
      {/if}

    {:else if tab === 'Home'}
      {@const heroTrackCount = libraryStatsData?.trackCount ?? songs.length}
      {@const heroFavoritesCount = libraryStatsData?.favoriteCount ?? songs.filter(s => s.favorite).length}
      {@const heroProgress = playback?.hasTrack && playback.durationMs > 0
        ? Math.min(0.96, Math.max(0.04, playback.positionMs / playback.durationMs))
        : 0.42}
      {@const arcStartX = 24}
      {@const arcEndX = 256}
      {@const arcBaseY = 64}
      {@const arcPeakLift = 52}
      {@const dotX = (arcStartX + heroProgress * (arcEndX - arcStartX)).toFixed(1)}
      {@const dotY = (arcBaseY - Math.sin(heroProgress * Math.PI) * arcPeakLift).toFixed(1)}
      <!-- TAB 01: HOME (CALM MUSIC DASHBOARD — NEVER THE FULL NOW PLAYING SCREEN) -->
      <div class="home-screen">
        <header class="home-header">
          <MoteLogo size={32} showWordmark wordmarkSize={18} />
          <div class="header-actions">
            <LiquidThemeToggle
              size={30}
              checked={themeMode === 'dark'}
              tone={themeMode}
              {motionReduced}
              label={themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
              onCheckedChange={(isDark) => setThemeMode(isDark ? 'dark' : 'light')}
            />
            <button
              type="button"
              class="icon-button-ghost"
              aria-label="Options"
              onclick={() => menuSheetOpen = true}
            >
              <DotsThreeVertical size={22} weight="bold" />
            </button>
          </div>
        </header>

        <!-- Atmospheric Hero Block (Middle Reference Screen) -->
        <section class="home-atmos-hero" aria-label="Listening overview">
          <div class="atmos-dot-readout">
            <DotMatrixText
              value={playback?.hasTrack ? formatTime(playback.positionMs) : heroTrackCount}
              height={34}
              color={themeMode === 'light' ? '#0F141F' : '#FFFFFF'}
              unit={playback?.hasTrack ? '' : '°'}
            />
          </div>
          <p class="atmos-subtitle">
            {playback?.playing ? 'Now playing · Well balanced' : 'Sound, without noise'}
          </p>

          <svg class="atmos-arc-svg" viewBox="0 0 280 80" fill="none" aria-hidden="true">
            <defs>
              <linearGradient id="moteGoldArcFill" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stop-color="#E8B949" stop-opacity="0.34" />
                <stop offset="100%" stop-color="#E8B949" stop-opacity="0" />
              </linearGradient>
            </defs>
            <path d="M 6 64 Q 140 -40 274 64" stroke={themeMode === 'light' ? 'rgba(15, 23, 42, 0.14)' : 'rgba(255, 255, 255, 0.14)'} stroke-width="1" />
            <path d={`M ${arcStartX} ${arcBaseY} Q ${(arcStartX + heroProgress * ((arcEndX - arcStartX) / 2)).toFixed(1)} ${(arcBaseY - heroProgress * arcPeakLift).toFixed(1)} ${dotX} ${dotY} L ${dotX} ${arcBaseY} Z`} fill="url(#moteGoldArcFill)" />
            <path d="M 24 64 Q 140 -26 256 64" stroke={themeMode === 'light' ? 'rgba(217, 155, 38, 0.45)' : 'rgba(232, 185, 73, 0.35)'} stroke-width="1.3" stroke-linecap="round" />
            <path d={`M ${arcStartX} ${arcBaseY} Q ${(arcStartX + heroProgress * ((arcEndX - arcStartX) / 2)).toFixed(1)} ${(arcBaseY - heroProgress * arcPeakLift).toFixed(1)} ${dotX} ${dotY}`} stroke="#F4C95D" stroke-width="2" stroke-linecap="round" />
            <line x1={dotX} y1={dotY} x2={dotX} y2={arcBaseY} stroke="rgba(244, 201, 93, 0.6)" stroke-width="1" stroke-dasharray="2.5 2.5" />
            <circle cx={arcStartX} cy={arcBaseY} r="2.8" fill={themeMode === 'light' ? '#0F141F' : '#FFFFFF'} />
            <circle cx={arcEndX} cy={arcBaseY} r="2.8" fill={themeMode === 'light' ? '#0F141F' : '#FFFFFF'} />
            <circle cx={dotX} cy={arcBaseY} r="2.6" fill="#F4C95D" />
            <circle cx={dotX} cy={dotY} r="8" fill="rgba(244, 201, 93, 0.25)" />
            <circle cx={dotX} cy={dotY} r="4.2" fill="#F4C95D" />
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
              <strong>{derivedTotalDurationMs ? formatLibraryDuration(derivedTotalDurationMs) : '0m'}</strong>
              <span><Timer size={12} weight="regular" /> Duration</span>
            </div>
          </div>
        </section>

        {#if playback?.hasTrack || continueListeningTrack || heroTrackCount > 0}
          <button
            type="button"
            class="cobalt-feature-card"
            onclick={() => {
              if (playback?.hasTrack) void expandMiniPlayer();
              else if (continueListeningTrack) void playSong(continueListeningTrack.id, recentlyPlayed.length ? recentlyPlayed : songs);
              else void shuffleAllSongs();
            }}
          >
            <div class="cobalt-card-top">
              <span>{playback?.hasTrack ? 'Now playing' : 'Continue listening'}</span>
              <span class="bento-circle-badge" aria-hidden="true">
                <CaretRight size={15} weight="bold" />
              </span>
            </div>
            <div class="cobalt-card-mid">
              <DotMatrixText
                value={playback?.hasTrack && playback.durationMs > 0 ? formatTime(playback.durationMs) : heroTrackCount}
                height={26}
                color="#FFFFFF"
                unit={playback?.hasTrack ? 'min' : 'tracks'}
              />
              <MoteWave playing={playback?.playing ?? false} {motionReduced} className="cobalt-wave" />
            </div>
            <div class="cobalt-card-foot">
              <span dir="auto">{playback?.hasTrack ? displayTrackTitle : (continueListeningTrack ? (sanitizeTagText(continueListeningTrack.title) || continueListeningTrack.title) : 'Shuffle library')}</span>
              <span dir="auto">{playback?.hasTrack ? displayTrackArtist : (continueListeningTrack ? (sanitizeTagText(continueListeningTrack.artist) || continueListeningTrack.artist || 'unknown artist') : 'Tap to start')}</span>
            </div>
          </button>
        {/if}

        {#if playback?.hasTrack || continueListeningTrack}
          {#if playback?.hasTrack}
            <!-- C. Entry Points Frosted Glass Panel (Bottom of Right Reference Screen) -->
            <section class="entry-points-panel" aria-label="Quick actions">
              <div class="entry-points-head">
                <span><MusicNote size={14} weight="regular" /> Quick Actions</span>
                <small>{heroTrackCount} tracks ready</small>
              </div>
              <div class="entry-points-grid">
                <button
                  type="button"
                  class="entry-point-tile"
                  onclick={() => void shuffleAllSongs()}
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
                    pushNavSnapshot();
                    songsFilterFavorites = true;
                    tab = 'Library';
                    void openLibraryCategory('Songs', false);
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
                  onclick={openQueue}
                >
                  <span class="entry-point-icon" aria-hidden="true">
                    <Queue size={15} weight="regular" />
                  </span>
                  <strong>Queue</strong>
                  <small>{playback?.queueCount ?? 0} queued</small>
                </button>
              </div>
            </section>
          {:else}
            <!-- C. Continue Listening (Single featured editorial card) -->
            <section aria-label="Continue listening">
            <div class="section-heading">
              <h2>continue listening</h2>
              {#if playback?.hasTrack}
                <button
                  type="button"
                  class="section-heading-action"
                  onclick={() => void expandMiniPlayer()}
                >
                  <span>player</span>
                  <CaretRight size={14} weight="regular" />
                </button>
              {/if}
            </div>
            {#if continueListeningTrack}
              {@const isFeaturedCurrent = isCurrentTrack(continueListeningTrack)}
              {@const featuredProgress = isFeaturedCurrent && playback && playback.durationMs > 0
                ? Math.min(100, Math.max(0, (playback.positionMs / playback.durationMs) * 100))
                : 0}
              {@const featuredStatus = isFeaturedCurrent && playback?.playing
                ? `now playing · ${formatTime(playback.positionMs)}`
                : isFeaturedCurrent && playback && playback.positionMs > 0
                  ? `resume · ${formatTime(playback.positionMs)} / ${formatTime(playback.durationMs)}`
                  : (sanitizeTagText(continueListeningTrack.album) || continueListeningTrack.album || 'ready to play')}
              <div class="continue-card" class:is-playing={isFeaturedCurrent && (playback?.playing ?? false)}>
                <MoteWave playing={isFeaturedCurrent && (playback?.playing ?? false)} {motionReduced} className="continue-wave-mark" />
                <button
                  type="button"
                  class="continue-main"
                  onclick={() => {
                    if (isFeaturedCurrent && playback?.hasTrack) {
                      void expandMiniPlayer();
                    } else {
                      void playSong(continueListeningTrack.id, recentlyPlayed.length ? recentlyPlayed : songs);
                    }
                  }}
                  aria-label={`Continue listening to ${sanitizeTagText(continueListeningTrack.title) || continueListeningTrack.title}`}
                >
                  <span class="continue-art">
                    {#if isFeaturedCurrent && playerArtwork}
                      <img class="art-image" src={playerArtwork} alt="" />
                    {:else}
                      <Artwork
                        id={continueListeningTrack.id}
                        className="player-art-image"
                        previewSrc={continueListeningTrack.previewArtwork}
                        iconSize={24}
                      />
                    {/if}
                  </span>
                  <span class="continue-meta">
                    <span class="continue-status-line">
                      <span class="continue-status-dot" class:active={isFeaturedCurrent && (playback?.playing ?? false)}></span>
                      <span class="continue-status-text" dir="auto">{featuredStatus}</span>
                    </span>
                    <strong dir="auto">{sanitizeTagText(continueListeningTrack.title) || continueListeningTrack.title}</strong>
                    <small dir="auto">{sanitizeTagText(continueListeningTrack.artist) || continueListeningTrack.artist || 'unknown artist'}</small>
                    {#if isFeaturedCurrent && playback && playback.durationMs > 0}
                      <span class="continue-progress-track" aria-hidden="true">
                        <span class="continue-progress-fill" style:width={`${featuredProgress}%`}></span>
                      </span>
                    {/if}
                  </span>
                </button>
                <button
                  type="button"
                  class="continue-play-btn"
                  aria-label={isFeaturedCurrent && playback?.playing ? 'Pause' : 'Play'}
                  onclick={() => {
                    if (isFeaturedCurrent && playback?.hasTrack) {
                      void toggle();
                    } else {
                      void playSong(continueListeningTrack.id, recentlyPlayed.length ? recentlyPlayed : songs);
                    }
                  }}
                >
                  <PlayPauseIcon playing={isFeaturedCurrent && (playback?.playing ?? false)} size={18} {motionReduced} />
                </button>
              </div>
            {:else if playback?.hasTrack}
              {@const fallbackProgress = playback.durationMs > 0
                ? Math.min(100, Math.max(0, (playback.positionMs / playback.durationMs) * 100))
                : 0}
              <div class="continue-card" class:is-playing={playback.playing}>
                <MoteWave playing={playback.playing} {motionReduced} className="continue-wave-mark" />
                <button
                  type="button"
                  class="continue-main"
                  onclick={() => void expandMiniPlayer()}
                  aria-label={`Open Now Playing for ${displayTrackTitle}`}
                >
                  <span class="continue-art">
                    {#if playerArtwork}
                      <img class="art-image" src={playerArtwork} alt="" />
                    {:else}
                      <BrandArtworkFallback variant="compact" seed={playback.trackId ?? playback.artworkKey} />
                    {/if}
                  </span>
                  <span class="continue-meta">
                    <span class="continue-status-line">
                      <span class="continue-status-dot" class:active={playback.playing}></span>
                      <span class="continue-status-text">{playback.playing ? `now playing · ${formatTime(playback.positionMs)}` : `resume · ${formatTime(playback.positionMs)}`}</span>
                    </span>
                    <strong dir="auto">{displayTrackTitle}</strong>
                    <small dir="auto">{displayTrackArtist}</small>
                    {#if playback.durationMs > 0}
                      <span class="continue-progress-track" aria-hidden="true">
                        <span class="continue-progress-fill" style:width={`${fallbackProgress}%`}></span>
                      </span>
                    {/if}
                  </span>
                </button>
                <button
                  type="button"
                  class="continue-play-btn"
                  aria-label={playback.playing ? 'Pause' : 'Play'}
                  onclick={toggle}
                >
                  <PlayPauseIcon playing={playback.playing} size={18} {motionReduced} />
                </button>
              </div>
            {/if}
            </section>
          {/if}

          <!-- D. Recently Played (Up to 3 deduplicated recently played tracks) -->
          {#if homeRecentTracks.length > 0}
            <section aria-label="Recently played">
              <div class="section-heading">
                <h2>recently played</h2>
                <button
                  type="button"
                  class="section-heading-action"
                  onclick={() => {
                    pushNavSnapshot();
                    tab = 'Library';
                    void openLibraryCategory('Songs', false);
                  }}
                >
                  <span>all</span>
                  <CaretRight size={14} weight="regular" />
                </button>
              </div>
              <div class="song-list">
                {#each homeRecentTracks as song (song.id)}
                  <SongRow
                    {song}
                    active={activeTrackId === song.id}
                    isPlaying={activeTrackId === song.id && isPlaybackPlaying}
                    pending={favoritePendingSet.has(song.id)}
                    queuePending={queueAdding}
                    selectionMode={selectionKind === 'songs'}
                    selected={selectedSongIdSet.has(String(song.id))}
                    onLongPress={() => enterSelection('songs', String(song.id))}
                    onPlay={(id) => selectionKind === 'songs'
                      ? toggleSelection('songs', String(id))
                      : playSong(id, recentlyPlayed.some(t => t.id === id) ? recentlyPlayed : songs)}
                    onFavorite={favoriteSong}
                    onAdd={openAddToPlaylist}
                    onQueue={(s) => addSongToQueue(s, false)}
                    onQueueNext={(s) => addSongToQueue(s, true)}
                    onDetails={openTrackDetails}
                    onDelete={(s) => deleteTargetTrack = s}
                  />
                {/each}
              </div>
            </section>
          {/if}

          <!-- E. Optional Recently Added (Only distinct albums not already shown above) -->
          {#if homeRecentAlbums.length > 0}
            <section aria-label="Recently added">
              <div class="section-heading">
                <h2>recently added</h2>
                <button
                  type="button"
                  class="section-heading-action"
                  onclick={() => {
                    pushNavSnapshot();
                    tab = 'Library';
                    void openLibraryCategory('Albums', false);
                  }}
                >
                  <span>albums</span>
                  <CaretRight size={14} weight="regular" />
                </button>
              </div>
              <div class="home-albums-strip">
                {#each homeRecentAlbums as album (`${album.title}\0${album.artist ?? ''}`)}
                  <button
                    type="button"
                    class="home-album-card"
                    onclick={() => {
                      pushNavSnapshot();
                      tab = 'Library';
                      libraryCategory = 'Albums';
                      void openAlbum(album, false);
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

        {:else if libraryInitialized}
          <!-- Empty Home State -->
          <div class="center-empty" style="margin-top: 72px;">
            <MoteLogo size={42} />
            <h2>your music starts here</h2>
            <p>
              {#if nativeAudioAvailable && !initialScanDone}
                scan your device storage once to index your local music collection. new tracks added later are detected automatically.
              {:else}
                choose a music folder or open local audio files to start listening.
              {/if}
            </p>
            <div class="idle-cta-row" style="margin-top: 8px;">
              {#if nativeAudioAvailable}
                {#if !initialScanDone}
                  <button type="button" class="primary-btn" disabled={scanning} onclick={scanMusic}>
                    <Scan size={16} weight="regular" /><span>scan all music</span>
                  </button>
                {/if}
                <button type="button" class="secondary-btn" disabled={scanning} onclick={scanFolderMusic}>
                  <FolderOpen size={16} weight="regular" /><span>choose folder</span>
                </button>
              {:else}
                <button type="button" class="primary-btn" onclick={openAudio}>
                  <FolderOpen size={16} weight="regular" /><span>open audio files</span>
                </button>
              {/if}
            </div>
          </div>
        {/if}
      </div>

    {:else if tab === 'Library'}
      <!-- TAB 02: LIBRARY (OPENS TO 4-TILE HUB FIRST, DRILLS DOWN TO SUBTABS WITH HORIZONTAL SWIPE) -->
      <div class="library-screen" use:librarySwipeGesture>
        {#if libraryCategory === 'Hub'}
          <header class="page-header">
            <div class="page-header-left">
              <h1>library</h1>
            </div>
            <div class="header-actions">
              <LiquidThemeToggle
                size={30}
                checked={themeMode === 'dark'}
                tone={themeMode}
                {motionReduced}
                label={themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
                onCheckedChange={(isDark) => setThemeMode(isDark ? 'dark' : 'light')}
              />
              <button type="button" class="icon-button-ghost" aria-label="Library options" onclick={() => menuSheetOpen = true}>
                <DotsThreeVertical size={22} weight="bold" />
              </button>
            </div>
          </header>

          <div class="library-hub-grid" role="list">
            <button type="button" class="library-tile tile-sage" onclick={() => openLibraryCategory('Songs')}>
              <span class="library-tile-bg-icon" aria-hidden="true">
                <MusicNote size={108} weight="regular" />
              </span>
              <span class="library-tile-head">
                <span>Songs</span>
              </span>
              <div class="library-tile-metric">
                <div class="library-tile-dotcount">
                  <DotMatrixText value={libraryStatsData?.trackCount ?? songs.length} height={28} color="#FFFFFF" unit="°" />
                </div>
                <span class="library-tile-sub">All tracks indexed</span>
              </div>
            </button>
            <button type="button" class="library-tile tile-cobalt" onclick={() => openLibraryCategory('Albums')}>
              <span class="library-tile-bg-icon" aria-hidden="true">
                <VinylRecord size={108} weight="regular" />
              </span>
              <span class="library-tile-head">
                <span>Albums</span>
              </span>
              <div class="library-tile-metric">
                <div class="library-tile-dotcount">
                  <DotMatrixText value={derivedAlbumCount} height={28} color="#FFFFFF" unit="°" />
                </div>
                <span class="library-tile-sub">Full releases</span>
              </div>
            </button>
            <button type="button" class="library-tile tile-amber" onclick={() => openLibraryCategory('Artists')}>
              <span class="library-tile-bg-icon" aria-hidden="true">
                <User size={108} weight="regular" />
              </span>
              <span class="library-tile-head">
                <span>Artists</span>
              </span>
              <div class="library-tile-metric">
                <div class="library-tile-dotcount">
                  <DotMatrixText value={derivedArtistCount} height={28} color="#FFFFFF" unit="°" />
                </div>
                <span class="library-tile-sub">Performers</span>
              </div>
            </button>
            <button type="button" class="library-tile tile-plum" onclick={() => openLibraryCategory('Playlists')}>
              <span class="library-tile-bg-icon" aria-hidden="true">
                <PlaylistIcon size={108} weight="regular" />
              </span>
              <span class="library-tile-head">
                <span>Playlists</span>
              </span>
              <div class="library-tile-metric">
                <div class="library-tile-dotcount">
                  <DotMatrixText value={playlists.length} height={28} color="#FFFFFF" unit="°" />
                </div>
                <span class="library-tile-sub">Custom mixes</span>
              </div>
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
                {#each recentlyPlayed.slice(0, 8) as song (song.id)}
                  <SongRow
                    {song}
                    active={activeTrackId === song.id}
                    isPlaying={activeTrackId === song.id && isPlaybackPlaying}
                    pending={favoritePendingSet.has(song.id)}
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
                    active={activeTrackId === song.id}
                    isPlaying={activeTrackId === song.id && isPlaybackPlaying}
                    pending={favoritePendingSet.has(song.id)}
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
                <h2>no music found</h2>
                <p>
                  {#if nativeAudioAvailable && !initialScanDone}
                    scan your device storage once to build your offline collection.
                  {:else}
                    choose a folder or open local audio files to populate your library.
                  {/if}
                </p>
                <div class="idle-cta-row" style="margin-top: 8px;">
                  {#if nativeAudioAvailable}
                    {#if !initialScanDone}
                      <button type="button" class="primary-btn" disabled={scanning} onclick={scanMusic}>
                        <Scan size={16} weight="regular" /><span>scan all music</span>
                      </button>
                    {/if}
                    <button type="button" class="secondary-btn" disabled={scanning} onclick={scanFolderMusic}>
                      <FolderOpen size={16} weight="regular" /><span>choose folder</span>
                    </button>
                  {:else}
                    <button type="button" class="primary-btn" onclick={openAudio}>
                      <FolderOpen size={16} weight="regular" /><span>open audio files</span>
                    </button>
                  {/if}
                </div>
              </div>
            {/if}
          </section>

        {:else}
          <header class="page-header">
            <div class="page-header-left">
              {#if selectedAlbum || selectedArtist || selectedPlaylist}
                <button
                  type="button"
                  class="icon-button-ghost"
                  aria-label="Back to library"
                  onclick={() => handleBackAction()}
                >
                  <ArrowLeft size={22} weight="regular" />
                </button>
              {/if}
              <h1 dir="auto">
                {selectedAlbum ? selectedAlbum.title : selectedArtist ? selectedArtist.name : selectedPlaylist ? selectedPlaylist.name : 'library'}
              </h1>
            </div>
            <div class="header-actions">
              {#if !selectedAlbum && !selectedArtist && !selectedPlaylist}
                {@const activeSortBadge = libraryCategory === 'Songs'
                  ? (songsFilterFavorites ? 'favorites' : (songSortChoice === 'recent' ? 'recent' : songSortChoice === 'played' ? 'played' : songSortChoice))
                  : libraryCategory === 'Albums'
                    ? (albumSort === 'tracks' ? 'songs' : albumSort)
                    : libraryCategory === 'Artists'
                      ? (artistSort === 'name' ? 'a–z' : artistSort === 'tracks' ? 'songs' : 'albums')
                      : (playlistSort === 'name' ? 'a–z' : playlistSort === 'tracks' ? 'songs' : 'newest')}
                <div class="library-options-anchor">
                  <button
                    type="button"
                    class="library-options-trigger"
                    class:open={libraryOptionsOpen}
                    class:filtered={libraryCategory === 'Songs' && songsFilterFavorites}
                    aria-label="Filter and sort"
                    aria-expanded={libraryOptionsOpen}
                    onclick={() => libraryOptionsOpen = !libraryOptionsOpen}
                  >
                    <SlidersHorizontal size={14} weight="regular" />
                    <span>{activeSortBadge}</span>
                    {#if libraryCategory === 'Songs' && songsFilterFavorites}
                      <span class="library-filter-dot" aria-hidden="true"></span>
                    {/if}
                  </button>

                  {#if libraryOptionsOpen}
                    <div class="library-options-popover" role="dialog" aria-label="Filter and sort options">
                      <div class="library-options-head">
                        <span>
                          {#if libraryCategory === 'Songs'}
                            {displayedSongs.length} {displayedSongs.length === 1 ? 'song' : 'songs'}
                          {:else if libraryCategory === 'Albums'}
                            {displayedAlbums.length} {displayedAlbums.length === 1 ? 'album' : 'albums'}
                          {:else if libraryCategory === 'Artists'}
                            {displayedArtists.length} {displayedArtists.length === 1 ? 'artist' : 'artists'}
                          {:else}
                            {displayedPlaylists.length} {displayedPlaylists.length === 1 ? 'playlist' : 'playlists'}
                          {/if}
                        </span>
                        <small>{libraryCategory.toLowerCase()}</small>
                      </div>

                      {#if libraryCategory === 'Songs'}
                        <div class="library-options-segment" role="group" aria-label="Filter songs">
                          <span
                            class="library-options-segment-pill"
                            style:transform={songsFilterFavorites ? 'translateX(100%)' : 'translateX(0)'}
                            aria-hidden="true"
                          ></span>
                          <button
                            type="button"
                            class:active={!songsFilterFavorites}
                            onclick={() => { songsFilterFavorites = false; void loadSongs(); }}
                          >
                            all
                          </button>
                          <button
                            type="button"
                            class:active={songsFilterFavorites}
                            onclick={() => { songsFilterFavorites = true; void loadSongs(); }}
                          >
                            <Heart size={12} weight={songsFilterFavorites ? 'fill' : 'regular'} />
                            <span>favorites</span>
                          </button>
                        </div>
                      {/if}

                      <p class="library-options-label">sort by</p>
                      <div class="library-options-list">
                        {#if libraryCategory === 'Songs'}
                          {#each sortSelectOptions as opt (opt.value)}
                            <button
                              type="button"
                              class="library-option-item"
                              class:selected={songSortChoice === opt.value}
                              onclick={() => {
                                songSortChoice = opt.value as SongSortChoice;
                                if (opt.value === 'played') {
                                  void loadRecentlyPlayed();
                                } else {
                                  sort = opt.value as TrackSort;
                                  saveSortPreference(sort);
                                  void loadSongs();
                                }
                                libraryOptionsOpen = false;
                              }}
                            >
                              <span>{opt.label}</span>
                              {#if songSortChoice === opt.value}<Check size={14} weight="bold" />{/if}
                            </button>
                          {/each}
                        {:else if libraryCategory === 'Albums'}
                          {#each albumSortOptions as opt (opt.value)}
                            <button
                              type="button"
                              class="library-option-item"
                              class:selected={albumSort === opt.value}
                              onclick={() => {
                                albumSort = opt.value as AlbumSort;
                                try { localStorage.setItem('mote-albums-sort', albumSort); } catch {}
                                libraryOptionsOpen = false;
                              }}
                            >
                              <span>{opt.label}</span>
                              {#if albumSort === opt.value}<Check size={14} weight="bold" />{/if}
                            </button>
                          {/each}
                        {:else if libraryCategory === 'Artists'}
                          {#each artistSortOptions as opt (opt.value)}
                            <button
                              type="button"
                              class="library-option-item"
                              class:selected={artistSort === opt.value}
                              onclick={() => {
                                artistSort = opt.value as ArtistSort;
                                try { localStorage.setItem('mote-artists-sort', artistSort); } catch {}
                                libraryOptionsOpen = false;
                              }}
                            >
                              <span>{opt.label}</span>
                              {#if artistSort === opt.value}<Check size={14} weight="bold" />{/if}
                            </button>
                          {/each}
                        {:else}
                          {#each playlistSortOptions as opt (opt.value)}
                            <button
                              type="button"
                              class="library-option-item"
                              class:selected={playlistSort === opt.value}
                              onclick={() => {
                                playlistSort = opt.value as PlaylistSort;
                                try { localStorage.setItem('mote-playlists-sort', playlistSort); } catch {}
                                libraryOptionsOpen = false;
                              }}
                            >
                              <span>{opt.label}</span>
                              {#if playlistSort === opt.value}<Check size={14} weight="bold" />{/if}
                            </button>
                          {/each}
                        {/if}
                      </div>
                    </div>
                  {/if}
                </div>
              {/if}
              <LiquidThemeToggle
                size={30}
                checked={themeMode === 'dark'}
                tone={themeMode}
                {motionReduced}
                label={themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
                onCheckedChange={(isDark) => setThemeMode(isDark ? 'dark' : 'light')}
              />
              <button type="button" class="icon-button-ghost" aria-label="Library options" onclick={() => menuSheetOpen = true}>
                <DotsThreeVertical size={22} weight="bold" />
              </button>
            </div>
          </header>

          {#if !selectedAlbum && !selectedArtist && !selectedPlaylist}
            <div class="library-subtabs" role="tablist" aria-label="Library categories">
              <span
                class="library-subtabs-indicator"
                style:transform={`translateX(${activeSubCategoryIndex * 100}%)`}
                aria-hidden="true"
              ></span>
              {#each subCategories as sub (sub.id)}
                {@const isSubActive = libraryCategory === sub.id}
                <button
                  type="button"
                  role="tab"
                  class="library-subtab"
                  class:active={isSubActive}
                  aria-selected={isSubActive}
                  onclick={() => openLibraryCategory(sub.id)}
                >
                  <span>{sub.label}</span>
                </button>
              {/each}
            </div>
          {/if}

          {#key libraryCategory}
            <div class="library-section-fade">
              {#if libraryCategory === 'Songs'}
                {#if displayedSongs.length}
                  <VirtualSongList
                    songs={displayedSongs}
                    scrollElement={contentElement}
                    {activeTrackId}
                    isPlaying={isPlaybackPlaying}
                    {favoritePendingSet}
                    queuePending={queueAdding}
                    selectionMode={selectionKind === 'songs'}
                    selectedIdSet={selectedSongIdSet}
                    overscan={8}
                    rowHeight={60}
                    onLongPress={(song) => enterSelection('songs', String(song.id))}
                    onPlay={(id) => selectionKind === 'songs' ? toggleSelection('songs', String(id)) : playSong(id, displayedSongs)}
                    onFavorite={favoriteSong}
                    onAdd={openAddToPlaylist}
                    onQueue={(s) => addSongToQueue(s, false)}
                    onQueueNext={(s) => addSongToQueue(s, true)}
                    onDetails={openTrackDetails}
                    onDelete={(s) => deleteTargetTrack = s}
                  />
                  {#if moreSongs && songSortChoice !== 'played'}
                    <button type="button" class="secondary-btn load-more" disabled={libraryBusy} onclick={() => loadSongs(true)}>
                      load more songs
                    </button>
                  {/if}
                {:else if libraryInitialized}
                  <div class="center-empty">
                    <h2>{songsFilterFavorites ? 'no favorites yet' : 'no music found'}</h2>
                    <p>
                      {#if songsFilterFavorites}
                        heart a track from its menu or now playing screen to find it here.
                      {:else if nativeAudioAvailable && !initialScanDone}
                        grant music access once to index the audio files stored on your device.
                      {:else}
                        add a music folder or open local audio files to populate your library.
                      {/if}
                    </p>
                    {#if !songsFilterFavorites}
                      <div class="idle-cta-row" style="margin-top: 8px;">
                        {#if nativeAudioAvailable}
                          {#if !initialScanDone}
                            <button type="button" class="primary-btn" disabled={scanning} onclick={scanMusic}>
                              <Scan size={16} weight="regular" /><span>scan all music</span>
                            </button>
                          {/if}
                          <button type="button" class="secondary-btn" disabled={scanning} onclick={scanFolderMusic}>
                            <FolderOpen size={16} weight="regular" /><span>choose folder</span>
                          </button>
                        {:else}
                          <button type="button" class="primary-btn" onclick={openAudio}>
                            <FolderOpen size={16} weight="regular" /><span>open audio files</span>
                          </button>
                        {/if}
                      </div>
                    {/if}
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
                        {selectedAlbum.artist || 'unknown artist'} · {selectedAlbum.trackCount} {selectedAlbum.trackCount === 1 ? 'song' : 'songs'}{selectedAlbum.year ? ` · ${selectedAlbum.year}` : ''}
                      </p>
                    </div>
                  </div>
                  <div class="collection-hero-actions">
                    <button type="button" class="primary-btn" disabled={!collectionTracks.length} onclick={() => collectionTracks[0] && playCollectionTrack(collectionTracks[0].id)}>
                      <Play size={15} weight="fill" /><span>play all</span>
                    </button>
                    <button type="button" class="secondary-btn" disabled={!collectionTracks.length} onclick={playCollectionShuffled}>
                      <Shuffle size={15} weight="regular" /><span>shuffle</span>
                    </button>
                  </div>
                  <div class="song-list">
                    {#each collectionTracks as song, i (song.id)}
                      <SongRow
                        {song}
                        indexLabel={String(song.trackNumber ?? i + 1)}
                        active={activeTrackId === song.id}
                        isPlaying={activeTrackId === song.id && isPlaybackPlaying}
                        pending={favoritePendingSet.has(song.id)}
                        queuePending={queueAdding}
                        selectionMode={selectionKind === 'songs'}
                        selected={selectedSongIdSet.has(String(song.id))}
                        onLongPress={() => enterSelection('songs', String(song.id))}
                        onPlay={(id) => selectionKind === 'songs' ? toggleSelection('songs', String(id)) : playCollectionTrack(id)}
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
                      load more tracks
                    </button>
                  {/if}
                {:else}
                  {#if displayedAlbums.length}
                    <!-- Two-Column Square Album Artwork Grid -->
                    <div class="album-grid">
                      {#each displayedAlbums as album (`${album.title}\0${album.artist ?? ''}`)}
                        {@const key = albumKey(album)}
                        {@const selected = isSelected('albums', key)}
                        <button
                          type="button"
                          class="album-grid-card"
                          class:selected
                          use:longPress={() => enterSelection('albums', key)}
                          aria-pressed={selectionKind === 'albums' ? selected : undefined}
                          onclick={() => selectionKind === 'albums' ? toggleSelection('albums', key) : openAlbum(album)}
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
                    {#if moreAlbums}
                      <button type="button" class="secondary-btn load-more" onclick={async () => { const next = await getAlbums(albums.length); albums = [...albums, ...next]; moreAlbums = next.length === 100; }}>
                        load more albums
                      </button>
                    {/if}
                  {:else}
                    <div class="center-empty">
                      <h2>no music found</h2>
                      <p>albums appear automatically once local music files are indexed.</p>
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
                      <Play size={15} weight="fill" /><span>play</span>
                    </button>
                    <button type="button" class="secondary-btn" disabled={!collectionTracks.length} onclick={playCollectionShuffled}>
                      <Shuffle size={15} weight="regular" /><span>shuffle</span>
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
                        active={activeTrackId === song.id}
                        isPlaying={activeTrackId === song.id && isPlaybackPlaying}
                        pending={favoritePendingSet.has(song.id)}
                        queuePending={queueAdding}
                        selectionMode={selectionKind === 'songs'}
                        selected={selectedSongIdSet.has(String(song.id))}
                        onLongPress={() => enterSelection('songs', String(song.id))}
                        onPlay={(id) => selectionKind === 'songs' ? toggleSelection('songs', String(id)) : playCollectionTrack(id)}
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
                  {#if displayedArtists.length}
                    <ArtistDirectory
                      artists={displayedArtists}
                      alphabetical={artistSort === 'name'}
                      selectionMode={selectionKind === 'artists'}
                      selectedKeys={selectionKind === 'artists' ? Array.from(selectedIds) : []}
                      onLongPress={(artist) => enterSelection('artists', artist.name)}
                      onSelect={(artist) => selectionKind === 'artists' ? toggleSelection('artists', artist.name) : openArtist(artist)}
                    />
                    {#if moreArtists}
                      <button type="button" class="secondary-btn load-more" onclick={async () => { const next = await getArtists(artists.length); artists = [...artists, ...next]; moreArtists = next.length === 100; }}>
                        load more artists
                      </button>
                    {/if}
                  {:else}
                    <div class="center-empty">
                      <h2>no music found</h2>
                      <p>artists appear automatically once local music files are indexed.</p>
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
                    <input type="text" placeholder="rename playlist" bind:value={playlistName} />
                    <button type="submit" class="primary-btn" disabled={playlistBusy || !playlistName.trim()}>save</button>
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
                      <Play size={15} weight="fill" /><span>play</span>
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
                      <Shuffle size={15} weight="regular" /><span>shuffle</span>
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
                  <form class="playlist-form glass-create-bar" onsubmit={(e) => { e.preventDefault(); void savePlaylist(); }}>
                    <input type="text" placeholder="new playlist name..." bind:value={playlistName} />
                    <button
                      type="submit"
                      class="glass-create-btn"
                      aria-label="Create playlist"
                      disabled={playlistBusy || !playlistName.trim() || !nativeAudioAvailable}
                    >
                      <Plus size={16} weight="bold" />
                      <span>create</span>
                    </button>
                  </form>
                  {#if playlistMessage}<p class="inline-message">{playlistMessage}</p>{/if}
                  {#if displayedPlaylists.length}
                    <div class="collection-list">
                      {#each displayedPlaylists as pl (pl.id)}
                        {@const key = String(pl.id)}
                        {@const selected = isSelected('playlists', key)}
                        <button
                          type="button"
                          class="playlist-list-row"
                          class:selected
                          use:longPress={() => enterSelection('playlists', key)}
                          aria-pressed={selectionKind === 'playlists' ? selected : undefined}
                          onclick={() => selectionKind === 'playlists' ? toggleSelection('playlists', key) : openPlaylist(pl)}
                        >
                          <span class="playlist-cover-wrap">
                            <PlaylistCover choice={playlistCovers[String(pl.id)] ?? 'default'} />
                            {#if selected}
                              <span class="selection-check" aria-hidden="true"><Check size={11} weight="bold" /></span>
                            {/if}
                          </span>
                          <span dir="auto">{pl.name}</span>
                          <small>{pl.trackCount}</small>
                          {#if selectionKind !== 'playlists'}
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

    {:else if tab === 'Search'}
      <!-- TAB 03: SEARCH (LOCAL MUSIC ONLY) -->
      <div class="search-screen">
        <header class="page-header">
          <div class="page-header-left">
            <h1>search</h1>
          </div>
          <div class="header-actions">
            <LiquidThemeToggle
              size={30}
              checked={themeMode === 'dark'}
              tone={themeMode}
              {motionReduced}
              label={themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
              onCheckedChange={(isDark) => setThemeMode(isDark ? 'dark' : 'light')}
            />
            <button type="button" class="icon-button-ghost" aria-label="Search options" onclick={() => menuSheetOpen = true}>
              <DotsThreeVertical size={22} weight="bold" />
            </button>
          </div>
        </header>

        <label class="search-box">
          <MagnifyingGlass size={18} weight="regular" />
          <input
            type="search"
            bind:this={searchInput}
            placeholder="search songs, artists, albums..."
            bind:value={query}
            oncompositionstart={() => searchComposing = true}
            oncompositionend={() => searchComposing = false}
            onkeydown={(e) => {
              if (e.key === 'Enter' && query.trim()) {
                recordRecentSearch(query);
              }
            }}
          />
          {#if query}
            <button type="button" aria-label="Clear search" onclick={() => { query = ''; searchInput?.focus(); }}>
              <X size={18} weight="regular" />
            </button>
          {/if}
        </label>

        {#if query.trim()}
          <div class="search-filters" role="tablist" aria-label="Search result categories">
            {#each searchCategories as cat (cat)}
              <button
                type="button"
                role="tab"
                class="filter-pill"
                class:active={searchCategory === cat}
                aria-selected={searchCategory === cat}
                onclick={() => searchCategory = cat}
              >
                {cat.toLowerCase()}
              </button>
            {/each}
          </div>
        {/if}

        {#if searchBusy}
          <div class="search-linear-progress" role="status" aria-label="Searching local music"></div>
        {/if}

        {#if searchMessage}
          <p class="inline-message" role="alert">{searchMessage}</p>
        {/if}

        {#if !query.trim()}
          {#if recentSearches.length > 0}
            <section class="recent-searches" aria-label="Recent searches">
              <div class="section-heading">
                <h2>recent searches</h2>
                <button type="button" class="section-heading-action" onclick={clearRecentSearches}>
                  <span>clear</span>
                </button>
              </div>
              <div class="recent-search-chips">
                {#each recentSearches as term (term)}
                  <div class="recent-search-chip">
                    <button
                      type="button"
                      class="recent-search-select"
                      onclick={() => { query = term; searchInput?.focus(); }}
                    >
                      {term}
                    </button>
                    <button
                      type="button"
                      class="recent-search-remove"
                      aria-label={`Remove ${term} from recent searches`}
                      onclick={() => removeRecentSearch(term)}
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
                <DotMatrixText value={libraryStatsData?.trackCount ?? songs.length} height={28} color={themeMode === 'light' ? '#0F141F' : '#FFFFFF'} unit="°" />
                <MoteWave playing={playback?.playing ?? false} {motionReduced} className="cobalt-wave" />
              </div>
              <p class="search-hero-sub">Search songs, albums and artists across your offline collection.</p>
            </div>
          {/if}
        {:else}
          {@const showSongs = (searchCategory === 'All' || searchCategory === 'Songs') && searchResults.length > 0}
          {@const showAlbums = (searchCategory === 'All' || searchCategory === 'Albums') && searchAlbumMatches.length > 0}
          {@const showArtists = (searchCategory === 'All' || searchCategory === 'Artists') && searchArtistMatches.length > 0}
          {#if !searchBusy && !showSongs && !showAlbums && !showArtists}
            <div class="center-empty">
              <MagnifyingGlass size={28} weight="light" />
              <h2>no results found</h2>
              <p>no local music matched “{query.trim()}”.</p>
            </div>
          {:else}
            <div class="search-results-fade">
              {#if showSongs}
                <div class="section-heading"><h2>songs</h2></div>
                <div class="song-list">
                  {#each searchResults as song (song.id)}
                    <SongRow
                      {song}
                      active={activeTrackId === song.id}
                      isPlaying={activeTrackId === song.id && isPlaybackPlaying}
                      pending={favoritePendingSet.has(song.id)}
                      queuePending={queueAdding}
                      selectionMode={selectionKind === 'songs'}
                      selected={selectedSongIdSet.has(String(song.id))}
                      onLongPress={() => enterSelection('songs', String(song.id))}
                      onPlay={(id) => {
                        if (selectionKind === 'songs') {
                          toggleSelection('songs', String(id));
                          return;
                        }
                        recordRecentSearch(query);
                        void playSearchTrack(id);
                      }}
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
                    more results
                  </button>
                {/if}
              {/if}

              {#if showAlbums}
                <div class="section-heading"><h2>albums</h2></div>
                <div class="collection-list">
                  {#each searchAlbumMatches as album (`${album.title}\0${album.artist ?? ''}`)}
                    <button type="button" class="collection-row" onclick={() => { pushNavSnapshot(); tab = 'Library'; libraryCategory = 'Albums'; void openAlbum(album, false); }}>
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
                  {#each searchArtistMatches as artist (artist.name)}
                    <button type="button" class="collection-row" onclick={() => { pushNavSnapshot(); tab = 'Library'; libraryCategory = 'Artists'; void openArtist(artist, false); }}>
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
    {/if}
  </main>

  <!-- UNIFIED BOTTOM DOCK: MINI PLAYER + NAVIGATION -->
  {#if selectionKind !== null && !settings && !nowPlayingOpen}
    <div class="selection-topbar" role="region" aria-label="Selection controls">
      <div class="selection-topbar-left">
        <button type="button" class="icon-button-ghost" aria-label="Exit selection" onclick={clearSelection}>
          <X size={20} weight="regular" />
        </button>
        <strong>{selectedIds.size} selected</strong>
      </div>
      <button type="button" class="text-action" onclick={selectAllCurrent}>
        {allCurrentSelected ? 'deselect all' : 'select all'}
      </button>
    </div>

    <div class="selection-dock" role="toolbar" aria-label="Batch actions">
      {#if selectionKind === 'songs'}
        <button type="button" class="selection-action-btn" disabled={selectionBusy || !nativeAudioAvailable} onclick={() => void handleSelectionQueue(true)}>
          <ListPlus size={20} weight="regular" />
          <span>play next</span>
        </button>
        <button type="button" class="selection-action-btn" disabled={selectionBusy || !nativeAudioAvailable} onclick={() => void handleSelectionQueue(false)}>
          <Plus size={20} weight="regular" />
          <span>queue</span>
        </button>
        <button type="button" class="selection-action-btn" disabled={selectionBusy || !nativeAudioAvailable} onclick={() => void handleSelectionAddToPlaylist()}>
          <PlaylistIcon size={20} weight="regular" />
          <span>playlist</span>
        </button>
        <button type="button" class="selection-action-btn" disabled={selectionBusy} aria-label="More selection actions" onclick={() => selectionMenuOpen = true}>
          <DotsThreeVertical size={20} weight="bold" />
          <span>more</span>
        </button>
      {:else if selectionKind === 'albums' || selectionKind === 'artists'}
        <button type="button" class="selection-action-btn" disabled={selectionBusy} onclick={() => void handleSelectionPlay(false)}>
          <Play size={20} weight="fill" />
          <span>play</span>
        </button>
        <button type="button" class="selection-action-btn" disabled={selectionBusy || !nativeAudioAvailable} onclick={() => void handleSelectionPlay(true)}>
          <Shuffle size={20} weight="regular" />
          <span>shuffle</span>
        </button>
        <button type="button" class="selection-action-btn" disabled={selectionBusy || !nativeAudioAvailable} onclick={() => void handleSelectionQueue(false)}>
          <Plus size={20} weight="regular" />
          <span>queue</span>
        </button>
        <button type="button" class="selection-action-btn" disabled={selectionBusy || !nativeAudioAvailable} onclick={() => void handleSelectionAddToPlaylist()}>
          <PlaylistIcon size={20} weight="regular" />
          <span>playlist</span>
        </button>
      {:else if selectionKind === 'playlists'}
        <button type="button" class="selection-action-btn" disabled={selectionBusy} onclick={() => void handleSelectionPlay(false)}>
          <Play size={20} weight="fill" />
          <span>play</span>
        </button>
        <button type="button" class="selection-action-btn" disabled={selectionBusy || !nativeAudioAvailable} onclick={() => void handleSelectionQueue(false)}>
          <Plus size={20} weight="regular" />
          <span>queue</span>
        </button>
        <button type="button" class="selection-action-btn danger" disabled={selectionBusy || !nativeAudioAvailable} onclick={() => batchDeleteConfirmOpen = true}>
          <Trash size={20} weight="regular" />
          <span>delete</span>
        </button>
      {/if}
    </div>
  {:else if (hasMiniPlayer && playback) || (!settings && (!nowPlayingOpen || nowPlayingClosing))}
    <div class="bottom-dock">
      {#if hasMiniPlayer && playback}
        <MiniPlayer
          {playback}
          artwork={playerArtwork}
          title={displayTrackTitle}
          artist={displayTrackArtist}
          {motionReduced}
          onToggle={toggle}
          onExpand={expandMiniPlayer}
          onNext={() => void skipTrack(true)}
          onPrevious={() => void skipTrack(false)}
        />
      {/if}

      {#if !settings && (!nowPlayingOpen || nowPlayingClosing)}
        <BottomNavigation activeTab={tab} tone={themeMode} {motionReduced} onSelect={switchTab} />
      {/if}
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
</div>

<!-- SEPARATE FULL-SCREEN DESTINATION: NOW PLAYING -->
{#if nowPlayingOpen && playback?.hasTrack}
  {@const metaKey = `${playback.trackId ?? ''}-${playback.artworkKey ?? ''}-${displayTrackTitle}`}
  {@const artKey = playerArtworkResolvedKey || playback.artworkKey || String(playback.trackId ?? '')}
  <div
    class="now-playing-screen"
    class:opening={nowPlayingOpening}
    class:swiping={npSwiping}
    class:closing={nowPlayingClosing}
    bind:this={nowPlayingScreenEl}
    role="dialog"
    aria-modal="true"
    aria-label="Now Playing"
    tabindex="-1"
    style:transform={nowPlayingClosing
      ? `translate3d(0, ${Math.max(48, npSwipeOffsetY + 64)}px, 0)`
      : (npSwipeOffsetY > 0 ? `translate3d(0, ${npSwipeOffsetY}px, 0)` : undefined)}
    style:opacity={nowPlayingClosing ? 0 : undefined}
    style:--cover-accent-1={coverAccentStops[0]}
    style:--cover-accent-2={coverAccentStops[1]}
    style:--cover-accent-3={coverAccentStops[2]}
    style:--cover-progress-grad={`linear-gradient(90deg, ${coverAccentStops[0]} 0%, ${coverAccentStops[1]} 50%, ${coverAccentStops[2]} 100%)`}
    use:nowPlayingDismissGesture
  >
    <div class="now-playing-backdrop" aria-hidden="true">
      {#if playerBackdropArtwork}
        {#key playback.artworkKey}
          <img class="now-playing-backdrop-img" src={playerBackdropArtwork} alt="" />
        {/key}
      {:else}
        <div class="now-playing-backdrop-fallback"></div>
      {/if}
      <div class="np-particles-layer" class:paused={!playback.playing || motionReduced}>
        {#each NP_PARTICLES as p, i (i)}
          <span
            class="np-particle"
            style:left={`${p.x}%`}
            style:top={`${p.y}%`}
            style:width={`${p.size}px`}
            style:height={`${p.size}px`}
            style:--p-color={coverParticleColors[i % coverParticleColors.length]}
            style:--p-dx={`${p.dx}px`}
            style:--p-dy={`${p.dy}px`}
            style:animation-duration={`${p.dur}s`}
            style:animation-delay={`${p.delay}s`}
          ></span>
        {/each}
      </div>
    </div>
    <header class="now-playing-topbar">
      <div class="now-playing-topbar-left">
        <button
          type="button"
          class="icon-button-ghost"
          aria-label="Back"
          onclick={() => closeNowPlaying()}
        >
          <CaretDown size={22} weight="regular" />
        </button>
      </div>
      <h2 class="now-playing-topbar-title">
        <DotMatrixText value={formatTime(playback.positionMs)} height={18} color={themeMode === 'light' ? '#0F141F' : '#FFFFFF'} />
      </h2>
      <div class="now-playing-topbar-right">
        <button
          type="button"
          class="icon-button-ghost"
          class:active-icon={playback.sleepTimerActive}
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

    <section class="player-stage" aria-label="Playback controls">
      <div
        class="player-art-frame"
        class:idle={!playerArtwork}
        class:dragging={artDragging}
        role="region"
        aria-label="Current track artwork"
        bind:this={nowPlayingArtEl}
        style:transform={artDragX !== 0
          ? `translateX(${artDragX}px) scale(${(1 - Math.abs(artDragX) / 900).toFixed(4)})`
          : undefined}
        style:opacity={artDragX !== 0 ? Math.max(0.58, 1 - Math.abs(artDragX) / 220) : undefined}
        onpointerdown={onArtPointerDown}
        onpointermove={onArtPointerMove}
        onpointerup={onArtPointerUp}
        onpointercancel={onArtPointerCancel}
      >
        {#key artKey}
          <div
            class="player-art-stage"
            class:track-glide-next={!motionReduced && artTransition === 'next'}
            class:track-glide-prev={!motionReduced && artTransition === 'prev'}
            class:artwork-crossfade-in={!motionReduced && artTransition === 'fade'}
          >
            {#if playerArtwork}
              {#if previousPlayerArtwork && artTransition === 'fade'}
                <img class="player-art-crossfade-prev" src={previousPlayerArtwork} alt="" />
              {/if}
              <img
                class="player-art-image art-image"
                src={playerArtwork}
                alt={displayTrackTitle}
              />
            {:else}
              <BrandArtworkFallback
                variant="hero"
                seed={playback.trackId ?? playback.artworkKey ?? 'mote'}
                playing={playback.playing}
                active={nowPlayingOpen && !documentHidden}
                motionReduced={motionReduced}
              />
            {/if}
          </div>
        {/key}
        {#if coverLikeBurst}
          <span class="cover-like-burst" aria-hidden="true">
            <Heart size={36} weight={coverLikeBurst === 'like' ? 'fill' : 'regular'} />
          </span>
        {/if}
      </div>

      <div class="player-glass-deck">
        <div class="now-playing-meta-bar" bind:this={nowPlayingMetaEl}>
          <span aria-hidden="true"></span>
          {#key metaKey}
            <div
              class="player-meta"
              class:track-glide-next={!motionReduced && artTransition === 'next'}
              class:track-glide-prev={!motionReduced && artTransition === 'prev'}
            >
              <h1 dir="auto">{displayTrackTitle}</h1>
              <p dir="auto">{displayTrackArtist}</p>
            </div>
          {/key}
          {#if currentPlayingLibraryTrack}
            <button
              type="button"
              class="now-playing-fav-btn"
              class:is-favorite={currentPlayingLibraryTrack.favorite}
              disabled={favoritePendingSet.has(currentPlayingLibraryTrack.id)}
              aria-label={currentPlayingLibraryTrack.favorite ? 'Remove from favorites' : 'Add to favorites'}
              aria-pressed={currentPlayingLibraryTrack.favorite}
              onclick={() => currentPlayingLibraryTrack && favoriteSong(currentPlayingLibraryTrack)}
            >
              <Heart size={22} weight={currentPlayingLibraryTrack.favorite ? 'fill' : 'regular'} />
            </button>
          {:else}
            <span aria-hidden="true"></span>
          {/if}
        </div>

        <ProgressBar
          positionMs={playbackPositionMs}
          durationMs={playbackDurationMs}
          playing={isPlaybackPlaying}
          active={nowPlayingOpen && !documentHidden}
          disabled={!playback.hasTrack}
          motionReduced={motionReduced}
          onSeek={seekToMs}
        />

        <div class="player-controls">
          <button
            type="button"
            class="player-mode"
            aria-label="Shuffle"
            aria-pressed={playback.shuffleEnabled}
            disabled={shuffleBusy}
            onclick={toggleShuffle}
          >
            <Shuffle size={20} weight={playback.shuffleEnabled ? 'bold' : 'regular'} />
          </button>

          <button
            type="button"
            class="player-skip"
            aria-label="Previous track"
            disabled={!playback.hasPrevious}
            onclick={() => skipTrack(false)}
          >
            <SkipBack size={22} weight="fill" />
          </button>

          <button
            type="button"
            class="player-main-control"
            bind:this={nowPlayingPlayEl}
            aria-label={playback.playing ? 'Pause' : 'Play'}
            onclick={toggle}
          >
            <PlayPauseIcon playing={playback.playing} size={24} {motionReduced} />
          </button>

          <button
            type="button"
            class="player-skip"
            aria-label="Next track"
            disabled={!playback.hasNext}
            onclick={() => skipTrack(true)}
          >
            <SkipForward size={22} weight="fill" />
          </button>

          <button
            type="button"
            class="player-mode"
            aria-label="Repeat"
            aria-pressed={playback.repeatMode !== 'off'}
            disabled={repeatBusy}
            onclick={toggleRepeat}
          >
            {#if playback.repeatMode === 'one'}
              <RepeatOnce size={20} weight="bold" />
            {:else}
              <Repeat size={20} weight={playback.repeatMode !== 'off' ? 'bold' : 'regular'} />
            {/if}
          </button>
        </div>
      </div>
    </section>
  </div>
{/if}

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
          {#if !nowPlayingOpen}
            <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; void expandMiniPlayer(); }}>
              <span class="menu-list-left">
                <Play size={18} weight="regular" />
                <span>open now playing</span>
              </span>
            </button>
          {/if}
          {#if currentPlayingLibraryTrack}
            <button type="button" class="menu-list-item" onclick={() => { const t = currentPlayingLibraryTrack; menuSheetOpen = false; if (t) void favoriteSong(t); }}>
              <span class="menu-list-left">
                <Heart size={18} weight={currentPlayingLibraryTrack.favorite ? 'fill' : 'regular'} />
                <span>{currentPlayingLibraryTrack.favorite ? 'remove from favorites' : 'add to favorites'}</span>
              </span>
            </button>
            <button type="button" class="menu-list-item" onclick={() => { const t = currentPlayingLibraryTrack; if (t) openAddToPlaylist(t); }}>
              <span class="menu-list-left">
                <FolderPlus size={18} weight="regular" />
                <span>add to playlist</span>
              </span>
            </button>
          {/if}
          <button type="button" class="menu-list-item" onclick={openQueue}>
            <span class="menu-list-left">
              <Queue size={18} weight="regular" />
              <span>playback queue</span>
            </span>
            <span class="menu-list-value">{playback.queueCount}</span>
          </button>
          <button type="button" class="menu-list-item" onclick={() => void openTrackDetails(playback?.trackId ?? playback?.artworkKey ?? '')}>
            <span class="menu-list-left">
              <Info size={18} weight="regular" />
              <span>song details &amp; tags</span>
            </span>
          </button>
          <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; settingsReturnToNowPlaying = nowPlayingOpen; nowPlayingOpen = false; settings = true; settingsPage = 'playback'; }}>
            <span class="menu-list-left">
              <SlidersHorizontal size={18} weight="regular" />
              <span>equalizer</span>
            </span>
            <span class="menu-list-value">{audioLabEnabled ? 'active' : 'off'}</span>
          </button>
          <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; sleepTimerModalOpen = true; }}>
            <span class="menu-list-left">
              <Timer size={18} weight="regular" />
              <span>sleep timer</span>
            </span>
            <span class="menu-list-value">{playback.sleepTimerActive ? (playback.sleepTimerEndOfTrack ? 'end of track' : 'active') : 'off'}</span>
          </button>
        </div>
      {/if}

      <div class="menu-list">
        {#if nativeAudioAvailable}
          {#if !initialScanDone}
            <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; void scanMusic(); }}>
              <span class="menu-list-left">
                <Scan size={18} weight="regular" />
                <span>scan all music</span>
              </span>
            </button>
          {/if}
          <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; void scanFolderMusic(); }}>
            <span class="menu-list-left">
              <FolderOpen size={18} weight="regular" />
              <span>choose music folder</span>
            </span>
          </button>
        {/if}
        <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; void openAudio(); }}>
          <span class="menu-list-left">
            <MusicNote size={18} weight="regular" />
            <span>open audio file</span>
          </span>
        </button>
        <button type="button" class="menu-list-item" onclick={() => { toggleThemeMode(); }}>
          <span class="menu-list-left">
            {#if themeMode === 'light'}
              <Moon size={18} weight="regular" />
            {:else}
              <Sun size={18} weight="regular" />
            {/if}
            <span>appearance</span>
          </span>
          <span class="menu-list-value">{themeMode}</span>
        </button>
        <button type="button" class="menu-list-item" onclick={() => { menuSheetOpen = false; settingsReturnToNowPlaying = nowPlayingOpen; nowPlayingOpen = false; settings = true; settingsPage = null; }}>
          <span class="menu-list-left">
            <Gear size={18} weight="regular" />
            <span>settings &amp; equalizer</span>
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
            <button type="button" class="text-action" onclick={clearPlaybackQueue}>clear</button>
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
                  <small dir="auto">{sanitizeTagText(item.artist) || item.artist || 'unknown artist'}</small>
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
        <p class="inline-message">playback queue is empty.</p>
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
        <RadialTimerDial
          active={playback?.sleepTimerActive ?? false}
          endOfTrack={playback?.sleepTimerEndOfTrack ?? false}
          remainingMs={playback?.sleepTimerRemainingMs ?? 0}
          onApply={(mins, eot) => void applySleepTimer(mins, eot)}
          onCancel={() => void clearSleepTimer()}
        />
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
        <p class="inline-message">loading track info…</p>
      {:else if selectedTrackDetails && metadataEditorOpen}
        <form class="details-form" onsubmit={(e) => { e.preventDefault(); void saveMetadataEdit(); }}>
          <label class="details-field"><span>title</span><input type="text" bind:value={metadataDraft.title} /></label>
          <label class="details-field"><span>artist</span><input type="text" bind:value={metadataDraft.artist} /></label>
          <label class="details-field"><span>album</span><input type="text" bind:value={metadataDraft.album} /></label>
          <label class="details-field"><span>year</span><input type="text" inputmode="numeric" bind:value={metadataDraft.year} /></label>
          <label class="details-field"><span>track number</span><input type="text" inputmode="numeric" bind:value={metadataDraft.trackNumber} /></label>
          {#if metadataMessage}<p class="inline-message">{metadataMessage}</p>{/if}
          <div style="display:flex;gap:10px;margin-top:6px;">
            <button type="button" class="secondary-btn" style="flex:1;" onclick={() => metadataEditorOpen = false}>cancel</button>
            <button type="submit" class="primary-btn" style="flex:1;" disabled={metadataSaving}>save</button>
          </div>
        </form>
      {:else if selectedTrackDetails}
        <div class="details-grid">
          <div class="details-item"><span>title</span><strong dir="auto">{selectedTrackDetails.title}</strong></div>
          <div class="details-item"><span>artist</span><strong dir="auto">{selectedTrackDetails.artist || '—'}</strong></div>
          <div class="details-item"><span>album</span><strong dir="auto">{selectedTrackDetails.album || '—'}</strong></div>
          <div class="details-item"><span>duration</span><strong>{selectedTrackDetails.durationMs ? formatTime(selectedTrackDetails.durationMs) : '—'}</strong></div>
          <div class="details-item"><span>year</span><strong>{selectedTrackDetails.year ?? '—'}</strong></div>
          <div class="details-item"><span>source</span><strong>{selectedTrackDetails.sourceName || 'device'}</strong></div>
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
            delete from device
          </button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<!-- ADD TO PLAYLIST SHEET -->
{#if playlistPickerTrack || playlistPickerTrackIds.length}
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
          <input type="text" placeholder="create new playlist" bind:value={newPlaylistNameInPicker} />
          <button type="submit" class="primary-btn" disabled={playlistPickerBusy || !newPlaylistNameInPicker.trim()}>add</button>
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

<!-- SELECTION OVERFLOW SHEET -->
{#if selectionMenuOpen && selectionKind === 'songs'}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) selectionMenuOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="More selection actions"
      tabindex="-1"
      use:dialogFocus={() => selectionMenuOpen = false}
      use:sheetDismissGesture={() => selectionMenuOpen = false}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>{selectedIds.size} {selectedIds.size === 1 ? 'song' : 'songs'}</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => selectionMenuOpen = false}><X size={20} weight="regular" /></button>
      </div>
      <div class="menu-list">
        <button type="button" class="menu-list-item" disabled={selectionBusy} onclick={() => void handleSelectionFavorite(true)}>
          <span class="menu-list-left">
            <Heart size={18} weight="fill" />
            <span>add to favorites</span>
          </span>
        </button>
        <button type="button" class="menu-list-item" disabled={selectionBusy} onclick={() => void handleSelectionFavorite(false)}>
          <span class="menu-list-left">
            <Heart size={18} weight="regular" />
            <span>remove from favorites</span>
          </span>
        </button>
        <button type="button" class="menu-list-item" disabled={selectionBusy} onclick={() => { selectionMenuOpen = false; batchDeleteConfirmOpen = true; }}>
          <span class="menu-list-left" style="color: var(--mote-text-primary);">
            <Trash size={18} weight="regular" />
            <span>delete selected</span>
          </span>
        </button>
      </div>
    </div>
  </div>
{/if}

<!-- BATCH DELETE CONFIRMATION SHEET -->
{#if batchDeleteConfirmOpen && selectionKind !== null}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget && !selectionBusy) batchDeleteConfirmOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Delete selected items"
      tabindex="-1"
      use:dialogFocus={() => { if (!selectionBusy) batchDeleteConfirmOpen = false; }}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>delete {selectionKind === 'playlists' ? 'playlists' : 'tracks'}</h2>
      </div>
      <p class="inline-message" style="margin-top:0;">
        delete <strong>{selectedIds.size}</strong> selected {selectionKind === 'playlists' ? (selectedIds.size === 1 ? 'playlist' : 'playlists') : (selectedIds.size === 1 ? 'song' : 'songs')}?
      </p>
      <div style="display:flex;gap:10px;margin-top:16px;">
        <button type="button" class="secondary-btn" style="flex:1;" disabled={selectionBusy} onclick={() => batchDeleteConfirmOpen = false}>cancel</button>
        <button type="button" class="primary-btn" style="flex:1;" disabled={selectionBusy} onclick={() => void confirmBatchDelete()}>delete</button>
      </div>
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
        delete <strong dir="auto">{deleteTargetTrack.title}</strong>? {nativeAudioAvailable ? 'this permanently removes the file from your device storage.' : 'this removes it from this browser preview.'}
      </p>
      {#if deleteError}<p class="inline-message" role="alert">{deleteError}</p>{/if}
      <div style="display:flex;gap:10px;margin-top:16px;">
        <button type="button" class="secondary-btn" style="flex:1;" disabled={deleteBusy} onclick={() => deleteTargetTrack = null}>cancel</button>
        <button type="button" class="primary-btn" style="flex:1;" disabled={deleteBusy} onclick={confirmDeleteTrack}>delete</button>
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
        <button type="button" class="primary-btn" style="flex:1;" disabled={backupTransferBusy} onclick={copyBackup}>copy json</button>
        {#if backupShareAvailable}
          <button type="button" class="secondary-btn" style="flex:1;" disabled={backupTransferBusy} onclick={shareBackup}>share file</button>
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
      <textarea class="backup-modal-text" placeholder="or paste mote backup json here" bind:value={restoreText} oninput={reviewBackup}></textarea>
      {#if restoreMessage}<p class="inline-message">{restoreMessage}</p>{/if}
      <div style="display:flex;gap:10px;margin-top:12px;">
        <button type="button" class="secondary-btn" style="flex:1;" disabled={backupBusy} onclick={() => restoreOpen = false}>close</button>
        <button type="button" class="primary-btn" style="flex:1;" disabled={backupBusy || !restoreData || restoreCompleted} onclick={restoreBackup}>restore</button>
      </div>
    </div>
  </div>
{/if}

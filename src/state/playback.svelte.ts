import { tick } from 'svelte';
import {
  cancelSleepTimer,
  chooseAudio,
  clearQueue,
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
} from '../lib/audio';
import {
  extractArtworkAnalysis,
  getCurrentArtworkUrl,
  prepareArtworkImage,
  type ArtworkAnalysis,
} from '../lib/artwork';
import { readBrowserAudioMetadata, sanitizeTagText } from '../lib/browser-audio-metadata';
import {
  getTrackDetailsByUri,
  getUserPreference,
  playAlbum,
  playArtist,
  playLibraryQueue,
  playLibraryShuffled,
  playLibrarySorted,
  playSearchResults,
  recordListeningSession,
  setUserPreference,
  type LibraryTrack,
} from '../lib/library';
import { MOTION_DURATION } from '../lib/motion';
import { dialogs } from './dialogs.svelte';
import { library } from './library.svelte';
import { nav } from './navigation.svelte';
import { search } from './search.svelte';
import { theme } from './theme.svelte';
import type { CoverlessPalette } from './types';

export const COVERLESS_PALETTES: CoverlessPalette[] = [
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

export function getCoverlessPalette(seed: string): CoverlessPalette {
  let hash = 2166136261;
  for (let i = 0; i < seed.length; i++) {
    hash ^= seed.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  return COVERLESS_PALETTES[(hash >>> 0) % COVERLESS_PALETTES.length];
}

export const NP_PARTICLES = Array.from({ length: 6 }, (_, i) => ({
  x: ((i * 37 + 11) % 88) + 6,
  y: ((i * 53 + 7) % 64) + 8,
  size: 6 + (i % 3) * 4,
  dx: ((i % 2 === 0 ? 1 : -1) * (10 + (i % 3) * 6)),
  dy: -(12 + (i % 3) * 6),
  dur: 6.5 + (i % 3) * 1.4,
  delay: -((i * 1.3) % 6),
}));

type ListeningProgress = {
  id: string;
  trackId: number;
  uri: string;
  startedAt: number;
  durationMs: number;
  lastPositionMs: number;
  lastSampleAt: number;
  lastSavedAt: number;
};

class PlaybackStore {
  // Browser Preview Audio Engine
  browserAudioInput = $state<HTMLInputElement | null>(null);
  previewAudio: HTMLAudioElement | null = null;
  previewAudioUrls = new Map<number, string>();
  previewArtworkUrls = new Map<number, string>();
  previewFileKeys = new Set<string>();
  nextPreviewTrackId = 9_000_000_000_000;
  previewQueue = $state<LibraryTrack[]>([]);
  previewQueueIndex = -1;
  previewShuffleOrder: number[] = [];
  previewShuffleCursor = -1;
  previewRepeatMode: PlaybackState['repeatMode'] = 'off';
  previewShuffle = false;

  // Playback State
  playback = $state<PlaybackState | null>(null);
  playerArtwork = $state<string | null>(null);
  playerBackdropArtwork = $state<string | null>(null);
  previousPlayerArtwork = $state<string | null>(null);
  playerArtworkResolvedKey = $state('');
  private artworkCrossfadeTimer: number | null = null;
  playerError = $state('');
  queueNotice = $state('');
  private queueNoticeTimer: number | null = null;
  busy = $state(false);
  repeatBusy = $state(false);
  shuffleBusy = $state(false);
  private refreshPending: Promise<void> | null = null;

  // Shared-Element Transition Refs (Mini Player -> Full Now Playing Screen)
  nowPlayingArtEl = $state<HTMLElement | null>(null);
  nowPlayingMetaEl = $state<HTMLElement | null>(null);
  nowPlayingPlayEl = $state<HTMLElement | null>(null);

  coverParticleColors = $state<string[]>(COVERLESS_PALETTES[0].particles);
  coverAccentStops = $state<[string, string, string]>(COVERLESS_PALETTES[0].stops);
  readonly paletteCache = new Map<string, ArtworkAnalysis>();

  // Artwork swipe / double-tap
  private artSwipeStartX = 0;
  private artSwipeStartY = 0;
  private artSwiping = false;
  artDragging = $state(false);
  artDragX = $state(0);
  pendingSlideDir: 'next' | 'prev' | null = null;
  private pendingSlideAt = 0;
  artTransition = $state<'next' | 'prev' | 'fade' | 'none'>('none');
  private artLastTapAt = 0;
  private artLastTapX = 0;
  private artLastTapY = 0;
  coverLikeBurst = $state<'like' | 'unlike' | null>(null);
  private coverLikeBurstTimer: number | null = null;

  // Listening session logger
  private listeningProgress: ListeningProgress | null = null;
  private listeningSessionLookupUri = '';
  private listeningSessionLookupRevision = 0;
  private listeningSessionWriteChain = Promise.resolve();

  // Queue Sheet State
  queueOpen = $state(false);
  queueDialog = $state<HTMLDivElement>();
  queuePage = $state<QueuePage | null>(null);
  queueItems = $state<QueueItem[]>([]);
  queueBusy = $state(false);
  queueSelecting = $state(false);
  queueError = $state('');
  queueOrderAnnouncement = $state('');
  private queueSequence = 0;

  // Sleep Timer & Equalizer
  sleepTimerModalOpen = $state(false);
  audioLabEnabled = $state(false);
  audioLabBands = $state<number[]>([0, 0, 0, 0, 0]);
  audioLabBusy = $state(false);
  audioLabMessage = $state('');
  private activeEqFaderIndex: number | null = null;

  // Granular playback primitives so positionMs ticks never re-evaluate SongRows or track lookups
  activeTrackId = $derived.by<number | null>(() => {
    const p = this.playback;
    if (!p?.hasTrack) return null;
    if (typeof p.trackId === 'number' && p.trackId > 0) return p.trackId;
    if (p.artworkKey.startsWith('browser-preview://')) {
      const pid = Number(p.artworkKey.slice('browser-preview://'.length));
      return Number.isFinite(pid) ? pid : null;
    }
    return null;
  });
  isPlaybackPlaying = $derived(Boolean(this.playback?.hasTrack && this.playback.playing));
  playbackPositionMs = $derived(this.playback?.positionMs ?? 0);
  playbackDurationMs = $derived(this.playback?.durationMs ?? 0);

  displayTrackTitle = $derived.by(() => {
    if (!this.playback?.hasTrack) return this.greetingLabel();
    return sanitizeTagText(this.playback.title) || this.playback.title || 'Selected audio';
  });

  displayTrackArtist = $derived.by(() => {
    if (!this.playback?.hasTrack) return 'sound, without noise.';
    return sanitizeTagText(this.playback.artist) || this.playback.artist || 'Unknown artist';
  });

  currentPlayingLibraryTrack = $derived.by(() => {
    const tid = this.activeTrackId;
    if (tid === null) return null;
    return library.songs.find(t => t.id === tid)
      ?? library.recentlyPlayed.find(t => t.id === tid)
      ?? library.collectionTracks.find(t => t.id === tid)
      ?? null;
  });

  continueListeningTrack = $derived.by(() => {
    return this.currentPlayingLibraryTrack ?? library.recentlyPlayed[0] ?? library.songs[0] ?? null;
  });

  homeRecentTracks = $derived.by(() => {
    const featuredId = this.continueListeningTrack?.id ?? null;
    const seen = new Set<number>();
    if (featuredId !== null) seen.add(featuredId);
    const list: LibraryTrack[] = [];
    for (const track of [...library.recentlyPlayed, ...library.songs]) {
      if (!seen.has(track.id)) {
        seen.add(track.id);
        list.push(track);
        if (list.length >= 3) break;
      }
    }
    return list;
  });

  homeRecentAlbums = $derived.by(() => {
    if (!library.albums.length) return [];
    const shownTrackIds = new Set<number>();
    if (this.continueListeningTrack) shownTrackIds.add(this.continueListeningTrack.id);
    for (const t of this.homeRecentTracks) shownTrackIds.add(t.id);
    return library.albums.filter(a => a.coverTrackId === null || !shownTrackIds.has(a.coverTrackId)).slice(0, 8);
  });

  currentArtworkIdentity = $derived.by(() => {
    if (!this.playback?.hasTrack || !this.playback.artworkKey) return null;
    return {
      trackId: this.playback.trackId ?? null,
      artworkKey: this.playback.artworkKey,
    };
  });

  private greetingLabel() {
    const h = new Date().getHours();
    if (h >= 5 && h < 12) return 'good morning';
    if (h >= 12 && h < 17) return 'good afternoon';
    return 'good evening';
  }

  showQueueNotice = (msg: string) => {
    this.queueNotice = msg;
    if (this.queueNoticeTimer !== null) window.clearTimeout(this.queueNoticeTimer);
    this.queueNoticeTimer = window.setTimeout(() => {
      this.queueNotice = '';
      this.queueNoticeTimer = null;
    }, 3200);
  };

  runAutoCloseNowPlayingEffect = () => {
    if (nav.nowPlayingOpen && !this.playback?.hasTrack) {
      nav.nowPlayingOpen = false;
    }
  };

  runArtworkResolutionEffect = () => {
    const identity = this.currentArtworkIdentity;
    const key = identity?.artworkKey ?? '';
    const trackId = identity?.trackId ?? null;
    const seed = String(trackId ?? key ?? 'mote');
    const fallback = getCoverlessPalette(seed);

    const commitArtwork = (
      nextArt: string | null,
      resolvedKey: string,
      analysis: ArtworkAnalysis = { ...fallback, backdrop: null },
    ) => {
      const currentArt = this.playerArtwork;
      if (this.artworkCrossfadeTimer !== null) {
        window.clearTimeout(this.artworkCrossfadeTimer);
        this.artworkCrossfadeTimer = null;
      }
      if (resolvedKey && resolvedKey !== this.playerArtworkResolvedKey) {
        if (this.pendingSlideDir && performance.now() - this.pendingSlideAt < 1500) {
          this.artTransition = this.pendingSlideDir;
        } else {
          this.artTransition = 'fade';
        }
        this.pendingSlideDir = null;
      }
      if (currentArt && nextArt && currentArt !== nextArt && !theme.motionReduced && !theme.documentHidden && this.artTransition === 'fade') {
        this.previousPlayerArtwork = currentArt;
        this.artworkCrossfadeTimer = window.setTimeout(() => {
          this.previousPlayerArtwork = null;
          this.artworkCrossfadeTimer = null;
        }, MOTION_DURATION.artwork);
      } else {
        this.previousPlayerArtwork = null;
      }
      this.coverParticleColors = analysis.particles;
      this.coverAccentStops = analysis.stops;
      this.playerBackdropArtwork = analysis.backdrop;
      this.playerArtwork = nextArt;
      this.playerArtworkResolvedKey = resolvedKey;
    };

    if (!key) {
      commitArtwork(null, '', { ...fallback, backdrop: null });
      return;
    }

    const sourceUrl = key.startsWith('browser-preview://')
      ? (library.songs.find(t => t.id === Number(key.slice('browser-preview://'.length)))?.previewArtwork ?? null)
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
        let analysis = this.paletteCache.get(key);
        if (analysis) {
          this.paletteCache.delete(key);
          this.paletteCache.set(key, analysis);
        } else {
          analysis = extractArtworkAnalysis(prepared.image, fallback);
          this.paletteCache.set(key, analysis);
          while (this.paletteCache.size > 32) {
            const oldest = this.paletteCache.keys().next().value;
            if (oldest !== undefined) this.paletteCache.delete(oldest);
            else break;
          }
        }
        commitArtwork(prepared.src, key, analysis);
      })
      .catch(() => {
        if (!cancelled) commitArtwork(null, key, { ...fallback, backdrop: null });
      });
    return () => { cancelled = true; };
  };

  triggerCoverDoubleTapLike = () => {
    const track = this.currentPlayingLibraryTrack;
    if (!track) return;
    const willBeFavorite = !track.favorite;
    theme.triggerHaptic(16);
    void library.favoriteSong(track);
    this.coverLikeBurst = willBeFavorite ? 'like' : 'unlike';
    if (this.coverLikeBurstTimer !== null) window.clearTimeout(this.coverLikeBurstTimer);
    this.coverLikeBurstTimer = window.setTimeout(() => {
      this.coverLikeBurst = null;
      this.coverLikeBurstTimer = null;
    }, 620);
  };

  onArtPointerDown = (e: PointerEvent) => {
    if (!this.playback?.hasTrack || !e.isPrimary) return;
    this.artSwipeStartX = e.clientX;
    this.artSwipeStartY = e.clientY;
    this.artSwiping = true;
    this.artDragging = false;
    this.artDragX = 0;
  };

  onArtPointerMove = (e: PointerEvent) => {
    if (!this.artSwiping || !e.isPrimary) return;
    const dx = e.clientX - this.artSwipeStartX;
    const dy = e.clientY - this.artSwipeStartY;
    if (!this.artDragging) {
      if (Math.abs(dx) < 8) return;
      if (Math.abs(dy) > Math.abs(dx) * 1.15) {
        this.artSwiping = false;
        return;
      }
      this.artDragging = true;
      try { this.nowPlayingArtEl?.setPointerCapture(e.pointerId); } catch {}
    }
    if (!theme.motionReduced) {
      this.artDragX = Math.max(-96, Math.min(96, dx * 0.65));
    }
  };

  onArtPointerUp = (e: PointerEvent) => {
    if (!this.artSwiping) return;
    if (this.nowPlayingArtEl?.hasPointerCapture(e.pointerId)) {
      try { this.nowPlayingArtEl.releasePointerCapture(e.pointerId); } catch {}
    }
    this.artSwiping = false;
    this.artDragging = false;
    const dx = e.clientX - this.artSwipeStartX;
    const dy = e.clientY - this.artSwipeStartY;
    if (Math.abs(dx) < 16 && Math.abs(dy) < 16) {
      this.artDragX = 0;
      const now = performance.now();
      if (now - this.artLastTapAt <= 320 && Math.hypot(e.clientX - this.artLastTapX, e.clientY - this.artLastTapY) <= 44) {
        this.artLastTapAt = 0;
        this.triggerCoverDoubleTapLike();
      } else {
        this.artLastTapAt = now;
        this.artLastTapX = e.clientX;
        this.artLastTapY = e.clientY;
      }
      return;
    }
    this.artLastTapAt = 0;
    if (Math.abs(dx) < 48 || Math.abs(dx) <= Math.abs(dy) * 1.4) {
      this.artDragX = 0;
      return;
    }
    const rtl = typeof document !== 'undefined' && getComputedStyle(document.documentElement).direction === 'rtl';
    const goNext = rtl ? dx > 0 : dx < 0;
    this.artDragX = 0;
    void this.skipTrack(goNext);
  };

  onArtPointerCancel = (e?: PointerEvent) => {
    if (e && this.nowPlayingArtEl?.hasPointerCapture(e.pointerId)) {
      try { this.nowPlayingArtEl.releasePointerCapture(e.pointerId); } catch {}
    }
    this.artSwiping = false;
    this.artDragging = false;
    this.artDragX = 0;
  };

  private createListeningSessionId() {
    if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') return crypto.randomUUID();
    return `mote-${Date.now()}-${Math.random().toString(36).slice(2, 12)}`;
  }

  private persistListeningSession(progress: ListeningProgress, completed = false, skipped = false) {
    if (progress.durationMs <= 0) return Promise.resolve();
    const snapshot = { ...progress };
    if (this.listeningProgress?.id === progress.id) this.listeningProgress.lastSavedAt = Date.now();
    this.listeningSessionWriteChain = this.listeningSessionWriteChain.catch(() => {}).then(async () => {
      const started = new Date(snapshot.startedAt);
      await recordListeningSession(snapshot.id, snapshot.trackId, snapshot.startedAt, Math.round(snapshot.durationMs), completed, skipped, started.getHours(), `tab:${nav.tab}`);
    }).catch(() => {});
    return this.listeningSessionWriteChain;
  }

  private async startListeningSession(uri: string, snapshot: PlaybackState) {
    if (this.listeningSessionLookupUri === uri) return;
    this.listeningSessionLookupUri = uri;
    const revision = ++this.listeningSessionLookupRevision;
    try {
      const details = await getTrackDetailsByUri(uri);
      if (revision !== this.listeningSessionLookupRevision || this.playback?.artworkKey !== uri || !this.playback.playing || !details?.available) return;
      const now = Date.now();
      this.listeningProgress = {
        id: this.createListeningSessionId(),
        trackId: details.id,
        uri,
        startedAt: now,
        durationMs: 0,
        lastPositionMs: snapshot.positionMs,
        lastSampleAt: now,
        lastSavedAt: 0,
      };
    } catch {} finally {
      if (revision === this.listeningSessionLookupRevision) this.listeningSessionLookupUri = '';
    }
  }

  private addListeningDelta(progress: ListeningProgress, positionMs: number, wasPlaying: boolean, now: number) {
    const elapsed = Math.max(0, now - progress.lastSampleAt);
    const delta = positionMs - progress.lastPositionMs;
    if (wasPlaying && delta > 0 && delta <= elapsed * 1.75 + 1000) progress.durationMs += delta;
    progress.lastPositionMs = positionMs;
    progress.lastSampleAt = now;
  }

  private async updateListeningSession(previous: PlaybackState | null, current: PlaybackState) {
    const now = Date.now();
    const currentUri = current.hasTrack ? current.artworkKey : '';
    const previousUri = previous?.hasTrack ? previous.artworkKey : '';
    const progress = this.listeningProgress;
    if (progress && currentUri === progress.uri) {
      this.addListeningDelta(progress, current.positionMs, !!previous?.playing && previousUri === currentUri, now);
      if (current.playing && (progress.lastSavedAt === 0 || now - progress.lastSavedAt >= 15000)) void this.persistListeningSession(progress);
      else if (previous?.playing && !current.playing) void this.persistListeningSession(progress);
      return;
    }
    if (progress) {
      const gapMs = now - progress.lastSampleAt;
      if (gapMs > 8000) {
        this.listeningProgress = null;
      } else {
        if (previousUri === progress.uri) this.addListeningDelta(progress, previous?.positionMs ?? progress.lastPositionMs, !!previous?.playing, now);
        const duration = previousUri === progress.uri ? previous?.durationMs ?? 0 : 0;
        const completed = duration > 0 && (progress.lastPositionMs >= duration - 1500 || progress.durationMs >= duration * 0.9);
        const skipped = !!currentUri && !completed && duration > 0;
        void this.persistListeningSession(progress, completed, skipped);
        this.listeningProgress = null;
      }
    }
    if (current.playing && currentUri) void this.startListeningSession(currentUri, current);
  }

  applyPlaybackSnapshot = (next: PlaybackState | null) => {
    this.playback = next;
  };

  refreshPlayback = async (afterAction = false): Promise<void> => {
    if (!nativeAudioAvailable || theme.documentHidden) return;
    if (this.refreshPending) {
      await this.refreshPending;
      if (!afterAction || theme.documentHidden) return;
    }
    const request = (async () => {
      try {
        const previous = this.playback;
        const current = await getPlaybackState();
        this.applyPlaybackSnapshot(current);
        void this.updateListeningSession(previous, current);
        if (current.error) this.playerError = current.error;
        if (this.queueOpen && !current.hasTrack) this.closeQueue();
        if (this.queueOpen && (previous?.queueRevision !== current.queueRevision || previous?.queueIndex !== current.queueIndex || previous?.queueCount !== current.queueCount)) {
          void this.loadQueue();
        }
      } catch (error) {
        this.playerError = String(error);
      }
    })();
    this.refreshPending = request;
    try { await request; } finally {
      if (this.refreshPending === request) this.refreshPending = null;
    }
  };

  isCurrentTrack = (song: LibraryTrack) => {
    if (!this.playback?.hasTrack) return false;
    if (typeof this.playback.trackId === 'number' && this.playback.trackId === song.id) return true;
    return this.playback.artworkKey === `browser-preview://${song.id}`;
  };

  playSong = async (id: number, sourceList: readonly LibraryTrack[] = library.displayedSongs) => {
    theme.triggerHaptic(10);
    if (!nativeAudioAvailable) {
      await this.playBrowserPreviewTrack(id, sourceList);
      return;
    }
    try {
      if (nav.tab === 'Library' && nav.libraryCategory === 'Songs' && !library.selectedAlbum && !library.selectedArtist) {
        await playLibrarySorted(library.sort, library.songsFilterFavorites, id);
      } else {
        await playLibraryQueue(sourceList.map(t => t.id), Math.max(0, sourceList.findIndex(t => t.id === id)));
      }
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  shuffleAllSongs = async () => {
    theme.triggerHaptic(12);
    if (!nativeAudioAvailable) {
      if (!library.songs.length) return;
      this.previewShuffle = true;
      await this.playBrowserPreviewTrack(library.songs[Math.floor(Math.random() * library.songs.length)].id, library.songs);
      return;
    }
    try {
      await playLibraryShuffled();
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  playCollectionTrack = async (trackId: number) => {
    try {
      if (library.selectedAlbum) await playAlbum(library.selectedAlbum.title, library.selectedAlbum.artist ?? null, trackId);
      else if (library.selectedArtist) await playArtist(library.selectedArtist.name, trackId);
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  playCollectionShuffled = async () => {
    if (!library.collectionTracks.length) return;
    try {
      const startId = library.collectionTracks[Math.floor(Math.random() * library.collectionTracks.length)].id;
      if (library.selectedAlbum) await playAlbum(library.selectedAlbum.title, library.selectedAlbum.artist ?? null, startId);
      else if (library.selectedArtist) await playArtist(library.selectedArtist.name, startId);
      await setShuffle(true);
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  playSearchTrack = async (id: number) => {
    if (!nativeAudioAvailable) {
      await this.playBrowserPreviewTrack(id, search.searchResults);
      return;
    }
    try {
      await playSearchResults(search.query.trim(), id);
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  openAudio = async () => {
    if (this.busy) return;
    if (!nativeAudioAvailable) {
      this.browserAudioInput?.click();
      return;
    }
    this.busy = true;
    this.playerError = '';
    try {
      await chooseAudio();
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    } finally {
      this.busy = false;
    }
  };

  toggle = async () => {
    theme.triggerHaptic(12);
    if (!nativeAudioAvailable) {
      if (!this.previewAudio || !this.playback?.hasTrack) {
        void this.openAudio();
        return;
      }
      try {
        if (this.previewAudio.paused) {
          await this.previewAudio.play();
        } else {
          this.previewAudio.pause();
        }
        this.syncBrowserPreviewPlayback();
      } catch (error) {
        this.playerError = String(error);
      }
      return;
    }
    try {
      await togglePlayback();
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  skipTrack = async (next: boolean) => {
    theme.triggerHaptic(10);
    if (!theme.motionReduced) {
      this.pendingSlideDir = next ? 'next' : 'prev';
      this.pendingSlideAt = performance.now();
    } else {
      this.pendingSlideDir = null;
    }
    if (!nativeAudioAvailable) {
      if (!this.previewAudio || this.previewQueueIndex < 0 || !this.previewQueue.length) return;
      if (next && this.previewRepeatMode === 'one') {
        this.previewAudio.currentTime = 0;
        this.syncBrowserPreviewPlayback();
        return;
      }
      if (!next && this.previewAudio.currentTime > 3) {
        this.previewAudio.currentTime = 0;
        this.syncBrowserPreviewPlayback();
        return;
      }
      let nextIdx: number;
      if (this.previewShuffle) {
        if (this.previewShuffleCursor < 0) this.resetPreviewOrder(this.previewQueueIndex);
        if (next) {
          if (this.previewShuffleCursor >= this.previewShuffleOrder.length - 1) this.resetPreviewOrder(this.previewQueueIndex);
          this.previewShuffleCursor = Math.min(this.previewShuffleOrder.length - 1, this.previewShuffleCursor + 1);
        } else {
          this.previewShuffleCursor = Math.max(0, this.previewShuffleCursor - 1);
        }
        nextIdx = this.previewShuffleOrder[this.previewShuffleCursor];
      } else {
        nextIdx = this.previewQueueIndex + (next ? 1 : -1);
        if (next && nextIdx >= this.previewQueue.length) nextIdx = this.previewRepeatMode === 'all' ? 0 : -1;
        if (!next && nextIdx < 0) nextIdx = this.previewRepeatMode === 'all' ? this.previewQueue.length - 1 : -1;
      }
      if (nextIdx >= 0 && nextIdx < this.previewQueue.length) await this.startBrowserPreviewQueueIndex(nextIdx);
      return;
    }
    try {
      if (next) await skipNext();
      else await skipPrevious();
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  toggleRepeat = async () => {
    if (!this.playback || this.repeatBusy) return;
    this.repeatBusy = true;
    const nextMode: PlaybackState['repeatMode'] =
      this.playback.repeatMode === 'off' ? 'all' : this.playback.repeatMode === 'all' ? 'one' : 'off';
    if (!nativeAudioAvailable) {
      this.previewRepeatMode = nextMode;
      this.syncBrowserPreviewPlayback();
      this.repeatBusy = false;
      return;
    }
    try {
      await setRepeatMode(nextMode);
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    } finally {
      this.repeatBusy = false;
    }
  };

  toggleShuffle = async () => {
    if (!this.playback || this.shuffleBusy) return;
    this.shuffleBusy = true;
    if (!nativeAudioAvailable) {
      this.previewShuffle = !this.previewShuffle;
      if (this.previewQueueIndex >= 0) this.resetPreviewOrder(this.previewQueueIndex);
      this.syncBrowserPreviewPlayback();
      this.shuffleBusy = false;
      return;
    }
    try {
      await setShuffle(!this.playback.shuffleEnabled);
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    } finally {
      this.shuffleBusy = false;
    }
  };

  seekToMs = async (positionMs: number) => {
    if (!nativeAudioAvailable) {
      if (!this.previewAudio || !Number.isFinite(positionMs)) return;
      this.previewAudio.currentTime = Math.max(0, positionMs / 1000);
      this.syncBrowserPreviewPlayback();
      return;
    }
    try {
      await seekPlayback(positionMs);
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  // Queue Sheet Actions
  loadQueue = async () => {
    if (!nativeAudioAvailable) {
      this.queueItems = this.previewQueue.map((t, index) => ({ index, title: t.title, artist: t.artist || 'Unknown artist' }));
      this.queuePage = { items: this.queueItems, count: this.queueItems.length, currentIndex: this.previewQueueIndex, revision: 1 };
      return;
    }
    const seq = ++this.queueSequence;
    this.queueBusy = true;
    this.queueError = '';
    try {
      const page = await getQueuePage(0, null);
      if (seq !== this.queueSequence) return;
      this.queuePage = page;
      this.queueItems = page.items;
    } catch (error) {
      if (seq === this.queueSequence) this.queueError = String(error);
    } finally {
      if (seq === this.queueSequence) this.queueBusy = false;
    }
  };

  openQueue = async () => {
    dialogs.menuSheetOpen = false;
    this.queueOpen = true;
    void this.loadQueue();
    await tick();
    this.queueDialog?.focus();
  };

  closeQueue = () => {
    this.queueOpen = false;
    this.queueSequence++;
    this.queueBusy = false;
  };

  playQueueItem = async (item: QueueItem) => {
    if (!nativeAudioAvailable) {
      await this.startBrowserPreviewQueueIndex(item.index);
      return;
    }
    if (!this.queuePage || this.queueBusy || this.queueSelecting) return;
    this.queueSelecting = true;
    try {
      await selectQueueItem(item.index, this.queuePage.revision);
      await this.refreshPlayback(true);
      await this.loadQueue();
    } catch (error) {
      this.queueError = String(error);
    } finally {
      this.queueSelecting = false;
    }
  };

  editQueueItem = async (item: QueueItem, action: 'up' | 'down' | 'remove') => {
    if (!nativeAudioAvailable || !this.queuePage || this.queueBusy || this.queueSelecting) return;
    this.queueSelecting = true;
    try {
      if (action === 'remove') await removeQueueItem(item.index, this.queuePage.revision);
      else await moveQueueItem(item.index, this.queuePage.revision, action === 'down');
      await this.refreshPlayback(true);
      await this.loadQueue();
    } catch (error) {
      this.queueError = String(error);
    } finally {
      this.queueSelecting = false;
    }
  };

  moveQueueItemBy = async (index: number, steps: number) => {
    if (!nativeAudioAvailable || !this.queuePage || this.queueBusy || this.queueSelecting || !this.queueOpen) return;
    const dir = Math.sign(steps);
    const maxMoves = dir > 0 ? this.queueItems.length - 1 - index : index;
    const count = Math.min(20, Math.abs(Math.trunc(steps)), Math.max(0, maxMoves));
    if (!dir || !count) return;
    this.queueSelecting = true;
    let cur = index;
    try {
      for (let i = 0; i < count && this.queueOpen; i++) {
        const latest = await getQueuePage(0, null);
        if (cur < 0 || cur >= latest.count || (dir > 0 && cur >= latest.count - 1)) break;
        await moveQueueItem(cur, latest.revision, dir > 0);
        cur += dir;
      }
      await this.refreshPlayback(true);
      await this.loadQueue();
      this.queueOrderAnnouncement = 'Queue order updated.';
    } catch (error) {
      this.queueError = String(error);
    } finally {
      this.queueSelecting = false;
    }
  };

  clearPlaybackQueue = async () => {
    if (!nativeAudioAvailable || !this.queuePage || !window.confirm('Clear playback queue?')) return;
    try {
      await clearQueue(this.queuePage.revision);
      await this.refreshPlayback(true);
      this.closeQueue();
    } catch (error) {
      this.queueError = String(error);
    }
  };

  // Sleep Timer & Equalizer
  applySleepTimer = async (minutes: number | null, endOfTrack = false) => {
    if (!nativeAudioAvailable) return;
    try {
      await setSleepTimer(minutes, endOfTrack);
      this.sleepTimerModalOpen = false;
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  clearSleepTimer = async () => {
    if (!nativeAudioAvailable) return;
    try {
      await cancelSleepTimer();
      this.sleepTimerModalOpen = false;
      await this.refreshPlayback(true);
    } catch (error) {
      this.playerError = String(error);
    }
  };

  loadAudioLabPreference = async () => {
    try {
      const raw = await getUserPreference('audio-lab-eq');
      if (!raw) return;
      const val = JSON.parse(raw) as { enabled?: boolean; bandsDb?: number[] };
      if (typeof val.enabled === 'boolean' && Array.isArray(val.bandsDb) && val.bandsDb.length === 5) {
        this.audioLabEnabled = val.enabled;
        this.audioLabBands = val.bandsDb;
        await setAudioEqualizer(this.audioLabEnabled, this.audioLabBands).catch(() => {});
      }
    } catch {}
  };

  saveAudioLab = async () => {
    if (this.audioLabBusy || !nativeAudioAvailable) return;
    this.audioLabBusy = true;
    this.audioLabMessage = '';
    try {
      await setAudioEqualizer(this.audioLabEnabled, this.audioLabBands);
      await setUserPreference('audio-lab-eq', JSON.stringify({ enabled: this.audioLabEnabled, bandsDb: this.audioLabBands }));
      this.audioLabMessage = this.audioLabEnabled ? 'equalizer active.' : 'equalizer off.';
    } catch (error) {
      this.audioLabMessage = String(error);
    } finally {
      this.audioLabBusy = false;
    }
  };

  private updateEqFaderFromPointer(index: number, trackEl: HTMLElement, clientY: number) {
    const rect = trackEl.getBoundingClientRect();
    if (rect.height <= 0) return;
    const ratio = 1 - Math.max(0, Math.min(1, (clientY - rect.top) / rect.height));
    const rawDb = -12 + ratio * 24;
    const snapped = Math.round(rawDb * 2) / 2;
    const clamped = Math.max(-12, Math.min(12, snapped));
    this.audioLabBands = this.audioLabBands.map((v, i) => (i === index ? clamped : v));
  }

  onEqFaderDown = (index: number, e: PointerEvent) => {
    if (!nativeAudioAvailable || !this.audioLabEnabled) return;
    const trackEl = e.currentTarget as HTMLElement;
    this.activeEqFaderIndex = index;
    trackEl.setPointerCapture?.(e.pointerId);
    this.updateEqFaderFromPointer(index, trackEl, e.clientY);
  };

  onEqFaderMove = (index: number, e: PointerEvent) => {
    if (this.activeEqFaderIndex !== index) return;
    this.updateEqFaderFromPointer(index, e.currentTarget as HTMLElement, e.clientY);
  };

  onEqFaderUp = (index: number, e: PointerEvent) => {
    if (this.activeEqFaderIndex !== index) return;
    this.activeEqFaderIndex = null;
    (e.currentTarget as HTMLElement).releasePointerCapture?.(e.pointerId);
    theme.triggerHaptic(6);
    void this.saveAudioLab();
  };

  resetEqBand = (index: number) => {
    if (!nativeAudioAvailable || !this.audioLabEnabled) return;
    this.audioLabBands = this.audioLabBands.map((v, i) => (i === index ? 0 : v));
    theme.triggerHaptic(8);
    void this.saveAudioLab();
  };

  // Browser Preview Helpers
  resetPreviewOrder(currentIndex: number) {
    const indices = this.previewQueue.map((_, i) => i).filter(i => i !== currentIndex);
    for (let i = indices.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [indices[i], indices[j]] = [indices[j], indices[i]];
    }
    this.previewShuffleOrder = currentIndex >= 0 ? [currentIndex, ...indices] : indices;
    this.previewShuffleCursor = currentIndex >= 0 ? 0 : -1;
  }

  browserPreviewSnapshot(): PlaybackState | null {
    const current = this.previewQueue[this.previewQueueIndex];
    if (!current) return null;
    const durationMs = this.previewAudio && Number.isFinite(this.previewAudio.duration)
      ? Math.round(this.previewAudio.duration * 1000)
      : current.durationMs ?? 0;
    const hasNext = this.previewRepeatMode === 'all' || this.previewRepeatMode === 'one' || (this.previewQueueIndex < this.previewQueue.length - 1);
    const hasPrevious = this.previewRepeatMode === 'all' || this.previewQueueIndex > 0 || (this.previewAudio?.currentTime ?? 0) > 3;
    return {
      hasTrack: true,
      trackId: current.id,
      artworkKey: `browser-preview://${current.id}`,
      queueRevision: 1,
      queueUpdating: false,
      queueCount: this.previewQueue.length,
      queueIndex: this.previewQueueIndex,
      title: current.title,
      artist: current.artist || 'On this computer',
      playing: !!this.previewAudio && !this.previewAudio.paused && !this.previewAudio.ended,
      repeatMode: this.previewRepeatMode,
      shuffleEnabled: this.previewShuffle,
      hasNext,
      hasPrevious,
      positionMs: Math.max(0, Math.round((this.previewAudio?.currentTime ?? 0) * 1000)),
      durationMs,
      error: null,
    };
  }

  syncBrowserPreviewPlayback = () => {
    if (nativeAudioAvailable || this.previewQueueIndex < 0) return;
    this.applyPlaybackSnapshot(this.browserPreviewSnapshot());
  };

  handleBrowserPreviewEnded = () => {
    if (this.previewRepeatMode === 'one' && this.previewAudio) {
      this.previewAudio.currentTime = 0;
      void this.previewAudio.play().catch(() => {});
      return;
    }
    if (this.browserPreviewSnapshot()?.hasNext) void this.skipTrack(true);
    else this.syncBrowserPreviewPlayback();
  };

  private readBrowserAudioDuration(url: string): Promise<number> {
    return new Promise(resolve => {
      const probe = document.createElement('audio');
      probe.preload = 'metadata';
      const done = (v: number) => { probe.removeAttribute('src'); probe.load(); resolve(v); };
      probe.addEventListener('loadedmetadata', () => done(Number.isFinite(probe.duration) ? Math.round(probe.duration * 1000) : 0), { once: true });
      probe.addEventListener('error', () => done(0), { once: true });
      probe.src = url;
    });
  }

  importBrowserAudio = async (event: Event) => {
    const input = event.currentTarget as HTMLInputElement;
    const files = Array.from(input.files ?? []);
    input.value = '';
    if (nativeAudioAvailable || !files.length) return;
    library.scanning = true;
    const supported = files.filter(f => f.type.startsWith('audio/') || /\.(mp3|m4a|aac|wav|ogg|opus|flac|webm)$/i.test(f.name));
    const additions: LibraryTrack[] = [];
    for (const file of supported) {
      const key = `${file.name}:${file.size}:${file.lastModified}`;
      if (this.previewFileKeys.has(key)) continue;
      this.previewFileKeys.add(key);
      const url = URL.createObjectURL(file);
      const [durationMs, meta] = await Promise.all([
        this.readBrowserAudioDuration(url),
        readBrowserAudioMetadata(file).catch(() => ({ title: undefined, artist: undefined, album: undefined, artwork: undefined })),
      ]);
      const id = this.nextPreviewTrackId++;
      this.previewAudioUrls.set(id, url);
      const art = meta.artwork ? URL.createObjectURL(meta.artwork) : undefined;
      if (art) this.previewArtworkUrls.set(id, art);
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
      library.songs = [...library.songs, ...additions];
      library.libraryInitialized = true;
      if (!this.playback?.hasTrack) {
        await this.playBrowserPreviewTrack(additions[0].id, library.songs);
      }
      this.showQueueNotice(`Added ${additions.length} ${additions.length === 1 ? 'song' : 'songs'}.`);
    }
    library.scanning = false;
  };

  playBrowserPreviewTrack = async (id: number, sourceList: readonly LibraryTrack[] = library.songs) => {
    const queue = sourceList.filter(t => this.previewAudioUrls.has(t.id));
    const idx = queue.findIndex(t => t.id === id);
    if (idx < 0 || !this.previewAudio) return;
    this.previewQueue = queue;
    this.previewQueueIndex = idx;
    this.resetPreviewOrder(idx);
    await this.startBrowserPreviewQueueIndex(idx);
    const chosen = queue[idx];
    if (chosen) {
      library.recentlyPlayed = [chosen, ...library.recentlyPlayed.filter(t => t.id !== chosen.id)].slice(0, 12);
    }
  };

  startBrowserPreviewQueueIndex = async (index: number) => {
    const track = this.previewQueue[index];
    const url = track ? this.previewAudioUrls.get(track.id) : null;
    if (!track || !url || !this.previewAudio) return;
    this.previewQueueIndex = index;
    this.previewAudio.pause();
    this.previewAudio.src = url;
    this.previewAudio.currentTime = 0;
    this.applyPlaybackSnapshot(this.browserPreviewSnapshot());
    try {
      await this.previewAudio.play();
    } catch (error) {
      this.playerError = String(error);
    }
    this.syncBrowserPreviewPlayback();
  };

  initBrowserPreview = () => {
    this.previewAudio = new Audio();
    this.previewAudio.preload = 'metadata';
    const sync = this.syncBrowserPreviewPlayback;
    const ended = this.handleBrowserPreviewEnded;
    this.previewAudio.addEventListener('timeupdate', sync);
    this.previewAudio.addEventListener('loadedmetadata', sync);
    this.previewAudio.addEventListener('play', sync);
    this.previewAudio.addEventListener('pause', sync);
    this.previewAudio.addEventListener('ended', ended);
    return () => {
      this.previewAudio?.pause();
      this.previewAudio?.removeEventListener('timeupdate', sync);
      this.previewAudio?.removeEventListener('loadedmetadata', sync);
      this.previewAudio?.removeEventListener('play', sync);
      this.previewAudio?.removeEventListener('pause', sync);
      this.previewAudio?.removeEventListener('ended', ended);
      this.previewAudio = null;
    };
  };

  cleanup = () => {
    if (this.artworkCrossfadeTimer !== null) window.clearTimeout(this.artworkCrossfadeTimer);
    if (this.queueNoticeTimer !== null) window.clearTimeout(this.queueNoticeTimer);
    if (this.coverLikeBurstTimer !== null) window.clearTimeout(this.coverLikeBurstTimer);
    this.artworkCrossfadeTimer = null;
    this.queueNoticeTimer = null;
    this.coverLikeBurstTimer = null;
  };
}

export const player = new PlaybackStore();

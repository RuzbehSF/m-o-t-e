import { tick } from 'svelte';
import type { Tab } from '../lib/BottomNavigation.svelte';
import { nativeAudioAvailable } from '../lib/audio';
import { getAlbums, getArtists } from '../lib/library';
import { animateSharedRect, EASING, MOTION_DURATION } from '../lib/motion';
import type { MiniPlayerRefs } from '../lib/MiniPlayer.svelte';
import { dialogs } from './dialogs.svelte';
import { library } from './library.svelte';
import { player } from './playback.svelte';
import { search } from './search.svelte';
import { selection } from './selection.svelte';
import { theme } from './theme.svelte';
import { subCategories, type LibraryCategory, type NavSnapshot, type SettingsPage } from './types';

const MAIN_TABS: Tab[] = ['Home', 'Library', 'Search'];

class NavigationStore {
  tab = $state<Tab>('Home');
  libraryCategory = $state<LibraryCategory>('Hub');
  libraryOptionsOpen = $state(false);
  nowPlayingOpen = $state(false);
  nowPlayingClosing = $state(false);
  nowPlayingOpening = $state(false);
  private nowPlayingCloseTimer: number | null = null;
  private nowPlayingOpenTimer: number | null = null;

  settings = $state(false);
  settingsPage = $state<SettingsPage | null>(null);
  tabPageEnter = $state(false);
  private tabPageEnterFrame = 0;
  contentElement = $state<HTMLElement>();

  nowPlayingScreenEl = $state<HTMLDivElement>();
  npSwipeOffsetY = $state(0);
  npSwiping = $state(false);

  private navHistory: NavSnapshot[] = [];
  settingsReturnToNowPlaying = false;

  activeSubCategoryIndex = $derived(
    Math.max(0, subCategories.findIndex(c => c.id === this.libraryCategory))
  );

  hasMiniPlayer = $derived(
    (!this.nowPlayingOpen || this.nowPlayingClosing) && !this.settings && !!player.playback?.hasTrack
  );

  closeLibraryOptionsOnNav = () => {
    void this.tab;
    void this.libraryCategory;
    this.libraryOptionsOpen = false;
  };

  captureNavSnapshot = (): NavSnapshot => ({
    tab: this.tab,
    libraryCategory: this.libraryCategory,
    selectedAlbum: library.selectedAlbum,
    selectedArtist: library.selectedArtist,
    selectedPlaylist: library.selectedPlaylist,
  });

  isSameNavSnapshot = (a: NavSnapshot, b: NavSnapshot): boolean => (
    a.tab === b.tab &&
    a.libraryCategory === b.libraryCategory &&
    (a.selectedAlbum?.title ?? null) === (b.selectedAlbum?.title ?? null) &&
    (a.selectedAlbum?.artist ?? null) === (b.selectedAlbum?.artist ?? null) &&
    (a.selectedArtist?.name ?? null) === (b.selectedArtist?.name ?? null) &&
    (a.selectedPlaylist?.id ?? null) === (b.selectedPlaylist?.id ?? null)
  );

  pushNavSnapshot = () => {
    const snap = this.captureNavSnapshot();
    const last = this.navHistory[this.navHistory.length - 1];
    if (!last || !this.isSameNavSnapshot(last, snap)) {
      this.navHistory = [...this.navHistory.slice(-23), snap];
    }
  };

  popNavSnapshot = (): boolean => {
    while (this.navHistory.length > 0) {
      const prev = this.navHistory[this.navHistory.length - 1];
      this.navHistory = this.navHistory.slice(0, -1);
      if (!this.isSameNavSnapshot(prev, this.captureNavSnapshot())) {
        this.tab = prev.tab;
        this.libraryCategory = prev.libraryCategory;
        library.selectedAlbum = prev.selectedAlbum;
        library.selectedArtist = prev.selectedArtist;
        library.selectedPlaylist = prev.selectedPlaylist;
        library.coverPickerOpen = false;
        this.triggerTabEntrance();
        this.contentElement?.scrollTo({ top: 0, behavior: 'auto' });
        return true;
      }
    }
    return false;
  };

  closeNowPlaying = (immediate = false) => {
    if (this.nowPlayingOpenTimer !== null) {
      window.clearTimeout(this.nowPlayingOpenTimer);
      this.nowPlayingOpenTimer = null;
    }
    this.nowPlayingOpening = false;
    if (!this.nowPlayingOpen) {
      this.nowPlayingClosing = false;
      return;
    }
    if (immediate || theme.motionReduced || theme.documentHidden) {
      if (this.nowPlayingCloseTimer !== null) {
        window.clearTimeout(this.nowPlayingCloseTimer);
        this.nowPlayingCloseTimer = null;
      }
      this.nowPlayingClosing = false;
      this.nowPlayingOpen = false;
      this.npSwipeOffsetY = 0;
      return;
    }
    if (this.nowPlayingClosing) return;
    this.nowPlayingClosing = true;
    if (this.nowPlayingCloseTimer !== null) window.clearTimeout(this.nowPlayingCloseTimer);
    this.nowPlayingCloseTimer = window.setTimeout(() => {
      this.nowPlayingCloseTimer = null;
      this.nowPlayingClosing = false;
      this.nowPlayingOpen = false;
      this.npSwipeOffsetY = 0;
    }, 220);
  };

  switchTab = (next: Tab) => {
    this.nowPlayingOpen = false;
    this.settings = false;
    this.settingsReturnToNowPlaying = false;
    if (next === 'Library' && this.tab === 'Library' && this.libraryCategory !== 'Hub') {
      this.pushNavSnapshot();
      library.selectedAlbum = null;
      library.selectedArtist = null;
      library.selectedPlaylist = null;
      library.coverPickerOpen = false;
      this.libraryCategory = 'Hub';
      library.scheduleRecentlyPlayedRefresh();
      this.contentElement?.scrollTo({ top: 0, behavior: 'auto' });
      return;
    }
    if (next === this.tab) return;
    if (next === 'Home') {
      this.navHistory = [];
    } else {
      this.pushNavSnapshot();
    }
    this.tab = next;
    if (this.tab === 'Home') {
      library.scheduleRecentlyPlayedRefresh();
    } else if (this.tab === 'Library') {
      this.libraryCategory = 'Hub';
      library.selectedAlbum = null;
      library.selectedArtist = null;
      library.selectedPlaylist = null;
      library.coverPickerOpen = false;
      library.scheduleRecentlyPlayedRefresh();
    }
    this.triggerTabEntrance();
    this.contentElement?.scrollTo({ top: 0, behavior: 'auto' });
  };

  triggerTabEntrance = () => {
    if (this.tabPageEnterFrame) window.cancelAnimationFrame(this.tabPageEnterFrame);
    this.tabPageEnter = false;
    if (theme.motionReduced) return;
    this.tabPageEnterFrame = window.requestAnimationFrame(() => {
      this.tabPageEnter = true;
      this.tabPageEnterFrame = 0;
    });
  };

  expandMiniPlayer = async (refs?: MiniPlayerRefs) => {
    if (!player.playback?.hasTrack) return;
    if (this.nowPlayingCloseTimer !== null) {
      window.clearTimeout(this.nowPlayingCloseTimer);
      this.nowPlayingCloseTimer = null;
    }
    if (this.nowPlayingOpenTimer !== null) {
      window.clearTimeout(this.nowPlayingOpenTimer);
      this.nowPlayingOpenTimer = null;
    }
    this.nowPlayingClosing = false;
    this.npSwipeOffsetY = 0;
    player.pendingSlideDir = null;
    player.artTransition = 'none';
    const artRect = refs?.artEl?.getBoundingClientRect() ?? null;
    const playRect = refs?.playEl?.getBoundingClientRect() ?? null;

    this.settings = false;
    this.nowPlayingOpen = true;
    this.nowPlayingOpening = !theme.motionReduced && !theme.documentHidden;
    if (this.nowPlayingOpening) {
      this.nowPlayingOpenTimer = window.setTimeout(() => {
        this.nowPlayingOpening = false;
        this.nowPlayingOpenTimer = null;
      }, 240);
    }
    await tick();

    if (theme.motionReduced || theme.documentHidden) return;
    if (artRect && player.nowPlayingArtEl) {
      animateSharedRect(artRect, player.nowPlayingArtEl, { duration: MOTION_DURATION.player, easing: EASING.standard });
    }
    if (playRect && player.nowPlayingPlayEl) {
      animateSharedRect(playRect, player.nowPlayingPlayEl, { duration: MOTION_DURATION.player, easing: EASING.standard });
    }
  };

  openLibraryCategory = async (cat: Exclude<LibraryCategory, 'Hub'>, recordHistory = true) => {
    if (
      recordHistory &&
      (this.tab !== 'Library' ||
        this.libraryCategory === 'Hub' ||
        library.selectedAlbum ||
        library.selectedArtist ||
        library.selectedPlaylist)
    ) {
      this.pushNavSnapshot();
    }
    this.libraryCategory = cat;
    library.selectedAlbum = null;
    library.selectedArtist = null;
    library.selectedPlaylist = null;
    library.collectionTracks = [];
    if (cat === 'Songs' && !library.songs.length) await library.loadSongs();
    else if (cat === 'Albums' && !library.albums.length && nativeAudioAvailable) library.albums = await getAlbums();
    else if (cat === 'Artists' && !library.artists.length && nativeAudioAvailable) library.artists = await getArtists();
    else if (cat === 'Playlists' && !library.playlists.length && nativeAudioAvailable) await library.refreshPlaylists();
    this.contentElement?.scrollTo({ top: 0, behavior: 'auto' });
  };

  openSettings = (page: SettingsPage | null = null) => {
    dialogs.menuSheetOpen = false;
    this.settingsReturnToNowPlaying = this.nowPlayingOpen;
    this.nowPlayingOpen = false;
    this.settings = true;
    this.settingsPage = page;
  };

  handleLibrarySwipeDelta = (dx: number, dy: number) => {
    if (this.libraryCategory === 'Hub' || library.selectedAlbum || library.selectedArtist || library.selectedPlaylist) return;
    if (Math.abs(dx) < 42 || Math.abs(dx) <= Math.abs(dy) * 1.15) return;
    const currentIndex = subCategories.findIndex(c => c.id === this.libraryCategory);
    if (currentIndex < 0) return;
    const rtl = typeof document !== 'undefined' && getComputedStyle(document.documentElement).direction === 'rtl';
    const step = (rtl ? dx > 0 : dx < 0) ? 1 : -1;
    const nextIndex = currentIndex + step;
    if (nextIndex >= 0 && nextIndex < subCategories.length) {
      theme.triggerHaptic(8);
      void this.openLibraryCategory(subCategories[nextIndex].id);
    } else if (nextIndex < 0) {
      theme.triggerHaptic(8);
      this.switchTab('Home');
    } else {
      theme.triggerHaptic(8);
      this.switchTab('Search');
    }
  };

  handleMainTabSwipeDelta = (dx: number, dy: number) => {
    if (this.settings || this.nowPlayingOpen || selection.selectionKind !== null) return;
    if (
      this.tab === 'Library' &&
      this.libraryCategory !== 'Hub' &&
      !library.selectedAlbum &&
      !library.selectedArtist &&
      !library.selectedPlaylist
    ) {
      return;
    }
    if (Math.abs(dx) < 54 || Math.abs(dx) <= Math.abs(dy) * 1.45) return;
    const rtl = typeof document !== 'undefined' && getComputedStyle(document.documentElement).direction === 'rtl';
    const step = (rtl ? dx > 0 : dx < 0) ? 1 : -1;
    const currentIndex = MAIN_TABS.indexOf(this.tab);
    const nextIndex = currentIndex + step;
    if (nextIndex >= 0 && nextIndex < MAIN_TABS.length) {
      theme.triggerHaptic(8);
      this.switchTab(MAIN_TABS[nextIndex]);
    }
  };

  mainTabSwipeGesture = (node: HTMLElement) => {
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
      !this.settings &&
      !this.nowPlayingOpen &&
      selection.selectionKind === null &&
      !(
        this.tab === 'Library' &&
        this.libraryCategory !== 'Hub' &&
        !library.selectedAlbum &&
        !library.selectedArtist &&
        !library.selectedPlaylist
      );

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
      this.handleMainTabSwipeDelta(endX - startX, endY - startY);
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
      this.handleMainTabSwipeDelta(e.clientX - startX, e.clientY - startY);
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
  };

  librarySwipeGesture = (node: HTMLElement) => {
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
      this.libraryCategory !== 'Hub' && !library.selectedAlbum && !library.selectedArtist && !library.selectedPlaylist;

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
      this.handleLibrarySwipeDelta(endX - startX, endY - startY);
    };

    const onTouchCancel = () => {
      if (!active) return;
      active = false;
      this.handleLibrarySwipeDelta(lastX - startX, lastY - startY);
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
      this.handleLibrarySwipeDelta(e.clientX - startX, e.clientY - startY);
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
  };

  nowPlayingDismissGesture = (node: HTMLElement) => {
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
      this.npSwiping = false;
      this.npSwipeOffsetY = 0;
    };

    const move = (x: number, y: number, prevent?: () => void): 'cancel' | 'active' | 'pending' => {
      const dx = x - startX;
      const dy = y - startY;
      if (!this.npSwiping) {
        if (node.scrollTop > 2) return 'cancel';
        if (dy > 10 && dy > Math.abs(dx) * 1.2) {
          this.npSwiping = true;
        } else if (Math.abs(dx) > 16 || dy < -12) {
          return 'cancel';
        } else {
          return 'pending';
        }
      }
      prevent?.();
      this.npSwipeOffsetY = Math.max(0, dy * 0.72);
      return 'active';
    };

    const finish = (y: number, commit: boolean) => {
      const wasSwiping = this.npSwiping;
      const dy = y - startY;
      const elapsed = Math.max(1, performance.now() - startTime);
      const velocity = dy / elapsed;
      this.npSwiping = false;
      if (wasSwiping && commit && (dy > 64 || (dy > 24 && velocity > 0.35))) {
        this.closeNowPlaying();
        return;
      }
      this.npSwipeOffsetY = 0;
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

    const onPointerCancel = () => {
      if (!pointerActive) return;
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
  };

  private closeOpenInlinePopovers(): boolean {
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
    if (this.libraryOptionsOpen) {
      this.libraryOptionsOpen = false;
      closed = true;
    }
    return closed;
  }

  handleBackAction = (): boolean => {
    if (this.closeOpenInlinePopovers()) return true;
    if (selection.batchDeleteConfirmOpen) { selection.batchDeleteConfirmOpen = false; return true; }
    if (selection.selectionMenuOpen) { selection.selectionMenuOpen = false; return true; }
    if (selection.selectionKind !== null) { selection.clearSelection(); return true; }
    if (dialogs.deleteTargetTrack) { dialogs.deleteTargetTrack = null; return true; }
    if (dialogs.restoreOpen) { dialogs.restoreOpen = false; return true; }
    if (dialogs.backupJsonModalOpen) { dialogs.backupJsonModalOpen = false; return true; }
    if (dialogs.playlistPickerTrack || dialogs.playlistPickerTrackIds.length) { dialogs.closeAddToPlaylist(); return true; }
    if (player.sleepTimerModalOpen) { player.sleepTimerModalOpen = false; return true; }
    if (dialogs.metadataEditorOpen) { dialogs.metadataEditorOpen = false; return true; }
    if (dialogs.detailsOpen) { dialogs.detailsOpen = false; return true; }
    if (player.queueOpen) { player.closeQueue(); return true; }
    if (dialogs.menuSheetOpen) { dialogs.menuSheetOpen = false; return true; }
    if (theme.onboardingOpen) { theme.dismissOnboarding(); return true; }
    if (library.coverPickerOpen) { library.coverPickerOpen = false; return true; }
    if (this.settings) {
      if (this.settingsPage === 'playback' && this.settingsReturnToNowPlaying) {
        this.settingsPage = null;
        this.settings = false;
        this.settingsReturnToNowPlaying = false;
        if (player.playback?.hasTrack) this.nowPlayingOpen = true;
      } else if (this.settingsPage) {
        this.settingsPage = null;
      } else {
        this.settings = false;
        if (this.settingsReturnToNowPlaying) {
          this.settingsReturnToNowPlaying = false;
          if (player.playback?.hasTrack) this.nowPlayingOpen = true;
        }
      }
      return true;
    }
    if (this.nowPlayingOpen) { this.closeNowPlaying(); return true; }
    if (this.tab === 'Search' && search.query) {
      search.query = '';
      return true;
    }
    if (this.popNavSnapshot()) {
      return true;
    }
    if (this.tab === 'Library') {
      if (library.selectedAlbum || library.selectedArtist || library.selectedPlaylist) {
        library.selectedAlbum = null;
        library.selectedArtist = null;
        library.selectedPlaylist = null;
        library.coverPickerOpen = false;
        return true;
      }
      if (this.libraryCategory !== 'Hub') {
        this.libraryCategory = 'Hub';
        void library.loadRecentlyPlayed();
        return true;
      }
      this.tab = 'Home';
      return true;
    }
    if (this.tab === 'Search') {
      this.tab = 'Home';
      return true;
    }
    return false;
  };

  cleanup = () => {
    if (this.tabPageEnterFrame) window.cancelAnimationFrame(this.tabPageEnterFrame);
    if (this.nowPlayingCloseTimer !== null) window.clearTimeout(this.nowPlayingCloseTimer);
    if (this.nowPlayingOpenTimer !== null) window.clearTimeout(this.nowPlayingOpenTimer);
    this.tabPageEnterFrame = 0;
    this.nowPlayingCloseTimer = null;
    this.nowPlayingOpenTimer = null;
  };
}

export const nav = new NavigationStore();

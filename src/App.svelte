<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { ArrowLeft, DotsThreeVertical, X } from 'phosphor-svelte';
  import { nativeAudioAvailable } from './lib/audio';
  import { registerAndroidBack } from './lib/android-back';
  import { syncFolderGrants, syncPlaybackHistory } from './lib/library';
  import BottomNavigation from './lib/BottomNavigation.svelte';
  import LiquidThemeToggle from './lib/LiquidThemeToggle.svelte';
  import MiniPlayer from './lib/MiniPlayer.svelte';
  import MoteLogo from './lib/MoteLogo.svelte';
  import WelcomeDialog from './lib/WelcomeDialog.svelte';

  import HomeScreen from './features/home/HomeScreen.svelte';
  import LibraryOptionsMenu from './features/library/LibraryOptionsMenu.svelte';
  import LibraryScreen from './features/library/LibraryScreen.svelte';
  import NowPlayingScreen from './features/player/NowPlayingScreen.svelte';
  import QueueSheet from './features/player/QueueSheet.svelte';
  import SleepTimerSheet from './features/player/SleepTimerSheet.svelte';
  import SearchScreen from './features/search/SearchScreen.svelte';
  import BackupModals from './features/settings/BackupModals.svelte';
  import SettingsScreen from './features/settings/SettingsScreen.svelte';
  import MenuSheet from './features/track-actions/MenuSheet.svelte';
  import PlaylistPickerSheet from './features/track-actions/PlaylistPickerSheet.svelte';
  import SelectionOverlays from './features/track-actions/SelectionOverlays.svelte';
  import TrackDetailsSheet from './features/track-actions/TrackDetailsSheet.svelte';

  import { dialogs } from './state/dialogs.svelte';

  import { library } from './state/library.svelte';
  import { nav } from './state/navigation.svelte';
  import { player } from './state/playback.svelte';
  import { search } from './state/search.svelte';
  import { selection } from './state/selection.svelte';
  import { theme } from './state/theme.svelte';
  import { nativeOnlyNotice } from './state/types';

  $effect(() => theme.syncRootTheme());
  $effect(() => theme.syncReducedMotionClass());
  $effect(() => nav.closeLibraryOptionsOnNav());
  $effect(() => player.runAutoCloseNowPlayingEffect());
  $effect(() => player.runArtworkResolutionEffect());
  $effect(() => search.runSearchEffect());
  $effect(() => selection.clearOnContextChange());

  onMount(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && nav.handleBackAction()) e.preventDefault();
    };
    let unmounted = false;
    let secondaryStartupDone = false;

    const runSecondaryStartup = () => {
      if (unmounted || secondaryStartupDone || theme.documentHidden || !nativeAudioAvailable) return;
      secondaryStartupDone = true;
      void library.loadStats();
      void library.refreshPlaylists().catch(() => {});
      void library.loadAllAlbums().catch(() => {});
      void syncPlaybackHistory().catch(() => {});
    };

    const onVisibilityChange = () => {
      theme.documentHidden = document.hidden;
      if (!document.hidden && nativeAudioAvailable) {
        if (!secondaryStartupDone) runSecondaryStartup();
        void syncPlaybackHistory().catch(() => {}).then(() => player.refreshPlayback(true));
        void library.runBackgroundStorageSync();
      }
    };

    const motionPref = window.matchMedia('(prefers-reduced-motion: reduce)');
    const onMotionPrefChange = (e: MediaQueryListEvent) => { theme.systemReducedMotion = e.matches; };
    const onGlobalPointerDown = (e: PointerEvent) => {
      if (nav.libraryOptionsOpen && e.target instanceof Element && !e.target.closest('.library-options-anchor')) {
        nav.libraryOptionsOpen = false;
      }
    };

    window.addEventListener('keydown', onKeyDown);
    document.addEventListener('visibilitychange', onVisibilityChange);
    document.addEventListener('pointerdown', onGlobalPointerDown, true);
    motionPref.addEventListener('change', onMotionPrefChange);
    const unlistenBack = registerAndroidBack(nav.handleBackAction);

    if (!nativeAudioAvailable) {
      library.libraryInitialized = true;
      const destroyPreview = player.initBrowserPreview();
      return () => {
        destroyPreview();
        window.removeEventListener('keydown', onKeyDown);
        document.removeEventListener('visibilitychange', onVisibilityChange);
        document.removeEventListener('pointerdown', onGlobalPointerDown, true);
        motionPref.removeEventListener('change', onMotionPrefChange);
        unlistenBack?.();
      };
    }

    // Critical startup path: active playback & primary song list first
    void player.loadAudioLabPreference();
    void library.loadPlaylistCoverPreferences();
    void library.loadSongs();
    void library.loadRecentlyPlayed();
    void player.refreshPlayback(true);

    // Secondary collections & history deferred past first paint
    const secondaryStartupTimer = window.setTimeout(() => {
      runSecondaryStartup();
    }, 180);

    // Background MediaStore & SAF grant reconciliation deferred after interaction settles
    const backgroundSyncTimer = window.setTimeout(() => {
      if (unmounted || theme.documentHidden) return;
      void syncFolderGrants().catch(() => {});
      void library.runBackgroundStorageSync(true);
    }, 1200);

    let playbackPollTimer: number | null = null;
    const schedulePlaybackPoll = () => {
      const delayMs = player.playback === null || player.playback.playing ? 1000 : 5000;
      playbackPollTimer = window.setTimeout(() => {
        void player.refreshPlayback().finally(() => {
          if (playbackPollTimer !== null) schedulePlaybackPoll();
        });
      }, delayMs);
    };
    schedulePlaybackPoll();

    const pollHistory = window.setInterval(() => {
      if (!theme.documentHidden && player.playback?.playing) {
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
    library.cleanup();
    player.cleanup();
    nav.cleanup();
    theme.cleanup();
  });

  const inSelectionMode = $derived(selection.selectionKind !== null && !nav.settings && !nav.nowPlayingOpen);
</script>

<input
  type="file"
  accept="audio/*"
  multiple
  class="sr-only"
  bind:this={player.browserAudioInput}
  onchange={player.importBrowserAudio}
/>

{#if theme.onboardingOpen}
  <WelcomeDialog
    scanning={library.scanning}
    folderActionDisabled={library.removingFolderSourceId !== null}
    libraryMessage={library.libraryMessage}
    onboardingScanDone={theme.onboardingScanDone}
    songsCount={library.songs.length}
    {nativeAudioAvailable}
    {nativeOnlyNotice}
    onboardingError={theme.onboardingError}
    onStartScan={library.scanMusic}
    onScanFolder={library.scanFolderMusic}
    onDismiss={theme.dismissOnboarding}
  />
{/if}

<div class="app-shell">
  <main
    class="content"
    class:in-home={nav.tab === 'Home' && !nav.settings}
    class:with-mini-player={nav.hasMiniPlayer}
    class:in-settings={nav.settings}
    class:tab-page-enter={nav.tabPageEnter}
    bind:this={nav.contentElement}
    use:nav.mainTabSwipeGesture
  >
    {#if !nav.settings}
      {@const inLibrarySubtab = nav.tab === 'Library' && nav.libraryCategory !== 'Hub'}
      {@const inLibraryDetail = inLibrarySubtab && !!(library.selectedAlbum || library.selectedArtist || library.selectedPlaylist)}
      <header class={nav.tab === 'Home' ? 'home-header' : 'page-header'}>
        {#if nav.tab === 'Home'}
          <MoteLogo size={32} showWordmark wordmarkSize={18} />
        {:else}
          <div class="page-header-left">
            {#if inLibraryDetail}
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
              {#if nav.tab === 'Search'}
                search
              {:else if inLibraryDetail}
                {library.selectedAlbum ? library.selectedAlbum.title : library.selectedArtist ? library.selectedArtist.name : library.selectedPlaylist?.name}
              {:else}
                library
              {/if}
            </h1>
          </div>
        {/if}
        <div class="header-actions">
          {#if inLibrarySubtab && !inLibraryDetail}
            <LibraryOptionsMenu />
          {/if}
          <LiquidThemeToggle
            size={30}
            checked={theme.themeMode === 'dark'}
            tone={theme.themeMode}
            accent={theme.accentConfig}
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
    {/if}

    {#if nav.settings}
      <SettingsScreen />
    {:else if nav.tab === 'Home'}
      <HomeScreen />
    {:else if nav.tab === 'Library'}
      <LibraryScreen />
    {:else if nav.tab === 'Search'}
      <SearchScreen />
    {/if}
  </main>

  <SelectionOverlays />

  {#if !inSelectionMode && ((nav.hasMiniPlayer && player.playback) || (!nav.settings && (!nav.nowPlayingOpen || nav.nowPlayingClosing)))}
    <div class="bottom-dock">
      {#if nav.hasMiniPlayer && player.playback}
        <MiniPlayer
          playback={player.playback}
          artwork={player.playerArtwork}
          title={player.displayTrackTitle}
          artist={player.displayTrackArtist}
          motionReduced={theme.motionReduced}
          onToggle={player.toggle}
          onExpand={nav.expandMiniPlayer}
          onNext={() => void player.skipTrack(true)}
          onPrevious={() => void player.skipTrack(false)}
        />
      {/if}

      {#if !nav.settings && (!nav.nowPlayingOpen || nav.nowPlayingClosing)}
        <BottomNavigation activeTab={nav.tab} tone={theme.themeMode} accent={theme.accentConfig} motionReduced={theme.motionReduced} onSelect={nav.switchTab} />
      {/if}
    </div>
  {/if}

  {#if player.playerError}
    <div class="player-error" role="alert">
      <span>{player.playerError}</span>
      <button type="button" aria-label="Dismiss error" onclick={() => player.playerError = ''}><X size={16} weight="regular" /></button>
    </div>
  {/if}

  {#if player.queueNotice}
    <div class="queue-notice" role="status">{player.queueNotice}</div>
  {/if}
</div>

<NowPlayingScreen />
<MenuSheet />
<QueueSheet />
<SleepTimerSheet />
<TrackDetailsSheet />
<PlaylistPickerSheet />
<BackupModals />

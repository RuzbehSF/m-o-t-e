<script lang="ts">
  import {
    FolderOpen,
    FolderPlus,
    Gear,
    Heart,
    Info,
    Moon,
    MusicNote,
    Play,
    Queue,
    Scan,
    ShareNetwork,
    SlidersHorizontal,
    Sun,
    Timer,
    X,
  } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import { dialogFocus, sheetDismissGesture } from '../../lib/ui-actions';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { player } from '../../state/playback.svelte';
  import { theme } from '../../state/theme.svelte';
</script>

<!-- SUBTLE ⋮ MENU SHEET -->
{#if dialogs.menuSheetOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) dialogs.menuSheetOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Player and library options"
      tabindex="-1"
      use:dialogFocus={() => dialogs.menuSheetOpen = false}
      use:sheetDismissGesture={() => dialogs.menuSheetOpen = false}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>options</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => dialogs.menuSheetOpen = false}>
          <X size={20} weight="regular" />
        </button>
      </div>

      {#if player.playback?.hasTrack}
        <div class="menu-list" style="margin-bottom: 12px;">
          {#if !nav.nowPlayingOpen}
            <button type="button" class="menu-list-item" onclick={() => { dialogs.menuSheetOpen = false; void nav.expandMiniPlayer(); }}>
              <span class="menu-list-left">
                <Play size={18} weight="regular" />
                <span>open now playing</span>
              </span>
            </button>
          {/if}
          {#if player.currentPlayingLibraryTrack}
            <button type="button" class="menu-list-item" onclick={() => { const t = player.currentPlayingLibraryTrack; dialogs.menuSheetOpen = false; if (t) void library.favoriteSong(t); }}>
              <span class="menu-list-left">
                <Heart size={18} weight={player.currentPlayingLibraryTrack.favorite ? 'fill' : 'regular'} />
                <span>{player.currentPlayingLibraryTrack.favorite ? 'remove from favorites' : 'add to favorites'}</span>
              </span>
            </button>
            <button type="button" class="menu-list-item" onclick={() => { const t = player.currentPlayingLibraryTrack; if (t) dialogs.openAddToPlaylist(t); }}>
              <span class="menu-list-left">
                <FolderPlus size={18} weight="regular" />
                <span>add to playlist</span>
              </span>
            </button>
          {/if}
          <button type="button" class="menu-list-item" onclick={player.openQueue}>
            <span class="menu-list-left">
              <Queue size={18} weight="regular" />
              <span>playback queue</span>
            </span>
            <span class="menu-list-value">{player.playback.queueCount}</span>
          </button>
          <button type="button" class="menu-list-item" onclick={() => void dialogs.openTrackDetails(player.playback?.trackId ?? player.playback?.artworkKey ?? '')}>
            <span class="menu-list-left">
              <Info size={18} weight="regular" />
              <span>song details &amp; tags</span>
            </span>
          </button>
          {#if player.playback.trackId}
            <button type="button" class="menu-list-item" onclick={() => { const id = player.playback?.trackId ?? null; dialogs.menuSheetOpen = false; void library.shareTrackId(id); }}>
              <span class="menu-list-left">
                <ShareNetwork size={18} weight="regular" />
                <span>share track</span>
              </span>
            </button>
          {/if}
          <button type="button" class="menu-list-item" onclick={() => nav.openSettings('playback')}>
            <span class="menu-list-left">
              <SlidersHorizontal size={18} weight="regular" />
              <span>equalizer</span>
            </span>
            <span class="menu-list-value">{player.audioLabEnabled ? 'active' : 'off'}</span>
          </button>
          <button type="button" class="menu-list-item" onclick={() => { dialogs.menuSheetOpen = false; player.sleepTimerModalOpen = true; }}>
            <span class="menu-list-left">
              <Timer size={18} weight="regular" />
              <span>sleep timer</span>
            </span>
            <span class="menu-list-value">{player.playback.sleepTimerActive ? (player.playback.sleepTimerEndOfTrack ? 'end of track' : 'active') : 'off'}</span>
          </button>
        </div>
      {/if}

      <div class="menu-list">
        {#if nativeAudioAvailable}
          {#if !library.initialScanDone}
            <button type="button" class="menu-list-item" onclick={() => { dialogs.menuSheetOpen = false; void library.scanMusic(); }}>
              <span class="menu-list-left">
                <Scan size={18} weight="regular" />
                <span>scan all music</span>
              </span>
            </button>
          {/if}
          <button type="button" class="menu-list-item" onclick={() => { dialogs.menuSheetOpen = false; void library.scanFolderMusic(); }}>
            <span class="menu-list-left">
              <FolderOpen size={18} weight="regular" />
              <span>choose music folder</span>
            </span>
          </button>
        {/if}
        <button type="button" class="menu-list-item" onclick={() => { dialogs.menuSheetOpen = false; void player.openAudio(); }}>
          <span class="menu-list-left">
            <MusicNote size={18} weight="regular" />
            <span>open audio file</span>
          </span>
        </button>
        <button type="button" class="menu-list-item" onclick={() => { theme.toggleThemeMode(); }}>
          <span class="menu-list-left">
            {#if theme.themeMode === 'light'}
              <Moon size={18} weight="regular" />
            {:else}
              <Sun size={18} weight="regular" />
            {/if}
            <span>appearance</span>
          </span>
          <span class="menu-list-value">{theme.themeMode}</span>
        </button>
        <button type="button" class="menu-list-item" onclick={() => nav.openSettings(null)}>
          <span class="menu-list-left">
            <Gear size={18} weight="regular" />
            <span>settings &amp; equalizer</span>
          </span>
        </button>
      </div>
    </div>
  </div>
{/if}

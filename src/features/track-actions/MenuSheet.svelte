<script lang="ts">
  import {
    FolderOpen,
    FolderPlus,
    Gear,
    Heart,
    Info,
    MusicNote,
    Play,
    Queue,
    Scan,
    ShareNetwork,
    SlidersHorizontal,
    Timer,
    X,
  } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import { dialogFocus, sheetDismissGesture } from '../../lib/ui-actions';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { player } from '../../state/playback.svelte';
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
        <div class="menu-quick-grid" role="group" aria-label="Track actions">
          {#if player.currentPlayingLibraryTrack}
            {@const t = player.currentPlayingLibraryTrack}
            <button
              type="button"
              class="menu-quick-btn"
              class:active={t.favorite}
              onclick={() => { dialogs.menuSheetOpen = false; void library.favoriteSong(t); }}
            >
              <Heart size={19} weight={t.favorite ? 'fill' : 'regular'} />
              <span>{t.favorite ? 'liked' : 'like'}</span>
            </button>
            <button
              type="button"
              class="menu-quick-btn"
              onclick={() => dialogs.openAddToPlaylist(t)}
            >
              <FolderPlus size={19} weight="regular" />
              <span>playlist</span>
            </button>
          {/if}
          {#if player.playback.trackId}
            <button
              type="button"
              class="menu-quick-btn"
              onclick={() => { const id = player.playback?.trackId ?? null; dialogs.menuSheetOpen = false; void library.shareTrackId(id); }}
            >
              <ShareNetwork size={19} weight="regular" />
              <span>share</span>
            </button>
          {/if}
          <button
            type="button"
            class="menu-quick-btn"
            onclick={() => void dialogs.openTrackDetails(player.playback?.trackId ?? player.playback?.artworkKey ?? '')}
          >
            <Info size={19} weight="regular" />
            <span>details</span>
          </button>
        </div>

        <p class="menu-group-label">playback</p>
        <div class="menu-list" style="margin-bottom: 14px;">
          {#if !nav.nowPlayingOpen}
            <button type="button" class="menu-list-item" onclick={() => { dialogs.menuSheetOpen = false; void nav.expandMiniPlayer(); }}>
              <span class="menu-list-left">
                <Play size={18} weight="regular" />
                <span>open now playing</span>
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

      <p class="menu-group-label">library &amp; app</p>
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
        <button type="button" class="menu-list-item" onclick={() => nav.openSettings(null)}>
          <span class="menu-list-left">
            <Gear size={18} weight="regular" />
            <span>settings</span>
          </span>
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .menu-quick-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(0, 1fr));
    gap: 8px;
    margin-bottom: 16px;
  }

  .menu-quick-btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 64px;
    padding: 10px 6px;
    border-radius: 20px;
    border: 1px solid var(--mote-glass-border);
    background: var(--mote-glass-pill);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.14);
    color: var(--mote-text-primary);
    font-size: 11.5px;
    font-weight: 500;
    letter-spacing: 0.02em;
    transition: transform 120ms var(--mote-ease-decel), color 160ms ease;
  }

  .menu-quick-btn:active {
    transform: scale(0.95);
  }

  .menu-quick-btn.active {
    color: var(--mote-accent);
    border-color: var(--mote-glass-rim);
  }

  .menu-group-label {
    margin: 0 0 8px 6px;
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0.12em;
    text-transform: lowercase;
    color: var(--mote-text-disabled);
  }
</style>

<script lang="ts">
  import {
    DotsThreeVertical,
    Heart,
    ListPlus,
    Play,
    Playlist as PlaylistIcon,
    Plus,
    ShareNetwork,
    Shuffle,
    Trash,
    X,
  } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import { dialogFocus, sheetDismissGesture } from '../../lib/ui-actions';
  import { dialogs } from '../../state/dialogs.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { selection } from '../../state/selection.svelte';
</script>

{#if selection.selectionKind !== null && !nav.settings && !nav.nowPlayingOpen}
  <div class="selection-topbar" role="region" aria-label="Selection controls">
    <div class="selection-topbar-left">
      <button type="button" class="icon-button-ghost" aria-label="Exit selection" onclick={selection.clearSelection}>
        <X size={20} weight="regular" />
      </button>
      <strong>{selection.selectedIds.size} selected</strong>
    </div>
    <button type="button" class="text-action" onclick={selection.selectAllCurrent}>
      {selection.allCurrentSelected ? 'deselect all' : 'select all'}
    </button>
  </div>

  <div class="selection-dock" role="toolbar" aria-label="Batch actions">
    {#if selection.selectionKind === 'songs'}
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionQueue(true)}>
        <ListPlus size={20} weight="regular" />
        <span>play next</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionQueue(false)}>
        <Plus size={20} weight="regular" />
        <span>queue</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionAddToPlaylist()}>
        <PlaylistIcon size={20} weight="regular" />
        <span>playlist</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionShare()}>
        <ShareNetwork size={20} weight="regular" />
        <span>share</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy} aria-label="More selection actions" onclick={() => selection.selectionMenuOpen = true}>
        <DotsThreeVertical size={20} weight="bold" />
        <span>more</span>
      </button>
    {:else if selection.selectionKind === 'albums' || selection.selectionKind === 'artists'}
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy} onclick={() => void selection.handleSelectionPlay(false)}>
        <Play size={20} weight="fill" />
        <span>play</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionPlay(true)}>
        <Shuffle size={20} weight="regular" />
        <span>shuffle</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionQueue(false)}>
        <Plus size={20} weight="regular" />
        <span>queue</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionAddToPlaylist()}>
        <PlaylistIcon size={20} weight="regular" />
        <span>playlist</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionShare()}>
        <ShareNetwork size={20} weight="regular" />
        <span>share</span>
      </button>
    {:else if selection.selectionKind === 'playlists'}
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy} onclick={() => void selection.handleSelectionPlay(false)}>
        <Play size={20} weight="fill" />
        <span>play</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionQueue(false)}>
        <Plus size={20} weight="regular" />
        <span>queue</span>
      </button>
      <button type="button" class="selection-action-btn" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => void selection.handleSelectionShare()}>
        <ShareNetwork size={20} weight="regular" />
        <span>share</span>
      </button>
      <button type="button" class="selection-action-btn danger" disabled={selection.selectionBusy || !nativeAudioAvailable} onclick={() => selection.batchDeleteConfirmOpen = true}>
        <Trash size={20} weight="regular" />
        <span>delete</span>
      </button>
    {/if}
  </div>
{/if}

<!-- SELECTION OVERFLOW SHEET -->
{#if selection.selectionMenuOpen && selection.selectionKind === 'songs'}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) selection.selectionMenuOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="More selection actions"
      tabindex="-1"
      use:dialogFocus={() => selection.selectionMenuOpen = false}
      use:sheetDismissGesture={() => selection.selectionMenuOpen = false}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>{selection.selectedIds.size} {selection.selectedIds.size === 1 ? 'song' : 'songs'}</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => selection.selectionMenuOpen = false}><X size={20} weight="regular" /></button>
      </div>
      <div class="menu-list">
        <button type="button" class="menu-list-item" disabled={selection.selectionBusy} onclick={() => void selection.handleSelectionFavorite(true)}>
          <span class="menu-list-left">
            <Heart size={18} weight="fill" />
            <span>add to favorites</span>
          </span>
        </button>
        <button type="button" class="menu-list-item" disabled={selection.selectionBusy} onclick={() => void selection.handleSelectionFavorite(false)}>
          <span class="menu-list-left">
            <Heart size={18} weight="regular" />
            <span>remove from favorites</span>
          </span>
        </button>
        <button type="button" class="menu-list-item" disabled={selection.selectionBusy} onclick={() => { selection.selectionMenuOpen = false; selection.batchDeleteConfirmOpen = true; }}>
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
{#if selection.batchDeleteConfirmOpen && selection.selectionKind !== null}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget && !selection.selectionBusy) selection.batchDeleteConfirmOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Delete selected items"
      tabindex="-1"
      use:dialogFocus={() => { if (!selection.selectionBusy) selection.batchDeleteConfirmOpen = false; }}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>delete {selection.selectionKind === 'playlists' ? 'playlists' : 'tracks'}</h2>
      </div>
      <p class="inline-message" style="margin-top:0;">
        delete <strong>{selection.selectedIds.size}</strong> selected {selection.selectionKind === 'playlists' ? (selection.selectedIds.size === 1 ? 'playlist' : 'playlists') : (selection.selectedIds.size === 1 ? 'song' : 'songs')}?
      </p>
      <div style="display:flex;gap:10px;margin-top:16px;">
        <button type="button" class="secondary-btn" style="flex:1;" disabled={selection.selectionBusy} onclick={() => selection.batchDeleteConfirmOpen = false}>cancel</button>
        <button type="button" class="primary-btn" style="flex:1;" disabled={selection.selectionBusy} onclick={() => void selection.confirmBatchDelete()}>delete</button>
      </div>
    </div>
  </div>
{/if}

<!-- DELETE CONFIRMATION SHEET -->
{#if dialogs.deleteTargetTrack}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget && !dialogs.deleteBusy) dialogs.deleteTargetTrack = null; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Delete track"
      tabindex="-1"
      use:dialogFocus={() => { if (!dialogs.deleteBusy) dialogs.deleteTargetTrack = null; }}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>delete track</h2>
      </div>
      <p class="inline-message" style="margin-top:0;">
        delete <strong dir="auto">{dialogs.deleteTargetTrack.title}</strong>? {nativeAudioAvailable ? 'this permanently removes the file from your device storage.' : 'this removes it from this browser preview.'}
      </p>
      {#if dialogs.deleteError}<p class="inline-message" role="alert">{dialogs.deleteError}</p>{/if}
      <div style="display:flex;gap:10px;margin-top:16px;">
        <button type="button" class="secondary-btn" style="flex:1;" disabled={dialogs.deleteBusy} onclick={() => dialogs.deleteTargetTrack = null}>cancel</button>
        <button type="button" class="primary-btn" style="flex:1;" disabled={dialogs.deleteBusy} onclick={dialogs.confirmDeleteTrack}>delete</button>
      </div>
    </div>
  </div>
{/if}

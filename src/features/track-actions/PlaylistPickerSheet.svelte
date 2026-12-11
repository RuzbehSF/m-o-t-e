<script lang="ts">
  import { X } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import { dialogFocus, sheetDismissGesture } from '../../lib/ui-actions';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { nativeOnlyNotice } from '../../state/types';
</script>

<!-- ADD TO PLAYLIST SHEET -->
{#if dialogs.playlistPickerTrack || dialogs.playlistPickerTrackIds.length}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) dialogs.closeAddToPlaylist(); }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Add to playlist"
      tabindex="-1"
      use:dialogFocus={dialogs.closeAddToPlaylist}
      use:sheetDismissGesture={dialogs.closeAddToPlaylist}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>add to playlist</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={dialogs.closeAddToPlaylist}><X size={20} weight="regular" /></button>
      </div>
      {#if !nativeAudioAvailable}
        <p class="inline-message">{nativeOnlyNotice}</p>
      {:else}
        <form class="playlist-form" style="margin-top:0;margin-bottom:14px;" onsubmit={(e) => { e.preventDefault(); void dialogs.createPlaylistWithCurrentTrack(); }}>
          <input type="text" placeholder="create new playlist" bind:value={dialogs.newPlaylistNameInPicker} />
          <button type="submit" class="primary-btn" disabled={dialogs.playlistPickerBusy || !dialogs.newPlaylistNameInPicker.trim()}>add</button>
        </form>
        <div class="menu-list">
          {#each library.playlists as pl (pl.id)}
            <button type="button" class="menu-list-item" disabled={dialogs.playlistPickerBusy} onclick={() => dialogs.addTrackToSpecificPlaylist(pl.id, pl.name)}>
              <span dir="auto">{pl.name}</span>
              <span class="menu-list-value">{pl.trackCount}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </div>
{/if}

<script lang="ts">
  import { PencilSimple, X } from 'phosphor-svelte';
  import { formatTime, nativeAudioAvailable } from '../../lib/audio';
  import { dialogFocus, sheetDismissGesture } from '../../lib/ui-actions';
  import { dialogs } from '../../state/dialogs.svelte';
</script>

<!-- TRACK DETAILS & METADATA EDITOR SHEET -->
{#if dialogs.detailsOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) dialogs.detailsOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Song details"
      tabindex="-1"
      use:dialogFocus={() => dialogs.detailsOpen = false}
      use:sheetDismissGesture={() => dialogs.detailsOpen = false}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>{dialogs.metadataEditorOpen ? 'edit tags' : 'song details'}</h2>
        <div class="header-actions">
          {#if dialogs.selectedTrackDetails && nativeAudioAvailable && !dialogs.metadataEditorOpen}
            <button type="button" class="icon-button-ghost" aria-label="Edit metadata" onclick={dialogs.beginMetadataEdit}>
              <PencilSimple size={18} weight="regular" />
            </button>
          {/if}
          <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => dialogs.detailsOpen = false}>
            <X size={20} weight="regular" />
          </button>
        </div>
      </div>

      {#if dialogs.detailsLoading}
        <p class="inline-message">loading track info…</p>
      {:else if dialogs.selectedTrackDetails && dialogs.metadataEditorOpen}
        <form class="details-form" onsubmit={(e) => { e.preventDefault(); void dialogs.saveMetadataEdit(); }}>
          <label class="details-field"><span>title</span><input type="text" bind:value={dialogs.metadataDraft.title} /></label>
          <label class="details-field"><span>artist</span><input type="text" bind:value={dialogs.metadataDraft.artist} /></label>
          <label class="details-field"><span>album</span><input type="text" bind:value={dialogs.metadataDraft.album} /></label>
          <label class="details-field"><span>year</span><input type="text" inputmode="numeric" bind:value={dialogs.metadataDraft.year} /></label>
          <label class="details-field"><span>track number</span><input type="text" inputmode="numeric" bind:value={dialogs.metadataDraft.trackNumber} /></label>
          {#if dialogs.metadataMessage}<p class="inline-message">{dialogs.metadataMessage}</p>{/if}
          <div style="display:flex;gap:10px;margin-top:6px;">
            <button type="button" class="secondary-btn" style="flex:1;" onclick={() => dialogs.metadataEditorOpen = false}>cancel</button>
            <button type="submit" class="primary-btn" style="flex:1;" disabled={dialogs.metadataSaving}>save</button>
          </div>
        </form>
      {:else if dialogs.selectedTrackDetails}
        {@const t = dialogs.selectedTrackDetails}
        <div class="details-grid">
          <div class="details-item"><span>title</span><strong dir="auto">{t.title}</strong></div>
          <div class="details-item"><span>artist</span><strong dir="auto">{t.artist || '—'}</strong></div>
          <div class="details-item"><span>album</span><strong dir="auto">{t.album || '—'}</strong></div>
          <div class="details-item"><span>duration</span><strong>{t.durationMs ? formatTime(t.durationMs) : '—'}</strong></div>
          <div class="details-item"><span>year</span><strong>{t.year ?? '—'}</strong></div>
          <div class="details-item"><span>source</span><strong>{t.sourceName || 'device'}</strong></div>
        </div>
        {#if dialogs.metadataMessage}<p class="inline-message">{dialogs.metadataMessage}</p>{/if}
        <div style="margin-top:14px;">
          <button type="button" class="danger-btn" onclick={() => {
            dialogs.deleteTargetTrack = {
              id: t.id,
              title: t.title,
              artist: t.artist,
              album: t.album,
              genre: t.genre,
              trackNumber: t.trackNumber,
              discNumber: t.discNumber,
              year: t.year,
              durationMs: t.durationMs,
              favorite: false,
            };
            dialogs.detailsOpen = false;
          }}>
            delete from device
          </button>
        </div>
      {/if}
    </div>
  </div>
{/if}

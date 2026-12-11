<script lang="ts">
  import { X } from 'phosphor-svelte';
  import { dialogFocus } from '../../lib/ui-actions';
  import { dialogs } from '../../state/dialogs.svelte';
</script>

<!-- BACKUP EXPORT SHEET -->
{#if dialogs.backupJsonModalOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) dialogs.backupJsonModalOpen = false; }}>
    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label="Export backup" tabindex="-1" use:dialogFocus={() => dialogs.backupJsonModalOpen = false}>
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>export backup</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => dialogs.backupJsonModalOpen = false}><X size={20} weight="regular" /></button>
      </div>
      {#if dialogs.backupExportSummary}
        <p class="inline-message" style="margin-top:0;">
          {dialogs.backupExportSummary.favorites} favorites, {dialogs.backupExportSummary.playlists} playlists ({dialogs.backupExportSummary.tracks} tracks).
        </p>
      {/if}
      <textarea class="backup-modal-text" readonly value={dialogs.backupJsonContent}></textarea>
      <div style="display:flex;gap:10px;margin-top:12px;">
        <button type="button" class="primary-btn" style="flex:1;" disabled={dialogs.backupTransferBusy} onclick={dialogs.copyBackup}>copy json</button>
        {#if dialogs.backupShareAvailable}
          <button type="button" class="secondary-btn" style="flex:1;" disabled={dialogs.backupTransferBusy} onclick={dialogs.shareBackup}>share file</button>
        {/if}
      </div>
      {#if dialogs.backupExportMessage}<p class="inline-message">{dialogs.backupExportMessage}</p>{/if}
    </div>
  </div>
{/if}

<!-- BACKUP RESTORE SHEET -->
{#if dialogs.restoreOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget && !dialogs.backupBusy) dialogs.restoreOpen = false; }}>
    <div class="sheet-panel" role="dialog" aria-modal="true" aria-label="Import backup" tabindex="-1" use:dialogFocus={() => { if (!dialogs.backupBusy) dialogs.restoreOpen = false; }}>
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>import backup</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => { if (!dialogs.backupBusy) dialogs.restoreOpen = false; }}><X size={20} weight="regular" /></button>
      </div>
      {#key dialogs.restoreFileRevision}
        <input type="file" accept=".json,application/json" onchange={dialogs.readBackupFile} disabled={dialogs.backupBusy || dialogs.restoreReading} />
      {/key}
      <textarea class="backup-modal-text" placeholder="or paste mote backup json here" bind:value={dialogs.restoreText} oninput={dialogs.reviewBackup}></textarea>
      {#if dialogs.restoreMessage}<p class="inline-message">{dialogs.restoreMessage}</p>{/if}
      <div style="display:flex;gap:10px;margin-top:12px;">
        <button type="button" class="secondary-btn" style="flex:1;" disabled={dialogs.backupBusy} onclick={() => dialogs.restoreOpen = false}>close</button>
        <button type="button" class="primary-btn" style="flex:1;" disabled={dialogs.backupBusy || !dialogs.restoreData || dialogs.restoreCompleted} onclick={dialogs.restoreBackup}>restore</button>
      </div>
    </div>
  </div>
{/if}

<script lang="ts">
  import { X } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import RadialTimerDial from '../../lib/RadialTimerDial.svelte';
  import { dialogFocus, sheetDismissGesture } from '../../lib/ui-actions';
  import { player } from '../../state/playback.svelte';
  import { nativeOnlyNotice } from '../../state/types';
</script>

<!-- SLEEP TIMER SHEET -->
{#if player.sleepTimerModalOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) player.sleepTimerModalOpen = false; }}>
    <div
      class="sheet-panel"
      role="dialog"
      aria-modal="true"
      aria-label="Sleep timer"
      tabindex="-1"
      use:dialogFocus={() => player.sleepTimerModalOpen = false}
      use:sheetDismissGesture={() => player.sleepTimerModalOpen = false}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>sleep timer</h2>
        <button type="button" class="icon-button-ghost" aria-label="Close" onclick={() => player.sleepTimerModalOpen = false}>
          <X size={20} weight="regular" />
        </button>
      </div>
      {#if !nativeAudioAvailable}
        <p class="inline-message">{nativeOnlyNotice}</p>
      {:else}
        <RadialTimerDial
          active={player.playback?.sleepTimerActive ?? false}
          endOfTrack={player.playback?.sleepTimerEndOfTrack ?? false}
          remainingMs={player.playback?.sleepTimerRemainingMs ?? 0}
          onApply={(mins, eot) => void player.applySleepTimer(mins, eot)}
          onCancel={() => void player.clearSleepTimer()}
        />
      {/if}
    </div>
  </div>
{/if}

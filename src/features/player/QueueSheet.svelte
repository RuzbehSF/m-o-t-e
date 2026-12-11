<script lang="ts">
  import { flip } from 'svelte/animate';
  import { CaretDown, CaretUp, X } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import { sanitizeTagText } from '../../lib/browser-audio-metadata';
  import { dialogFocus, listReorderGesture, sheetDismissGesture } from '../../lib/ui-actions';
  import { player } from '../../state/playback.svelte';
  import { theme } from '../../state/theme.svelte';
</script>

<!-- PLAYBACK QUEUE SHEET -->
{#if player.queueOpen}
  <div class="sheet-overlay" role="presentation" onclick={(e) => { if (e.target === e.currentTarget) player.closeQueue(); }}>
    <div
      class="sheet-panel"
      bind:this={player.queueDialog}
      role="dialog"
      aria-modal="true"
      aria-label="Playback queue"
      tabindex="-1"
      use:dialogFocus={player.closeQueue}
      use:sheetDismissGesture={player.closeQueue}
    >
      <div class="sheet-handle" aria-hidden="true"></div>
      <div class="sheet-header">
        <h2>queue</h2>
        <div class="header-actions">
          {#if player.queueItems.length && nativeAudioAvailable}
            <button type="button" class="text-action" onclick={player.clearPlaybackQueue}>clear</button>
          {/if}
          <button type="button" class="icon-button-ghost" aria-label="Close queue" onclick={player.closeQueue}>
            <CaretDown size={20} weight="regular" />
          </button>
        </div>
      </div>

      <p class="sr-only" aria-live="polite">{player.queueOrderAnnouncement}</p>
      {#if player.queueError}<p class="inline-message" role="alert">{player.queueError}</p>{/if}

      {#if player.queueItems.length}
        <div class="queue-list">
          {#each player.queueItems as item (item.index)}
            <div
              class="queue-item"
              class:current={player.queuePage?.currentIndex === item.index}
              animate:flip={{ duration: theme.motionReduced ? 0 : 140 }}
              use:listReorderGesture={(steps) => void player.moveQueueItemBy(item.index, steps)}
            >
              <button type="button" class="queue-item-main" disabled={player.queueSelecting} onclick={() => player.playQueueItem(item)}>
                <span class="queue-number">{item.index + 1}</span>
                <span class="queue-meta">
                  <strong dir="auto">{sanitizeTagText(item.title) || item.title}</strong>
                  <small dir="auto">{sanitizeTagText(item.artist) || item.artist || 'unknown artist'}</small>
                </span>
              </button>
              {#if nativeAudioAvailable}
                <button type="button" class="queue-edit" aria-label="Move up" disabled={item.index === 0 || player.queueSelecting} onclick={() => player.editQueueItem(item, 'up')}>
                  <CaretUp size={15} weight="regular" />
                </button>
                <button type="button" class="queue-edit" aria-label="Move down" disabled={item.index === player.queueItems.length - 1 || player.queueSelecting} onclick={() => player.editQueueItem(item, 'down')}>
                  <CaretDown size={15} weight="regular" />
                </button>
                <button type="button" class="queue-edit" aria-label="Remove from queue" disabled={player.queueSelecting} onclick={() => player.editQueueItem(item, 'remove')}>
                  <X size={15} weight="regular" />
                </button>
              {/if}
            </div>
          {/each}
        </div>
      {:else if !player.queueBusy}
        <p class="inline-message">playback queue is empty.</p>
      {/if}
    </div>
  </div>
{/if}

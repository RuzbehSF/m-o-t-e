<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import { formatTime } from './audio';

  let {
    positionMs = 0,
    durationMs = 0,
    playing = false,
    active = true,
    disabled = false,
    motionReduced = false,
    onSeek,
  }: {
    positionMs: number;
    durationMs: number;
    playing?: boolean;
    active?: boolean;
    disabled?: boolean;
    motionReduced?: boolean;
    onSeek: (positionMs: number) => void;
  } = $props();

  let trackEl = $state<HTMLDivElement>();
  let fillEl = $state<HTMLDivElement>();
  let thumbEl = $state<HTMLSpanElement>();
  let dragging = $state(false);
  let dragPositionMs = $state(0);

  const clampedDuration = $derived(Math.max(0, Number.isFinite(durationMs) ? durationMs : 0));
  const clampedPosition = $derived(
    Math.min(clampedDuration, Math.max(0, Number.isFinite(positionMs) ? positionMs : 0))
  );
  const durationText = $derived(formatTime(clampedDuration));
  const dragPercent = $derived(
    clampedDuration > 0
      ? `${(Math.min(1, Math.max(0, dragPositionMs / clampedDuration)) * 100).toFixed(3)}%`
      : '0%'
  );

  // Perf: the 60fps loop below writes fill/thumb styles straight to the DOM and only touches
  // reactive state (text, aria) when the visible string actually changes (~1x per second).
  // Svelte re-runs no deriveds and diffs no templates per animation frame.
  let posText = $state('0:00');
  let remText = $state('0:00');
  let ariaNow = $state(0);

  let smoothPositionMs = 0;
  let snapshotBaseMs = 0;
  let snapshotAt = 0;
  let frameId = 0;

  function paint(pos: number) {
    const dur = clampedDuration;
    const ratio = dur > 0 ? Math.min(1, Math.max(0, pos / dur)) : 0;
    const percent = `${(ratio * 100).toFixed(3)}%`;
    if (fillEl) fillEl.style.width = percent;
    if (thumbEl) thumbEl.style.left = percent;
    // Assigning an identical value to $state is a no-op, so these only invalidate on change.
    posText = formatTime(pos);
    remText = formatTime(Math.max(0, dur - pos));
    ariaNow = Math.round(pos / 1000) * 1000;
  }

  function stopProgressLoop() {
    if (frameId) {
      cancelAnimationFrame(frameId);
      frameId = 0;
    }
  }

  // Native snapshot arrives (~1s): re-base interpolation and repaint.
  $effect(() => {
    const pos = clampedPosition;
    const dur = clampedDuration;
    snapshotBaseMs = pos;
    snapshotAt = performance.now();
    smoothPositionMs = Math.min(dur, pos);
    if (!untrack(() => dragging)) paint(smoothPositionMs);
  });

  // Smooth 60fps progress interpolation between 1s native snapshots while playing & visible.
  $effect(() => {
    const shouldAnimate =
      playing &&
      active &&
      !dragging &&
      clampedDuration > 0 &&
      !motionReduced &&
      !document.hidden;

    if (!shouldAnimate) {
      stopProgressLoop();
      return;
    }

    if (frameId) return;
    snapshotBaseMs = smoothPositionMs;
    snapshotAt = performance.now();
    const step = (now: number) => {
      const next = Math.min(clampedDuration, snapshotBaseMs + Math.max(0, now - snapshotAt));
      smoothPositionMs = next;
      paint(next);
      if (next < clampedDuration) {
        frameId = requestAnimationFrame(step);
      } else {
        frameId = 0;
      }
    };
    frameId = requestAnimationFrame(step);
  });

  // While dragging, follow the finger (pointer events are already rate-limited by the platform).
  $effect(() => {
    if (dragging) paint(dragPositionMs);
  });

  onDestroy(stopProgressLoop);

  function positionFromClientX(clientX: number): number {
    if (!trackEl || clampedDuration <= 0) return 0;
    const rect = trackEl.getBoundingClientRect();
    if (rect.width <= 0) return 0;
    const ratio = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
    return Math.round(ratio * clampedDuration);
  }

  function handlePointerDown(event: PointerEvent) {
    if (disabled || clampedDuration <= 0 || event.button > 0) return;
    event.preventDefault();
    trackEl?.setPointerCapture(event.pointerId);
    dragging = true;
    dragPositionMs = positionFromClientX(event.clientX);
  }

  function handlePointerMove(event: PointerEvent) {
    if (!dragging) return;
    dragPositionMs = positionFromClientX(event.clientX);
  }

  function finishDrag(event: PointerEvent, commit: boolean) {
    if (!dragging) return;
    if (trackEl?.hasPointerCapture(event.pointerId)) {
      trackEl.releasePointerCapture(event.pointerId);
    }
    const target = dragPositionMs;
    dragging = false;
    if (commit) {
      smoothPositionMs = target;
      snapshotBaseMs = target;
      snapshotAt = performance.now();
      paint(target);
      onSeek(target);
    } else {
      paint(smoothPositionMs);
    }
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (disabled || clampedDuration <= 0) return;
    const step = event.shiftKey ? 15_000 : 5_000;
    let next: number | null = null;
    if (event.key === 'ArrowRight' || event.key === 'ArrowUp') next = Math.min(clampedDuration, clampedPosition + step);
    else if (event.key === 'ArrowLeft' || event.key === 'ArrowDown') next = Math.max(0, clampedPosition - step);
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = clampedDuration;
    if (next === null) return;
    event.preventDefault();
    onSeek(next);
  }
</script>

<div class="progress-block" class:disabled dir="ltr">
  <div
    class="progress-hit"
    bind:this={trackEl}
    role="slider"
    tabindex={disabled || clampedDuration <= 0 ? -1 : 0}
    aria-label="Playback progress"
    aria-valuemin={0}
    aria-valuemax={Math.round(clampedDuration)}
    aria-valuenow={ariaNow}
    aria-valuetext={`${posText} of ${durationText}`}
    onpointerdown={handlePointerDown}
    onpointermove={handlePointerMove}
    onpointerup={(e) => finishDrag(e, true)}
    onpointercancel={(e) => finishDrag(e, false)}
    onkeydown={handleKeyDown}
  >
    <div class="progress-rail">
      <div class="progress-fill" bind:this={fillEl} style="width: 0%"></div>
      {#if clampedDuration > 0}
        <span class="progress-thumb" class:dragging bind:this={thumbEl} style="left: 0%" aria-hidden="true"></span>
      {/if}
    </div>
    {#if dragging && clampedDuration > 0}
      <span
        class="progress-drag-tip"
        class:reduced={motionReduced}
        style:left={`clamp(26px, ${dragPercent}, calc(100% - 26px))`}
        aria-hidden="true"
      >
        {formatTime(dragPositionMs)}
      </span>
    {/if}
  </div>
  <div class="progress-times">
    <span>{posText}</span>
    <span>-{remText}</span>
  </div>
</div>

<style>
  .progress-block {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .progress-hit {
    position: relative;
    width: 100%;
    height: 44px;
    margin: -7px 0;
    display: flex;
    align-items: center;
    cursor: pointer;
    touch-action: none;
    outline: none;
  }
  .progress-drag-tip {
    position: absolute;
    bottom: calc(100% - 4px);
    transform: translateX(-50%);
    padding: 3px 9px;
    border-radius: 999px;
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.35), rgba(255, 255, 255, 0) 60%),
      rgba(16, 30, 56, 0.90);
    border: 1px solid rgba(190, 228, 255, 0.42);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.48),
      0 6px 16px rgba(0, 12, 36, 0.42);
    color: #F1F7FF;
    font-size: 11px;
    font-weight: 500;
    line-height: 1.2;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    pointer-events: none;
    z-index: 5;
    animation: moteDragTipIn 150ms cubic-bezier(0.22, 1, 0.36, 1) both;
  }
  .progress-drag-tip.reduced {
    animation: none;
  }
  @keyframes moteDragTipIn {
    from {
      opacity: 0;
      transform: translateX(-50%) translateY(4px) scale(0.92);
    }
    to {
      opacity: 1;
      transform: translateX(-50%) translateY(0) scale(1);
    }
  }
  .progress-block.disabled .progress-hit {
    cursor: default;
  }
  .progress-hit:focus-visible .progress-rail {
    outline: 2px solid var(--mote-text-primary);
    outline-offset: 4px;
  }
  .progress-rail {
    position: relative;
    width: 100%;
    height: 4px;
    border-radius: 999px;
    background: rgba(160, 215, 255, 0.18);
    box-shadow: inset 0 1px 2px rgba(0, 10, 30, 0.35);
  }
  .progress-fill {
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, #7EE8FF 0%, #00A2FF 100%);
  }
  .progress-thumb {
    position: absolute;
    top: 50%;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.96), rgba(255, 255, 255, 0) 60%),
      rgba(165, 224, 255, 0.85);
    border: 1px solid rgba(255, 255, 255, 0.9);
    box-shadow:
      inset 0 1px 1px #FFFFFF,
      0 2px 8px rgba(0, 140, 255, 0.45);
    transform: translate(-50%, -50%) scale(0.9);
    transition: transform var(--mote-duration-tap) var(--mote-ease-decel);
  }
  .progress-hit:hover .progress-thumb,
  .progress-hit:focus-visible .progress-thumb,
  .progress-thumb.dragging {
    transform: translate(-50%, -50%) scale(1.15);
  }
  .progress-times {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    font-weight: 400;
    color: var(--mote-text-secondary);
    font-variant-numeric: tabular-nums;
    letter-spacing: 0.02em;
  }
</style>

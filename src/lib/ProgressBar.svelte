<script lang="ts">
  import { onDestroy } from 'svelte';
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
  let dragging = $state(false);
  let dragPositionMs = $state(0);

  const clampedDuration = $derived(Math.max(0, Number.isFinite(durationMs) ? durationMs : 0));
  const clampedPosition = $derived(
    Math.min(clampedDuration, Math.max(0, Number.isFinite(positionMs) ? positionMs : 0))
  );

  // Smooth 60fps progress interpolation between 1s native snapshots while playing & visible.
  let smoothPositionMs = $state(0);
  let snapshotBaseMs = 0;
  let snapshotAt = 0;
  let frameId = 0;

  function stopProgressLoop() {
    if (frameId) {
      cancelAnimationFrame(frameId);
      frameId = 0;
    }
  }

  $effect(() => {
    const pos = clampedPosition;
    const dur = clampedDuration;
    snapshotBaseMs = pos;
    snapshotAt = performance.now();
    smoothPositionMs = Math.min(dur, pos);
  });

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
      if (next < clampedDuration) {
        frameId = requestAnimationFrame(step);
      } else {
        frameId = 0;
      }
    };
    frameId = requestAnimationFrame(step);
  });

  onDestroy(stopProgressLoop);

  const displayPosition = $derived(
    dragging
      ? dragPositionMs
      : (playing && active && !motionReduced ? smoothPositionMs : clampedPosition)
  );
  const remainingMs = $derived(Math.max(0, clampedDuration - displayPosition));
  const progressRatio = $derived(clampedDuration > 0 ? displayPosition / clampedDuration : 0);
  const progressPercent = $derived(`${(progressRatio * 100).toFixed(3)}%`);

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
      onSeek(target);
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
    aria-valuenow={Math.round(displayPosition)}
    aria-valuetext={`${formatTime(displayPosition)} of ${formatTime(clampedDuration)}`}
    onpointerdown={handlePointerDown}
    onpointermove={handlePointerMove}
    onpointerup={(e) => finishDrag(e, true)}
    onpointercancel={(e) => finishDrag(e, false)}
    onkeydown={handleKeyDown}
  >
    <div class="progress-rail">
      <div class="progress-fill" style:width={progressPercent}></div>
      {#if clampedDuration > 0}
        <span class="progress-thumb" class:dragging style:left={progressPercent} aria-hidden="true"></span>
      {/if}
    </div>
    {#if dragging && clampedDuration > 0}
      <span
        class="progress-drag-tip"
        class:reduced={motionReduced}
        style:left={`clamp(26px, ${progressPercent}, calc(100% - 26px))`}
        aria-hidden="true"
      >
        {formatTime(dragPositionMs)}
      </span>
    {/if}
  </div>
  <div class="progress-times">
    <span>{formatTime(displayPosition)}</span>
    <span>-{formatTime(remainingMs)}</span>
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
    background: var(--mote-surface-secondary);
    border: 1px solid var(--mote-border);
    color: var(--mote-text-primary);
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
    height: 3px;
    border-radius: 2px;
    background: var(--mote-border);
  }
  .progress-fill {
    height: 100%;
    border-radius: 2px;
    background: var(--mote-text-primary);
  }
  .progress-thumb {
    position: absolute;
    top: 50%;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--mote-text-primary);
    transform: translate(-50%, -50%) scale(0.85);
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

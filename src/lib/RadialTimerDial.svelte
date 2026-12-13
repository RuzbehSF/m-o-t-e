<script lang="ts">
  import { Minus, Plus } from 'phosphor-svelte';
  import { formatTime } from './audio';
  import DotMatrixText from './DotMatrixText.svelte';

  let {
    active = false,
    endOfTrack = false,
    remainingMs = 0,
    disabled = false,
    onApply,
    onCancel,
  }: {
    active?: boolean;
    endOfTrack?: boolean;
    remainingMs?: number;
    disabled?: boolean;
    onApply: (minutes: number | null, endOfTrack: boolean) => void;
    onCancel: () => void;
  } = $props();

  const MIN_MINUTES = 5;
  const MAX_MINUTES = 120;
  const STEP_MINUTES = 5;
  const TICK_COUNT = 37;
  const START_DEG = -120;
  const END_DEG = 120;
  const CX = 120;
  const CY = 112;
  const ARC_R = 82;
  const TICK_INNER = 68;
  const TICK_OUTER = 76;

  const QUICK_PRESETS = [15, 30, 45, 60];

  let selectedMinutes = $state(30);
  let dialEl = $state<SVGSVGElement | null>(null);
  let dragging = $state(false);

  $effect(() => {
    if (active && !endOfTrack && remainingMs > 0) {
      const mins = Math.round(remainingMs / 60000 / STEP_MINUTES) * STEP_MINUTES;
      selectedMinutes = Math.min(MAX_MINUTES, Math.max(MIN_MINUTES, mins || STEP_MINUTES));
    }
  });

  function polarToCartesian(cx: number, cy: number, radius: number, angleDeg: number) {
    const rad = ((angleDeg - 90) * Math.PI) / 180;
    return {
      x: cx + radius * Math.cos(rad),
      y: cy + radius * Math.sin(rad),
    };
  }

  function describeArc(cx: number, cy: number, radius: number, startAngle: number, endAngle: number): string {
    if (endAngle <= startAngle) return '';
    const start = polarToCartesian(cx, cy, radius, startAngle);
    const end = polarToCartesian(cx, cy, radius, endAngle);
    const largeArcFlag = endAngle - startAngle <= 180 ? '0' : '1';
    return `M ${start.x.toFixed(2)} ${start.y.toFixed(2)} A ${radius} ${radius} 0 ${largeArcFlag} 1 ${end.x.toFixed(2)} ${end.y.toFixed(2)}`;
  }

  const ratio = $derived((selectedMinutes - MIN_MINUTES) / (MAX_MINUTES - MIN_MINUTES));
  const currentAngle = $derived(START_DEG + ratio * (END_DEG - START_DEG));
  const trackArcPath = $derived(describeArc(CX, CY, ARC_R, START_DEG, END_DEG));
  const activeArcPath = $derived(describeArc(CX, CY, ARC_R, START_DEG, Math.max(START_DEG + 0.5, currentAngle)));
  const thumbPoint = $derived(polarToCartesian(CX, CY, ARC_R, currentAngle));

  const ticks = $derived(
    Array.from({ length: TICK_COUNT }, (_, i) => {
      const tRatio = i / (TICK_COUNT - 1);
      const deg = START_DEG + tRatio * (END_DEG - START_DEG);
      const inner = polarToCartesian(CX, CY, TICK_INNER, deg);
      const outer = polarToCartesian(CX, CY, i % 6 === 0 ? TICK_OUTER + 2 : TICK_OUTER, deg);
      return {
        x1: inner.x,
        y1: inner.y,
        x2: outer.x,
        y2: outer.y,
        filled: tRatio <= ratio + 0.001,
      };
    })
  );

  function updateFromPointer(event: PointerEvent) {
    if (!dialEl || disabled) return;
    const rect = dialEl.getBoundingClientRect();
    const scaleX = 240 / rect.width;
    const scaleY = 176 / rect.height;
    const px = (event.clientX - rect.left) * scaleX - CX;
    const py = (event.clientY - rect.top) * scaleY - CY;
    let deg = (Math.atan2(px, -py) * 180) / Math.PI;
    deg = Math.max(START_DEG, Math.min(END_DEG, deg));
    const nextRatio = (deg - START_DEG) / (END_DEG - START_DEG);
    const raw = MIN_MINUTES + nextRatio * (MAX_MINUTES - MIN_MINUTES);
    const snapped = Math.round(raw / STEP_MINUTES) * STEP_MINUTES;
    selectedMinutes = Math.min(MAX_MINUTES, Math.max(MIN_MINUTES, snapped));
  }

  function onPointerDown(event: PointerEvent) {
    if (disabled || event.button > 0) return;
    dragging = true;
    try { dialEl?.setPointerCapture(event.pointerId); } catch {}
    updateFromPointer(event);
  }

  function onPointerMove(event: PointerEvent) {
    if (!dragging) return;
    updateFromPointer(event);
  }

  function onPointerUp(event: PointerEvent) {
    if (!dragging) return;
    dragging = false;
    if (dialEl?.hasPointerCapture(event.pointerId)) {
      try { dialEl.releasePointerCapture(event.pointerId); } catch {}
    }
  }

  function stepMinutes(delta: number) {
    if (disabled) return;
    selectedMinutes = Math.min(MAX_MINUTES, Math.max(MIN_MINUTES, selectedMinutes + delta));
  }
</script>

<div class="radial-timer">
  <div class="radial-dial-stage">
    <svg
      bind:this={dialEl}
      class="radial-dial-svg"
      viewBox="0 0 240 176"
      fill="none"
      role="slider"
      tabindex={disabled ? -1 : 0}
      aria-label="Sleep timer duration"
      aria-valuemin={MIN_MINUTES}
      aria-valuemax={MAX_MINUTES}
      aria-valuenow={selectedMinutes}
      aria-valuetext={`${selectedMinutes} minutes`}
      onpointerdown={onPointerDown}
      onpointermove={onPointerMove}
      onpointerup={onPointerUp}
      onpointercancel={onPointerUp}
      onkeydown={(e) => {
        if (e.key === 'ArrowRight' || e.key === 'ArrowUp') { e.preventDefault(); stepMinutes(STEP_MINUTES); }
        else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') { e.preventDefault(); stepMinutes(-STEP_MINUTES); }
      }}
    >
      {#each ticks as tick, i (i)}
        <line
          x1={tick.x1}
          y1={tick.y1}
          x2={tick.x2}
          y2={tick.y2}
          stroke={tick.filled ? 'var(--mote-accent)' : 'var(--mote-border)'}
          stroke-width="1.6"
          stroke-linecap="round"
        />
      {/each}
      <path d={trackArcPath} stroke="var(--mote-border)" stroke-width="1.8" stroke-linecap="round" />
      <path d={activeArcPath} stroke="var(--mote-accent)" stroke-width="2.4" stroke-linecap="round" />
      <circle cx={thumbPoint.x} cy={thumbPoint.y} r="5" fill="var(--mote-text-primary)" stroke="var(--mote-bg)" stroke-width="2" />
    </svg>

    <div class="radial-center-controls">
      <button
        type="button"
        class="radial-step-btn"
        aria-label="Decrease 5 minutes"
        disabled={disabled || selectedMinutes <= MIN_MINUTES}
        onclick={() => stepMinutes(-STEP_MINUTES)}
      >
        <Minus size={14} weight="bold" />
      </button>
      <div class="radial-readout">
        <DotMatrixText
          value={active && !endOfTrack && remainingMs > 0 ? formatTime(remainingMs) : String(selectedMinutes)}
          height={26}
          color="var(--mote-text-primary)"
          unit={active && !endOfTrack && remainingMs > 0 ? '' : 'm'}
        />
        <span>{active ? (endOfTrack ? 'end of track' : 'remaining') : 'sleep in'}</span>
      </div>
      <button
        type="button"
        class="radial-step-btn"
        aria-label="Increase 5 minutes"
        disabled={disabled || selectedMinutes >= MAX_MINUTES}
        onclick={() => stepMinutes(STEP_MINUTES)}
      >
        <Plus size={14} weight="bold" />
      </button>
    </div>
  </div>

  <div class="radial-presets-row">
    {#each QUICK_PRESETS as mins (mins)}
      <button
        type="button"
        class="filter-pill"
        class:active={selectedMinutes === mins && !(active && endOfTrack)}
        {disabled}
        onclick={() => { selectedMinutes = mins; }}
      >
        {mins}m
      </button>
    {/each}
    <button
      type="button"
      class="filter-pill"
      class:active={active && endOfTrack}
      {disabled}
      onclick={() => onApply(null, true)}
    >
      end of track
    </button>
  </div>

  <div class="radial-actions">
    <button
      type="button"
      class="primary-btn"
      style="flex: 1;"
      {disabled}
      onclick={() => onApply(selectedMinutes, false)}
    >
      {active ? `update (${selectedMinutes}m)` : `start ${selectedMinutes}m timer`}
    </button>
    {#if active}
      <button type="button" class="danger-btn" {disabled} onclick={onCancel}>
        cancel
      </button>
    {/if}
  </div>
</div>

<style>
  .radial-timer {
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 16px;
    border-radius: 26px;
    background:
      radial-gradient(ellipse 85% 65% at 50% 18%, rgba(var(--mote-brand-rgb, 78, 133, 107), 0.22) 0%, rgba(var(--mote-btn-rgb, 52, 97, 75), 0.16) 48%, rgba(12, 12, 14, 0.94) 100%);
    border: 1px solid rgba(var(--mote-accent-bright-rgb, 134, 199, 170), 0.26);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.32),
      inset 0 0 28px rgba(var(--mote-brand-rgb, 78, 133, 107), 0.10);
  }

  .radial-dial-stage {
    position: relative;
    display: grid;
    place-items: center;
    padding: 4px 0 0;
  }

  .radial-dial-svg {
    width: 240px;
    height: 176px;
    touch-action: none;
    cursor: pointer;
    outline: none;
  }

  .radial-dial-svg:focus-visible {
    outline: 1.5px solid rgba(255, 255, 255, 0.75);
    border-radius: var(--mote-radius);
  }

  .radial-center-controls {
    position: absolute;
    bottom: 20px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .radial-step-btn {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    border: 1px solid var(--mote-glass-border);
    background: var(--mote-glass-pill);
    box-shadow: inset 0 1px 1px rgba(255, 255, 255, 0.24);
    color: var(--mote-text-primary);
    display: grid;
    place-items: center;
    cursor: pointer;
  }

  .radial-step-btn:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .radial-readout {
    min-width: 78px;
    text-align: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
  }

  .radial-readout span {
    font-size: 11px;
    color: var(--mote-text-secondary);
    letter-spacing: 0.06em;
  }

  .radial-presets-row {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
  }

  .radial-presets-row :global(.filter-pill) {
    background: var(--mote-glass-pill);
    border-color: var(--mote-glass-border);
    color: var(--mote-text-primary);
  }

  .radial-presets-row :global(.filter-pill.active) {
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0) 58%),
      var(--mote-btn-bg);
    border-color: rgba(var(--mote-accent-bright-rgb), 0.38);
    color: var(--mote-btn-fg);
  }

  .radial-actions {
    display: flex;
    gap: 10px;
    margin-top: 2px;
  }

  :global(:root[data-theme='light']) .radial-timer {
    background:
      radial-gradient(ellipse 85% 65% at 50% 18%, rgba(var(--mote-brand-rgb, 78, 133, 107), 0.14) 0%, rgba(var(--mote-brand-rgb, 78, 133, 107), 0.04) 55%, rgba(255, 255, 255, 0.88) 100%);
    border-color: var(--mote-glass-border);
    box-shadow:
      inset 0 1.5px 1px #FFFFFF,
      0 8px 24px rgba(20, 24, 22, 0.08);
  }
</style>

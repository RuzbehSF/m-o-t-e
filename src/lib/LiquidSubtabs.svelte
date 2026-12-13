<script lang="ts" generics="T extends string">
  import { onMount } from 'svelte';
  import { createLiquidPillController, type LiquidPillAccentColors } from './liquid-pill';
  import { horizontalChoices } from './ui-actions';

  interface SubtabItem {
    id: T;
    label: string;
  }

  interface Props {
    items: readonly SubtabItem[];
    activeId: T;
    onSelect: (id: T) => void;
    tone?: 'light' | 'dark';
    accent?: LiquidPillAccentColors;
    motionReduced?: boolean;
    ariaLabel?: string;
  }

  let {
    items,
    activeId,
    onSelect,
    tone = 'dark',
    accent,
    motionReduced = false,
    ariaLabel = 'Categories',
  }: Props = $props();

  const activeIndex = $derived(Math.max(0, items.findIndex((item) => item.id === activeId)));
  const darkFactor = $derived(tone === 'dark' ? 1 : 0);

  let trackEl = $state<HTMLDivElement>();
  let canvasEl = $state<HTMLCanvasElement>();
  let dropEl = $state<HTMLSpanElement>();
  const itemEls: (HTMLButtonElement | undefined)[] = [];
  let glState = $state<'on' | 'off'>('on');

  const controller = createLiquidPillController({
    getTrackEl: () => trackEl,
    getCanvasEl: () => canvasEl,
    getDropEl: () => dropEl,
    getItemEl: (index) => itemEls[index],
    getItemCount: () => items.length,
    getActiveIndex: () => activeIndex,
    getDarkFactor: () => darkFactor,
    getAccentColors: () => accent ?? {
      pillLight0: [0.180, 0.345, 0.267],
      pillLight1: [0.345, 0.565, 0.459],
      pillRimL: [0.525, 0.780, 0.667],
      pillRimD: [0.455, 0.690, 0.576],
    },
    getReduceMotion: () => motionReduced,
    onGlChange: (next) => {
      glState = next;
    },
    onSelectIndex: (index) => {
      const target = items[index];
      if (target) onSelect(target.id);
    },
  });

  function handleTabClick(id: T) {
    if (controller.shouldIgnoreClick()) return;
    onSelect(id);
  }

  onMount(() => controller.mount());

  $effect(() => {
    void motionReduced;
    controller.syncReduceMotion();
  });

  $effect(() => {
    void activeIndex;
    if (trackEl) controller.measure(false);
  });

  $effect(() => {
    void darkFactor;
    void accent;
    controller.draw();
  });
</script>

<div class="library-subtabs" data-tone={tone} data-gl={glState} aria-label={ariaLabel}>
  <div
    class="subtabs-track"
    bind:this={trackEl}
    role="tablist"
    aria-label={ariaLabel}
    tabindex="-1"
    use:horizontalChoices
    onpointerdown={controller.onPointerDown}
    onpointermove={controller.onPointerMove}
    onpointerup={(e) => controller.finishSwipe(e, true)}
    onpointercancel={(e) => controller.finishSwipe(e, false)}
    onpointerleave={controller.onPointerLeave}
  >
    <span class="nimbus-glass" aria-hidden="true"></span>
    <canvas class="nimbus-water" bind:this={canvasEl} aria-hidden="true"></canvas>
    <span class="nimbus-drop" bind:this={dropEl} aria-hidden="true"></span>

    <div class="subtabs-grid" style:grid-template-columns={`repeat(${items.length}, minmax(0, 1fr))`}>
      {#each items as item, i (item.id)}
        {@const isActive = activeId === item.id}
        <button
          bind:this={itemEls[i]}
          type="button"
          role="tab"
          class="library-subtab"
          class:active={isActive}
          aria-selected={isActive}
          tabindex={isActive ? 0 : -1}
          onclick={() => handleTabClick(item.id)}
        >
          <span>{item.label}</span>
        </button>
      {/each}
    </div>
  </div>
</div>

<style>
  .library-subtabs {
    --s-fg-active: #F3F5F3;
    --s-fg-hover: #141816;
    --s-fg-soft: rgba(20, 24, 22, 0.62);
    user-select: none;
    -webkit-user-select: none;
    -webkit-tap-highlight-color: transparent;
  }
  .library-subtabs[data-tone='dark'] {
    --s-fg-active: #0B0D0C;
    --s-fg-hover: #E5EBE7;
    --s-fg-soft: rgba(229, 235, 231, 0.66);
  }

  .subtabs-track {
    position: relative;
    width: 100%;
    height: 100%;
    padding: 5px;
    box-sizing: border-box;
    touch-action: pan-y;
    isolation: isolate;
  }

  .nimbus-glass {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    z-index: -2;
    pointer-events: none;
    background: transparent;
  }

  .nimbus-water {
    position: absolute;
    left: -10px;
    top: -10px;
    z-index: -1;
    pointer-events: none;
    contain: strict;
    transform: translateZ(0);
  }
  .library-subtabs[data-gl='off'] .nimbus-water {
    display: none;
  }

  .nimbus-drop {
    display: none;
    position: absolute;
    top: 5px;
    bottom: 5px;
    left: 0;
    border-radius: 999px;
    z-index: -1;
    pointer-events: none;
    will-change: transform, width;
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.28), rgba(255, 255, 255, 0) 55%),
      linear-gradient(180deg, var(--mote-brand, #4E856B) 0%, var(--mote-btn-bg, #34614B) 100%);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.44),
      inset 0 -2px 6px rgba(11, 13, 12, 0.22),
      inset 0 0 0 1px rgba(var(--mote-accent-bright-rgb, 134, 199, 170), 0.36),
      0 6px 16px -6px rgba(var(--mote-btn-rgb, 52, 97, 75), 0.42);
  }
  .library-subtabs[data-tone='dark'] .nimbus-drop {
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.98), rgba(255, 255, 255, 0) 58%),
      linear-gradient(180deg, #F3F5F3 0%, #DCE4DF 100%);
    box-shadow:
      inset 0 1px 1px #FFFFFF,
      inset 0 -2px 5px rgba(var(--mote-brand-rgb, 78, 133, 107), 0.18),
      inset 0 0 0 1px rgba(255, 255, 255, 0.85),
      0 6px 16px -6px rgba(0, 0, 0, 0.52);
  }
  .library-subtabs[data-gl='off'] .nimbus-drop {
    display: block;
  }

  .subtabs-grid {
    position: relative;
    z-index: 1;
    display: grid;
    align-items: center;
    width: 100%;
    height: 100%;
  }

  .library-subtab {
    position: relative;
    z-index: 2;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    min-height: 36px;
    padding: 0 6px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: var(--s-fg-soft);
    contain: layout style;
    font-size: 12.5px;
    font-weight: 500;
    letter-spacing: 0.04em;
    text-transform: lowercase;
    cursor: pointer;
    outline: none;
    -webkit-tap-highlight-color: transparent;
    transition:
      color 0.25s ease,
      transform var(--mote-duration-tap) var(--mote-ease-decel);
  }
  .library-subtab:active {
    transform: scale(0.96);
  }
  .library-subtab.active {
    color: var(--s-fg-active);
    font-weight: 600;
  }
  .library-subtab:not(.active):hover {
    color: var(--s-fg-hover);
  }
  .library-subtab:focus-visible {
    outline: 2px solid var(--mote-accent, #74B093);
    outline-offset: -3px;
  }

  @media (prefers-reduced-motion: reduce) {
    .library-subtab {
      transition: none !important;
    }
  }
</style>

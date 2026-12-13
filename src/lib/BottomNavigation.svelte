<script lang="ts">
  import { onMount } from 'svelte';
  import { House, MagnifyingGlass, MusicNote } from 'phosphor-svelte';
  import { createLiquidPillController, type LiquidPillAccentColors } from './liquid-pill';
  import { horizontalChoices } from './ui-actions';

  export type Tab = 'Home' | 'Library' | 'Search';
  type NimbusFx = 'glow' | 'drop' | 'pop';

  interface Props {
    activeTab: Tab;
    onSelect: (tab: Tab) => void;
    tone?: 'light' | 'dark';
    accent?: LiquidPillAccentColors;
    motionReduced?: boolean;
  }

  let { activeTab, onSelect, tone = 'dark', accent, motionReduced = false }: Props = $props();

  const navItems: readonly { name: Tab; icon: typeof House; fx: NimbusFx }[] = [
    { name: 'Home', icon: House, fx: 'glow' },
    { name: 'Library', icon: MusicNote, fx: 'drop' },
    { name: 'Search', icon: MagnifyingGlass, fx: 'pop' },
  ];

  const activeIndex = $derived(Math.max(0, navItems.findIndex((item) => item.name === activeTab)));
  const darkFactor = $derived(tone === 'dark' ? 1 : 0);

  let trackEl = $state<HTMLDivElement>();
  let canvasEl = $state<HTMLCanvasElement>();
  let dropEl = $state<HTMLSpanElement>();
  const itemEls: (HTMLButtonElement | undefined)[] = [];

  let glState = $state<'on' | 'off'>('on');
  let fxState = $state<{ index: number; seq: number }>({ index: -1, seq: 0 });
  let fxTimer: ReturnType<typeof setTimeout> | null = null;
  let fxFrame = 0;

  function triggerFx(index: number) {
    if (fxFrame) cancelAnimationFrame(fxFrame);
    if (fxTimer) clearTimeout(fxTimer);
    const nextSeq = fxState.seq + 1;
    // Briefly clear data-fx for 1 animation frame so CSS @keyframes restart reliably on repeated/rapid taps
    fxState = { index: -1, seq: nextSeq };
    fxFrame = requestAnimationFrame(() => {
      fxFrame = 0;
      fxState = { index, seq: nextSeq };
    });
    fxTimer = setTimeout(() => {
      fxState = { index: -1, seq: nextSeq };
    }, 950);
  }

  const controller = createLiquidPillController({
    getTrackEl: () => trackEl,
    getCanvasEl: () => canvasEl,
    getDropEl: () => dropEl,
    getItemEl: (index) => itemEls[index],
    getItemCount: () => navItems.length,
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
      triggerFx(index);
      onSelect(navItems[index].name);
    },
  });

  function handleTabClick(name: Tab, index: number) {
    if (controller.shouldIgnoreClick()) return;
    triggerFx(index);
    onSelect(name);
  }

  onMount(() => {
    const cleanup = controller.mount();
    return () => {
      if (fxFrame) cancelAnimationFrame(fxFrame);
      if (fxTimer) clearTimeout(fxTimer);
      cleanup();
    };
  });

  $effect(() => {
    void motionReduced;
    controller.syncReduceMotion();
  });

  $effect(() => {
    // Re-measure when activeTab changes
    void activeIndex;
    if (trackEl) controller.measure(false);
  });

  $effect(() => {
    // Redraw immediately when theme tone or accent switches
    void darkFactor;
    void accent;
    controller.draw();
  });
</script>

<nav class="bottom-nav nimbus-nav" data-tone={tone} data-gl={glState} aria-label="Main navigation">
  <div
    class="nav-track"
    bind:this={trackEl}
    role="tablist"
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

    <div class="nav-tabs-grid">
      {#each navItems as item, i (item.name)}
        {@const isActive = activeTab === item.name}
        {@const playingFx = !motionReduced && fxState.index === i}
        <button
          bind:this={itemEls[i]}
          type="button"
          role="tab"
          class="nav-tab nimbus-item"
          class:active={isActive}
          aria-label={item.name}
          aria-selected={isActive}
          aria-current={isActive ? 'page' : undefined}
          tabindex={isActive ? 0 : -1}
          onclick={() => handleTabClick(item.name, i)}
        >
          <span class="tab-icon-wrap" aria-hidden="true">
            <span class="nv-ico" data-fx={playingFx ? item.fx : undefined}>
              <item.icon size={19} weight={isActive ? 'bold' : 'regular'} />
            </span>
          </span>
          <span class="tab-label" aria-hidden="true">{item.name.toLowerCase()}</span>
        </button>
      {/each}
    </div>
  </div>
</nav>

<style>
  .nimbus-nav {
    --n-tint: rgba(255, 255, 255, 0.14);
    --n-fg-active: #F3F5F3;
    --n-fg-hover: #141816;
    --n-fg-soft: rgba(20, 24, 22, 0.62);
    --n-rim: rgba(255, 255, 255, 0.72);
    position: relative;
    isolation: isolate;
    user-select: none;
    -webkit-user-select: none;
    -webkit-tap-highlight-color: transparent;
  }
  .nimbus-nav[data-tone='dark'] {
    --n-tint: rgba(11, 13, 12, 0.28);
    --n-fg-active: #0B0D0C;
    --n-fg-hover: #E5EBE7;
    --n-fg-soft: rgba(229, 235, 231, 0.66);
    --n-rim: rgba(229, 235, 231, 0.24);
  }

  .nav-track {
    position: relative;
    width: 100%;
    height: 100%;
    padding: 6px;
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
  .nimbus-nav[data-gl='off'] .nimbus-water {
    display: none;
  }

  .nimbus-drop {
    display: none;
    position: absolute;
    top: 6px;
    bottom: 6px;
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
  .nimbus-nav[data-tone='dark'] .nimbus-drop {
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.98), rgba(255, 255, 255, 0) 58%),
      linear-gradient(180deg, #F3F5F3 0%, #DCE4DF 100%);
    box-shadow:
      inset 0 1px 1px #FFFFFF,
      inset 0 -2px 5px rgba(var(--mote-brand-rgb, 78, 133, 107), 0.18),
      inset 0 0 0 1px rgba(255, 255, 255, 0.85),
      0 6px 16px -6px rgba(0, 0, 0, 0.52);
  }
  .nimbus-nav[data-gl='off'] .nimbus-drop {
    display: block;
  }

  .nav-tabs-grid {
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: center;
    width: 100%;
    height: 100%;
  }

  .nav-tab {
    position: relative;
    z-index: 2;
    display: flex;
    flex-direction: row;
    align-items: center;
    justify-content: center;
    gap: 7px;
    width: 100%;
    height: 100%;
    margin: 0;
    padding: 0 10px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: var(--n-fg-soft);
    contain: layout style;
    cursor: pointer;
    outline: none;
    -webkit-tap-highlight-color: transparent;
    transition:
      color 0.18s ease,
      transform var(--mote-duration-tap) var(--mote-ease-decel);
  }
  .nav-tab:active {
    transform: scale(0.96);
  }
  .nav-tab.active {
    color: var(--n-fg-active);
  }
  .nav-tab:not(.active):hover {
    color: var(--n-fg-hover);
  }
  :global(:root[data-theme='light']) .nav-tab.active {
    color: #F3F5F3;
  }
  :global(:root[data-theme='light']) .nav-tab:not(.active) {
    color: rgba(20, 24, 22, 0.62);
  }

  .nav-tab:focus-visible {
    outline: 2px solid var(--mote-accent, #74B093);
    outline-offset: -3px;
  }

  .tab-icon-wrap {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: 20px;
    height: 20px;
    flex: none;
    transition: transform 0.3s cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  .nv-ico {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: 20px;
    height: 20px;
    will-change: transform;
  }
  .nav-tab.active .tab-icon-wrap {
    transform: translateY(-1px) scale(1.06);
  }

  .tab-label {
    font-size: 12.5px;
    font-weight: 600;
    letter-spacing: 0.02em;
    line-height: 1;
    white-space: nowrap;
    pointer-events: none;
  }

  /* Nimbus per-icon micro-animations */
  .nv-ico[data-fx='pop'] {
    animation: nvPop 0.5s cubic-bezier(0.3, 1.6, 0.5, 1) both;
  }
  @keyframes nvPop {
    0% {
      transform: scale(0.72);
    }
    60% {
      transform: scale(1.18);
    }
    100% {
      transform: none;
    }
  }

  .nv-ico[data-fx='glow'] {
    animation: nvHop 0.78s cubic-bezier(0.3, 1.4, 0.5, 1) both;
    transform-origin: 50% 100%;
  }
  @keyframes nvHop {
    0% {
      transform: none;
    }
    30% {
      transform: translateY(-5px) scale(1.04, 0.96);
    }
    55% {
      transform: translateY(0) scale(1.12, 0.88);
    }
    75% {
      transform: translateY(-2px) scale(0.98, 1.04);
    }
    100% {
      transform: none;
    }
  }

  .nv-ico[data-fx='drop'] {
    animation: nvDrop 0.9s cubic-bezier(0.4, 0, 0.3, 1) both;
    transform-origin: 50% 100%;
  }
  @keyframes nvDrop {
    0% {
      transform: none;
    }
    26% {
      transform: translateY(-10px) scale(0.9, 1.12);
    }
    46% {
      transform: translateY(3px) scale(1.25, 0.72);
    }
    64% {
      transform: translateY(-2px) scale(0.94, 1.06);
    }
    82% {
      transform: translateY(0) scale(1.03, 0.98);
    }
    100% {
      transform: none;
    }
  }
  .nv-ico[data-fx='drop']::before,
  .nv-ico[data-fx='drop']::after {
    content: '';
    position: absolute;
    bottom: 0;
    left: 50%;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: currentColor;
    opacity: 0;
    will-change: transform, opacity;
    pointer-events: none;
  }
  .nv-ico[data-fx='drop']::before {
    animation: nvSplashL 0.9s ease-out both;
  }
  .nv-ico[data-fx='drop']::after {
    animation: nvSplashR 0.9s ease-out both;
  }
  @keyframes nvSplashL {
    0%,
    44% {
      opacity: 0;
      transform: none;
    }
    50% {
      opacity: 0.9;
      transform: translate(-5px, -6px);
    }
    75%,
    100% {
      opacity: 0;
      transform: translate(-11px, 1px) scale(0.4);
    }
  }
  @keyframes nvSplashR {
    0%,
    44% {
      opacity: 0;
      transform: none;
    }
    50% {
      opacity: 0.9;
      transform: translate(5px, -7px);
    }
    75%,
    100% {
      opacity: 0;
      transform: translate(12px, 1px) scale(0.4);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .nv-ico,
    .nv-ico::before,
    .nv-ico::after {
      animation: none !important;
      transition: none !important;
    }
  }
</style>

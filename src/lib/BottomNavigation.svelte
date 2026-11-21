<script lang="ts">
  import { House, MagnifyingGlass, MusicNote } from 'phosphor-svelte';
  import { horizontalChoices } from './ui-actions';

  export type Tab = 'Home' | 'Library' | 'Search';

  interface Props {
    activeTab: Tab;
    onSelect: (tab: Tab) => void;
  }

  let { activeTab, onSelect }: Props = $props();

  const navItems = [
    { name: 'Home' as const, icon: House },
    { name: 'Library' as const, icon: MusicNote },
    { name: 'Search' as const, icon: MagnifyingGlass },
  ];

  const activeIndex = $derived(Math.max(0, navItems.findIndex(item => item.name === activeTab)));

  let trackEl = $state<HTMLDivElement>();
  let dragging = $state(false);
  let dragIndex = $state(0);
  let pointerId = -1;
  let startX = 0;
  let startY = 0;
  let startIndex = 0;
  let startTime = 0;
  let lastNotifiedIndex = -1;
  let suppressClickUntil = 0;

  function clampIndex(value: number): number {
    return Math.min(navItems.length - 1, Math.max(0, value));
  }

  function onPointerDown(event: PointerEvent) {
    if (event.button > 0 || !trackEl) return;
    pointerId = event.pointerId;
    startX = event.clientX;
    startY = event.clientY;
    startIndex = activeIndex;
    lastNotifiedIndex = activeIndex;
    startTime = performance.now();
    dragging = false;
    dragIndex = activeIndex;
  }

  function onPointerMove(event: PointerEvent) {
    if (event.pointerId !== pointerId || !trackEl) return;
    const dx = event.clientX - startX;
    const dy = event.clientY - startY;

    if (!dragging) {
      if (Math.abs(dx) < 8 || Math.abs(dx) <= Math.abs(dy)) return;
      dragging = true;
      try { trackEl.setPointerCapture(event.pointerId); } catch {}
    }

    const tabWidth = trackEl.getBoundingClientRect().width / navItems.length;
    if (tabWidth <= 0) return;

    const nextDragIndex = clampIndex(startIndex + dx / tabWidth);
    dragIndex = nextDragIndex;

    const hoveredIndex = Math.round(nextDragIndex);
    if (hoveredIndex !== lastNotifiedIndex) {
      lastNotifiedIndex = hoveredIndex;
      onSelect(navItems[hoveredIndex].name);
    }
  }

  function finishSwipe(event: PointerEvent, commit: boolean) {
    if (event.pointerId !== pointerId) return;
    if (trackEl?.hasPointerCapture(event.pointerId)) {
      try { trackEl.releasePointerCapture(event.pointerId); } catch {}
    }

    const wasDragging = dragging;
    const dx = event.clientX - startX;
    const elapsed = Math.max(1, performance.now() - startTime);
    const velocity = Math.abs(dx) / elapsed;

    dragging = false;
    pointerId = -1;

    if (!wasDragging) return;
    suppressClickUntil = performance.now() + 180;

    if (commit) {
      let targetIndex = Math.round(dragIndex);
      if (targetIndex === startIndex && (Math.abs(dx) > 22 || velocity > 0.35)) {
        targetIndex = clampIndex(startIndex + (dx > 0 ? 1 : -1));
      }
      if (navItems[targetIndex].name !== activeTab) {
        onSelect(navItems[targetIndex].name);
      }
    }
  }

  function handleTabClick(name: Tab) {
    if (performance.now() < suppressClickUntil) return;
    onSelect(name);
  }

  const pillIndex = $derived(dragging ? dragIndex : activeIndex);
</script>

<nav class="bottom-nav" aria-label="Main navigation">
  <div
    class="nav-track"
    bind:this={trackEl}
    role="tablist"
    tabindex="-1"
    use:horizontalChoices
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={(e) => finishSwipe(e, true)}
    onpointercancel={(e) => finishSwipe(e, false)}
  >
    <span
      class="nav-indicator-slot"
      class:dragging
      style:transform={`translateX(${pillIndex * 100}%)`}
      aria-hidden="true"
    >
      <span class="nav-active-pill"></span>
    </span>
    <div class="nav-tabs-grid">
      {#each navItems as item (item.name)}
        {@const isActive = activeTab === item.name}
        <button
          type="button"
          role="tab"
          class="nav-tab"
          class:active={isActive}
          aria-label={item.name}
          aria-selected={isActive}
          aria-current={isActive ? 'page' : undefined}
          tabindex={isActive ? 0 : -1}
          onclick={() => handleTabClick(item.name)}
        >
          <span class="tab-icon-wrap" aria-hidden="true">
            <item.icon size={19} weight={isActive ? 'bold' : 'regular'} />
          </span>
          <span class="tab-label" aria-hidden="true">{item.name.toLowerCase()}</span>
        </button>
      {/each}
    </div>
  </div>
</nav>

<style>
  .bottom-nav {
    position: relative;
    z-index: 3;
    width: 100%;
    height: 66px;
    padding: 0 6px;
    display: flex;
    align-items: center;
    justify-content: center;
    box-sizing: border-box;
  }
  .nav-track {
    position: relative;
    width: 100%;
    height: 100%;
    touch-action: pan-y;
    user-select: none;
  }
  .nav-tabs-grid {
    position: relative;
    z-index: 2;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: center;
    width: 100%;
    height: 100%;
  }
  .nav-indicator-slot {
    position: absolute;
    inset: 0 auto 0 0;
    width: calc(100% / 3);
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
    z-index: 1;
    transition: transform var(--mote-duration-nav) var(--mote-ease-inout);
  }
  .nav-indicator-slot.dragging {
    transition: none;
  }
  .nav-active-pill {
    width: calc(100% - 14px);
    max-width: 112px;
    height: 40px;
    border-radius: 999px;
    background: var(--mote-text-primary);
  }
  .nav-tab {
    position: relative;
    z-index: 2;
    display: flex;
    flex-direction: row;
    align-items: center;
    justify-content: center;
    gap: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    padding: 0 8px;
    border: 0;
    background: transparent;
    color: var(--mote-text-secondary);
    cursor: pointer;
    outline: none;
    -webkit-tap-highlight-color: transparent;
    transition:
      color var(--mote-duration-nav) var(--mote-ease-inout),
      gap var(--mote-duration-nav) var(--mote-ease-inout),
      transform var(--mote-duration-tap) var(--mote-ease-decel);
  }
  .nav-tab:active {
    transform: scale(0.96);
  }
  .nav-tab.active {
    gap: 6px;
    color: var(--mote-bg);
  }
  .tab-icon-wrap {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    flex: none;
    transition: color var(--mote-duration-nav) var(--mote-ease-inout);
  }
  .tab-label {
    max-width: 0;
    opacity: 0;
    overflow: hidden;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.04em;
    line-height: 1;
    white-space: nowrap;
    pointer-events: none;
    transition:
      max-width var(--mote-duration-nav) var(--mote-ease-inout),
      opacity var(--mote-duration-nav) var(--mote-ease-inout);
  }
  .nav-tab.active .tab-label {
    max-width: 64px;
    opacity: 1;
  }
  .nav-tab:focus-visible {
    outline: 1.5px solid rgba(220, 196, 165, 0.55);
    outline-offset: -6px;
    border-radius: 12px;
  }
</style>

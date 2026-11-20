<script lang="ts">
  import { Books, House, MagnifyingGlass } from 'phosphor-svelte';
  import { tick } from 'svelte';
  import { horizontalChoices } from './ui-actions';

  export type Tab = 'Home' | 'Library' | 'Search';

  interface Props {
    activeTab: Tab;
    onSelect: (tab: Tab) => void;
  }

  let { activeTab, onSelect }: Props = $props();

  const navItems = [
    { name: 'Home' as const, icon: House },
    { name: 'Library' as const, icon: Books },
    { name: 'Search' as const, icon: MagnifyingGlass },
  ];

  const activeIndex = $derived(Math.max(0, navItems.findIndex(item => item.name === activeTab)));
  let track = $state<HTMLDivElement>();
  let indicatorLeft = $state(0);

  async function updateIndicator() {
    await tick();
    if (!track) return;
    const buttons = track.querySelectorAll<HTMLButtonElement>('.nav-tab');
    const activeBtn = buttons[activeIndex];
    if (!activeBtn) return;
    indicatorLeft = activeBtn.offsetLeft + activeBtn.offsetWidth / 2 - 11;
  }

  $effect(() => {
    activeIndex;
    void updateIndicator();
  });
</script>

<nav class="bottom-nav" aria-label="Main navigation">
  <div class="nav-track" role="tablist" bind:this={track} use:horizontalChoices>
    <span
      class="nav-active-indicator"
      style:transform={`translateX(${indicatorLeft}px)`}
      aria-hidden="true"
    ></span>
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
        onclick={() => onSelect(item.name)}
      >
        <span class="tab-icon-wrap" aria-hidden="true">
          <item.icon size={22} weight="regular" />
        </span>
        <span class="tab-label">{item.name}</span>
      </button>
    {/each}
  </div>
</nav>

<svelte:window onresize={updateIndicator} />

<style>
  .bottom-nav {
    position: fixed;
    bottom: 0;
    left: 50%;
    transform: translateX(-50%);
    width: 100%;
    max-width: 640px;
    height: calc(68px + env(safe-area-inset-bottom));
    padding: 0 20px env(safe-area-inset-bottom);
    background: var(--mote-bg);
    border-top: 1px solid var(--mote-border);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 40;
    box-sizing: border-box;
  }
  .nav-track {
    position: relative;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: center;
    width: 100%;
    max-width: 440px;
    height: 100%;
  }
  .nav-active-indicator {
    position: absolute;
    bottom: 6px;
    left: 0;
    width: 22px;
    height: 2px;
    border-radius: 1px;
    background: var(--mote-accent);
    pointer-events: none;
    transition: transform var(--mote-duration-nav) var(--mote-ease-inout);
  }
  .nav-tab {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    height: 54px;
    min-width: 64px;
    margin: 0 auto;
    padding: 4px 12px 8px;
    border: 0;
    border-radius: var(--mote-radius-sm);
    background: transparent;
    color: var(--mote-text-disabled);
    cursor: pointer;
    outline: none;
    -webkit-tap-highlight-color: transparent;
    transition:
      color var(--mote-duration-nav) var(--mote-ease-inout),
      transform var(--mote-duration-tap) var(--mote-ease-decel);
  }
  .nav-tab.active {
    color: var(--mote-text-primary);
  }
  .tab-icon-wrap {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    transition: transform var(--mote-duration-nav) var(--mote-ease-inout);
  }
  .nav-tab.active .tab-icon-wrap {
    transform: scale(1.04);
  }
  .tab-label {
    font-size: 11px;
    font-weight: 400;
    letter-spacing: 0.04em;
    line-height: 1;
  }
  .nav-tab.active .tab-label {
    font-weight: 500;
  }
  .nav-tab:focus-visible {
    outline: 2px solid var(--mote-text-primary);
    outline-offset: 2px;
  }
</style>

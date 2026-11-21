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
</script>

<nav class="bottom-nav" aria-label="Main navigation">
  <div class="nav-track" role="tablist" use:horizontalChoices>
    <span
      class="nav-active-pill"
      style:transform={`translateX(${activeIndex * 100}%)`}
      aria-hidden="true"
    ></span>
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
          onclick={() => onSelect(item.name)}
        >
          <span class="tab-icon-wrap" aria-hidden="true">
            <item.icon size={20} weight="regular" />
          </span>
          <span class="tab-label">{item.name.toLowerCase()}</span>
        </button>
      {/each}
    </div>
  </div>
</nav>

<style>
  .bottom-nav {
    position: fixed;
    bottom: calc(12px + env(safe-area-inset-bottom));
    left: 50%;
    transform: translateX(-50%);
    width: calc(100% - 32px);
    max-width: 608px;
    height: 60px;
    padding: 4px;
    background: var(--mote-surface);
    border: 1px solid var(--mote-border);
    border-radius: 999px;
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 40;
    box-sizing: border-box;
  }
  .nav-track {
    position: relative;
    width: 100%;
    height: 100%;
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
  .nav-active-pill {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: calc(100% / 3);
    border-radius: 999px;
    background: var(--mote-text-primary);
    border: 1px solid var(--mote-text-primary);
    pointer-events: none;
    z-index: 0;
    transition: transform var(--mote-duration-nav) var(--mote-ease-inout);
  }
  .nav-tab {
    position: relative;
    z-index: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    width: 100%;
    height: 100%;
    margin: 0;
    padding: 4px 10px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: var(--mote-text-disabled);
    cursor: pointer;
    outline: none;
    -webkit-tap-highlight-color: transparent;
    transition:
      color var(--mote-duration-nav) var(--mote-ease-inout),
      transform var(--mote-duration-tap) var(--mote-ease-decel);
  }
  .nav-tab:active {
    transform: scale(0.97);
  }
  .nav-tab.active {
    color: var(--mote-bg);
  }
  .tab-icon-wrap {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    transition:
      transform var(--mote-duration-nav) var(--mote-ease-inout),
      color var(--mote-duration-nav) var(--mote-ease-inout);
  }
  .nav-tab.active .tab-icon-wrap {
    color: var(--mote-bg);
    transform: translateY(-0.5px);
  }
  .tab-label {
    font-size: 11px;
    font-weight: 400;
    letter-spacing: 0.05em;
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

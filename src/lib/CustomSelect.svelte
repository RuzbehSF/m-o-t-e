<script lang="ts">
  import { tick } from 'svelte';
  import { CaretDown, Check } from 'phosphor-svelte';
  import type { Component } from 'svelte';

  export interface SelectOption {
    value: string;
    label: string;
    icon?: Component<any>;
  }

  interface Props {
    value: string;
    options: SelectOption[];
    placeholder?: string;
    label?: string;
    icon?: Component<any>;
    disabled?: boolean;
    align?: 'right' | 'left';
    width?: string;
    compact?: boolean;
    onChange: (value: string) => void;
  }

  let {
    value,
    options,
    placeholder = 'Select…',
    label,
    icon: LeadIcon,
    disabled = false,
    align = 'right',
    width,
    compact = false,
    onChange
  }: Props = $props();

  let isOpen = $state(false);
  let containerEl = $state<HTMLDivElement | null>(null);
  let triggerElement = $state<HTMLButtonElement | null>(null);
  let optionButtons: HTMLButtonElement[] = [];
  let activeIndex = $state(0);
  let typeahead = '';
  let lastTypedAt = 0;
  let menuElement = $state<HTMLDivElement | null>(null);
  let menuPositioned = $state(false);
  let opensAbove = $state(false);

  function positionMenu() {
    if (!isOpen || !menuElement || !containerEl || !triggerElement) return;
    const visual = window.visualViewport;
    const edge = {
      left: (visual?.offsetLeft ?? 0) + 8,
      top: (visual?.offsetTop ?? 0) + 8,
      right: (visual?.offsetLeft ?? 0) + (visual?.width ?? document.documentElement.clientWidth) - 8,
      bottom: (visual?.offsetTop ?? 0) + (visual?.height ?? window.innerHeight) - 8,
    };
    // Inline menus must also stay inside any scrolling sheet that clips them.
    for (let parent = containerEl.parentElement; parent && parent !== document.body; parent = parent.parentElement) {
      const style = getComputedStyle(parent);
      const bounds = parent.getBoundingClientRect();
      if (/(auto|scroll|hidden|clip)/.test(style.overflowX)) {
        edge.left = Math.max(edge.left, bounds.left + parent.clientLeft + 4);
        edge.right = Math.min(edge.right, bounds.left + parent.clientLeft + parent.clientWidth - 4);
      }
      if (/(auto|scroll|hidden|clip)/.test(style.overflowY)) {
        edge.top = Math.max(edge.top, bounds.top + parent.clientTop + 4);
        edge.bottom = Math.min(edge.bottom, bounds.top + parent.clientTop + parent.clientHeight - 4);
      }
    }
    const trigger = triggerElement.getBoundingClientRect();
    if (trigger.bottom <= edge.top || trigger.top >= edge.bottom || trigger.right <= edge.left || trigger.left >= edge.right) {
      isOpen = false;
      return;
    }
    const container = containerEl.getBoundingClientRect();
    const availableWidth = Math.max(0, edge.right - edge.left);
    const naturalWidth = width === '100%' ? trigger.width : Math.max(trigger.width, compact ? 140 : 170, menuElement.scrollWidth);
    const menuWidth = Math.min(naturalWidth, availableWidth, 360);
    menuElement.style.minWidth = '0';
    menuElement.style.width = `${menuWidth}px`;
    const below = Math.max(0, edge.bottom - trigger.bottom - 6);
    const above = Math.max(0, trigger.top - edge.top - 6);
    const desiredHeight = Math.min(280, menuElement.scrollHeight);
    opensAbove = below < desiredHeight && above > below;
    menuElement.style.maxHeight = `${Math.min(280, opensAbove ? above : below)}px`;
    const height = menuElement.getBoundingClientRect().height;
    const preferredLeft = align === 'left' ? trigger.left : trigger.right - menuWidth;
    const left = Math.max(edge.left, Math.min(edge.right - menuWidth, preferredLeft));
    menuElement.style.right = 'auto';
    menuElement.style.left = `${left - container.left}px`;
    menuElement.style.top = `${(opensAbove ? trigger.top - height - 6 : trigger.bottom + 6) - container.top}px`;
    menuPositioned = true;
  }

  const selectedOption = $derived(options.find(o => o.value === value));
  const displayText = $derived(selectedOption ? selectedOption.label : placeholder);
  function focusActiveOption() {
    const option = optionButtons[activeIndex];
    if (!isOpen || !option || !menuElement) return;
    option.focus({ preventScroll: true });
    const bounds = option.getBoundingClientRect();
    const viewport = menuElement.getBoundingClientRect();
    if (bounds.top < viewport.top + 6) menuElement.scrollTop += bounds.top - viewport.top - 6;
    else if (bounds.bottom > viewport.bottom - 6) menuElement.scrollTop += bounds.bottom - viewport.bottom + 6;
  }

  async function toggleOpen() {
    if (disabled || !options.length) return;
    if (isOpen) {
      isOpen = false;
      return;
    }
    isOpen = true;
    const selectedIndex = options.findIndex((option) => option.value === value);
    activeIndex = selectedIndex >= 0 ? selectedIndex : 0;
    await tick();
    if (isOpen) { positionMenu(); focusActiveOption(); }
  }

  function handleSelect(optionValue: string) {
    if (optionValue !== value) {
      onChange(optionValue);
    }
    isOpen = false;
    triggerElement?.focus();
  }

  function handleClickOutside(event: MouseEvent) {
    if (containerEl && !containerEl.contains(event.target as Node)) {
      isOpen = false;
    }
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (disabled) return;
    if (event.key === 'Escape' && isOpen) {
      event.preventDefault();
      event.stopPropagation();
      isOpen = false;
      triggerElement?.focus();
      return;
    }
    if (!isOpen) {
      if (event.key === 'Enter' || event.key === ' ' || event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        event.preventDefault();
        void toggleOpen();
      }
      return;
    }
    if (!options.length) return;
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      const direction = event.key === 'ArrowDown' ? 1 : -1;
      activeIndex = (activeIndex + direction + options.length) % options.length;
      focusActiveOption();
    } else if (event.key === 'Home' || event.key === 'End') {
      event.preventDefault();
      activeIndex = event.key === 'Home' ? 0 : options.length - 1;
      focusActiveOption();
    } else if (event.key.length === 1 && event.key !== ' ' && !event.ctrlKey && !event.metaKey && !event.altKey) {
      const now = Date.now();
      typeahead = now - lastTypedAt > 700 ? event.key : typeahead + event.key;
      lastTypedAt = now;
      const search = typeahead.toLocaleLowerCase();
      const match = options.findIndex(option => option.label.toLocaleLowerCase().startsWith(search));
      if (match >= 0) { event.preventDefault(); activeIndex = match; focusActiveOption(); }
    }
  }

  function handleFocusOut(event: FocusEvent) {
    if (!(event.relatedTarget instanceof Node) || !containerEl?.contains(event.relatedTarget)) isOpen = false;
  }

  $effect(() => {
    if (isOpen) {
      document.addEventListener('click', handleClickOutside, true);
      return () => document.removeEventListener('click', handleClickOutside, true);
    }
  });
  $effect(() => { if (disabled) isOpen = false; });
  $effect(() => {
    if (!isOpen) { menuPositioned = false; return; }
    let disposed = false;
    let frame = 0;
    const schedule = (event?: Event) => {
      if (event?.target instanceof Node && menuElement?.contains(event.target)) return;
      if (!frame) frame = requestAnimationFrame(() => { frame = 0; if (!disposed) positionMenu(); });
    };
    void tick().then(() => { if (!disposed) schedule(); });
    const observer = new ResizeObserver(() => schedule());
    if (triggerElement) observer.observe(triggerElement);
    window.addEventListener('resize', schedule);
    document.addEventListener('scroll', schedule, true);
    window.visualViewport?.addEventListener('resize', schedule);
    window.visualViewport?.addEventListener('scroll', schedule);
    return () => {
      disposed = true; cancelAnimationFrame(frame); observer.disconnect();
      window.removeEventListener('resize', schedule);
      document.removeEventListener('scroll', schedule, true);
      window.visualViewport?.removeEventListener('resize', schedule);
      window.visualViewport?.removeEventListener('scroll', schedule);
    };
  });
</script>

<div
  class="custom-select-container"
  class:full-width={width === '100%'}
  style={width ? `width: ${width};` : undefined}
  role="group"
  aria-label={label || displayText}
  onfocusout={handleFocusOut}
  bind:this={containerEl}
>
  <button
    type="button"
    class="custom-select-trigger"
    class:open={isOpen}
    class:disabled
    class:compact
    class:full-width={width === '100%'}
    bind:this={triggerElement}
    onkeydown={handleKeyDown}
    aria-haspopup="listbox"
    aria-expanded={isOpen}
    aria-label={label || displayText}
    {disabled}
    onclick={toggleOpen}
  >
    {#if LeadIcon}
      <span class="trigger-lead-icon" aria-hidden="true">
        <LeadIcon size={compact ? 13 : 15} />
      </span>
    {/if}
    <span class="trigger-label">{displayText}</span>
    <span class="trigger-chevron" class:rotated={isOpen} aria-hidden="true">
      <CaretDown size={compact ? 12 : 14} weight="bold" />
    </span>
  </button>

  {#if isOpen}
    <div
      class="custom-select-menu"
      bind:this={menuElement}
      class:opens-above={opensAbove}
      style:visibility={menuPositioned ? 'visible' : 'hidden'}
      class:compact
      class:align-left={align === 'left'}
      class:full-width={width === '100%'}
      role="listbox"
      tabindex="-1"
      aria-label={label || displayText}
    >
      {#each options as option, index (option.value)}
        {@const isSelected = option.value === value}
        <button
          type="button"
          class="custom-select-item"
          class:selected={isSelected}
          class:compact
          bind:this={optionButtons[index]}
          onkeydown={handleKeyDown}
          role="option"
          aria-selected={isSelected}
          tabindex={index === activeIndex ? 0 : -1}
          onclick={() => handleSelect(option.value)}
        >
          {#if option.icon}
            <span class="item-icon" aria-hidden="true">
              <option.icon size={compact ? 13 : 15} weight="light" />
            </span>
          {/if}
          <span class="item-text">{option.label}</span>
          {#if isSelected}
            <span class="item-check" aria-hidden="true">
              <Check size={compact ? 12 : 14} weight="bold" />
            </span>
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .custom-select-container {
    position: relative;
    display: inline-block;
    user-select: none;
    vertical-align: middle;
  }
  .custom-select-container.full-width {
    display: block;
    width: 100%;
  }
  .custom-select-trigger {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 36px;
    padding: 0 13px 0 12px;
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.18), rgba(255, 255, 255, 0) 60%),
      rgba(130, 190, 255, 0.10);
    border: 1px solid rgba(185, 225, 255, 0.24);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.32),
      inset 0 -1px 3px rgba(0, 140, 255, 0.14);
    border-radius: 999px;
    color: var(--mote-text-primary);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    outline: none;
    transition: background-color 0.14s ease, border-color 0.14s ease, transform 0.12s ease;
    white-space: nowrap;
    -webkit-tap-highlight-color: transparent;
  }
  .custom-select-trigger.compact {
    height: 30px;
    padding: 0 11px 0 11px;
    font-size: 12px;
  }
  .custom-select-trigger.full-width {
    width: 100%;
    justify-content: space-between;
  }
  .custom-select-trigger:active:not(:disabled) {
    transform: scale(0.985);
  }
  .custom-select-trigger.open {
    border-color: rgba(255, 255, 255, 0.34);
    background: rgba(255, 255, 255, 0.14);
  }
  .custom-select-trigger.disabled {
    opacity: 0.45;
    cursor: not-allowed;
    pointer-events: none;
  }
  .custom-select-trigger:focus-visible {
    outline: 2px solid var(--mote-text-primary);
    outline-offset: 2px;
  }
  .trigger-lead-icon {
    display: grid;
    place-items: center;
    color: var(--mote-text-secondary);
    flex-shrink: 0;
  }
  .trigger-label {
    flex: 1;
    text-align: left;
    letter-spacing: -0.01em;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .trigger-chevron {
    display: grid;
    place-items: center;
    color: var(--mote-text-disabled);
    transition: transform 0.16s cubic-bezier(0.2, 0, 0, 1), color 0.14s ease;
    flex-shrink: 0;
  }
  .trigger-chevron.rotated {
    transform: rotate(180deg);
    color: var(--mote-text-primary);
  }
  .custom-select-menu {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    z-index: 200;
    min-width: 176px;
    max-height: 280px;
    overflow-y: auto;
    padding: 6px;
    background:
      radial-gradient(120% 80% at 15% 0%, rgba(150, 215, 255, 0.14), rgba(150, 215, 255, 0) 60%),
      linear-gradient(155deg, rgba(16, 26, 48, 0.94) 0%, rgba(9, 15, 30, 0.98) 100%);
    border: 1px solid rgba(190, 228, 255, 0.28);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.44),
      inset 0 -1px 2px rgba(0, 140, 255, 0.16),
      0 20px 44px rgba(0, 12, 36, 0.68);
    border-radius: 20px;
    animation: selectMenuEnter 0.18s cubic-bezier(0.22, 1, 0.36, 1);
    transform-origin: top right;
    outline: none;
  }
  .custom-select-menu.compact {
    border-radius: var(--mote-radius-sm);
    padding: 4px;
    min-width: 140px;
  }
  .custom-select-menu.full-width {
    width: 100%;
    min-width: 100%;
  }
  .custom-select-menu.align-left {
    right: auto;
    left: 0;
    transform-origin: top left;
  }
  .custom-select-menu.opens-above { transform-origin: bottom center; }
  .custom-select-menu { overscroll-behavior: contain; }
  @keyframes selectMenuEnter {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.985);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
  .custom-select-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    width: 100%;
    min-height: 38px;
    padding: 8px 12px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    color: var(--mote-text-primary);
    font-size: 13px;
    font-weight: 400;
    text-align: left;
    cursor: pointer;
    transition: background-color 0.12s ease, color 0.12s ease;
    outline: none;
    -webkit-tap-highlight-color: transparent;
  }
  .custom-select-item.compact {
    min-height: 30px;
    padding: 5px 9px;
    font-size: 12px;
    border-radius: 8px;
  }
  .custom-select-item:hover,
  .custom-select-item:focus-visible {
    background: rgba(255, 255, 255, 0.12);
  }
  .custom-select-item:active {
    background: rgba(255, 255, 255, 0.16);
    transform: scale(0.98);
  }
  .custom-select-item.selected {
    font-weight: 500;
    color: var(--mote-accent);
    background: rgba(255, 255, 255, 0.1);
  }
  .item-icon {
    display: grid;
    place-items: center;
    color: var(--mote-text-secondary);
  }
  .item-text {
    flex: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .item-check {
    display: grid;
    place-items: center;
    color: var(--mote-accent);
    flex-shrink: 0;
  }
  :global(:root[data-theme='light']) .custom-select-trigger {
    background:
      radial-gradient(120% 140% at 30% 0%, rgba(255, 255, 255, 0.96), rgba(255, 255, 255, 0) 60%),
      rgba(220, 240, 255, 0.56);
    border-color: rgba(255, 255, 255, 0.94);
    box-shadow:
      inset 0 1px 1px #FFFFFF,
      0 4px 12px rgba(15, 38, 82, 0.06);
  }
  :global(:root[data-theme='light']) .custom-select-menu {
    background:
      radial-gradient(120% 80% at 15% 0%, rgba(255, 255, 255, 0.92), rgba(255, 255, 255, 0) 60%),
      linear-gradient(155deg, rgba(238, 247, 255, 0.96) 0%, rgba(220, 236, 252, 0.98) 100%);
    border-color: rgba(255, 255, 255, 0.96);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 1),
      0 18px 40px rgba(15, 38, 82, 0.16);
  }
  :global(:root[data-theme='light']) .custom-select-item:hover,
  :global(:root[data-theme='light']) .custom-select-item:focus-visible,
  :global(:root[data-theme='light']) .custom-select-item.selected {
    background: rgba(0, 140, 255, 0.10);
  }
</style>

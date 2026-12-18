<script lang="ts">
  import { ArrowLeft, CaretRight, Check, DownloadSimple, UploadSimple } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import LiquidThemeToggle from '../../lib/LiquidThemeToggle.svelte';
  import MoteLogo from '../../lib/MoteLogo.svelte';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { player } from '../../state/playback.svelte';
  import { ACCENT_THEMES, theme } from '../../state/theme.svelte';
  import { nativeOnlyNotice } from '../../state/types';
  import EqualizerPanel from './EqualizerPanel.svelte';
  import LibraryDataSettings from './LibraryDataSettings.svelte';
</script>

<!-- Full-screen Settings View -->
<header class="page-header">
  <div class="page-header-left">
    <button
      type="button"
      class="icon-button-ghost"
      aria-label="Back"
      onclick={() => nav.handleBackAction()}
    >
      <ArrowLeft size={22} weight="regular" />
    </button>
    <h1 id="settings-title" tabindex="-1">
      {nav.settingsPage === 'playback' ? 'equalizer' : nav.settingsPage === 'library' ? 'library data' : nav.settingsPage === 'backup' ? 'backups' : 'settings'}
    </h1>
  </div>
</header>

{#key nav.settingsPage ?? 'root'}
<div class="settings-view-stage" class:animated={!theme.motionReduced}>
{#if nav.settingsPage === null}
  <section class="settings-section">
    <h2>player</h2>
    <div class="setting-card">
      <button type="button" class="toggle-row" onclick={() => nav.settingsPage = 'playback'}>
        <div>
          <strong>equalizer</strong>
          <small>{player.audioLabEnabled ? '5-band eq active' : 'off'}</small>
        </div>
        <CaretRight size={16} weight="regular" />
      </button>
      <button type="button" class="toggle-row" onclick={theme.toggleHaptics}>
        <div>
          <strong>tactile feedback</strong>
        </div>
        <span class="switch" class:on={theme.hapticsEnabled} role="switch" aria-checked={theme.hapticsEnabled}>
          <span class="switch-knob"></span>
        </span>
      </button>
      <div class="toggle-row">
        <div>
          <strong>dark mode</strong>
        </div>
        <LiquidThemeToggle
          size={34}
          checked={theme.themeMode === 'dark'}
          tone={theme.themeMode}
          accent={theme.accentConfig}
          motionReduced={theme.motionReduced}
          label={theme.themeMode === 'light' ? 'Switch to dark mode' : 'Switch to light mode'}
          onCheckedChange={(isDark) => theme.setThemeMode(isDark ? 'dark' : 'light')}
        />
      </div>
      <div class="accent-picker-row">
        <div class="accent-picker-head">
          <strong>accent color</strong>
          <small>{theme.accentConfig.label}</small>
        </div>
        <div class="accent-swatch-grid" role="group" aria-label="Accent color">
          {#each ACCENT_THEMES as item (item.id)}
            {@const selected = theme.accent === item.id}
            <button
              type="button"
              class="accent-swatch"
              class:selected
              aria-label={item.label}
              aria-pressed={selected}
              title={item.label}
              style:--swatch-color={item.swatch}
              style:--swatch-hi={item.accentDark}
              style:--swatch-deep={item.accentLight}
              onclick={() => theme.setAccent(item.id)}
            >
              {#if selected}
                <Check size={14} weight="bold" />
              {/if}
            </button>
          {/each}
        </div>
      </div>
      <button type="button" class="toggle-row" onclick={theme.toggleReducedMotion}>
        <div>
          <strong>reduce motion</strong>
        </div>
        <span class="switch" class:on={theme.userReducedMotion} role="switch" aria-checked={theme.userReducedMotion}>
          <span class="switch-knob"></span>
        </span>
      </button>
    </div>
  </section>

  <section class="settings-section">
    <h2>collection</h2>
    <div class="setting-card">
      <button type="button" class="toggle-row" onclick={() => {
        nav.settingsPage = 'library';
        void library.loadFolderSources();
        void library.loadStats();
        void library.loadLibraryHealth();
      }}>
        <div>
          <strong>music sources &amp; index</strong>
        </div>
        <CaretRight size={16} weight="regular" />
      </button>
      <button type="button" class="toggle-row" onclick={() => nav.settingsPage = 'backup'}>
        <div>
          <strong>backup &amp; restore</strong>
        </div>
        <CaretRight size={16} weight="regular" />
      </button>
    </div>
  </section>

  <div class="about">
    <MoteLogo size={28} showWordmark wordmarkSize={15} wordmarkBelow />
    <p>sound, without noise.</p>
    <span>version 1.2.0</span>
  </div>

{:else if nav.settingsPage === 'playback'}
  <EqualizerPanel />
{:else if nav.settingsPage === 'library'}
  <LibraryDataSettings />
{:else if nav.settingsPage === 'backup'}
  <section class="settings-section">
    <h2>export &amp; import</h2>
    <div class="settings-actions-grid">
      <button type="button" class="primary-btn" disabled={!nativeAudioAvailable || dialogs.backupBusy} onclick={dialogs.handleExportUserData}>
        <DownloadSimple size={16} weight="regular" /><span>export backup</span>
      </button>
      <button type="button" class="secondary-btn" disabled={!nativeAudioAvailable || dialogs.backupBusy} onclick={() => { dialogs.restoreOpen = true; dialogs.restoreCompleted = false; dialogs.restoreMessage = ''; }}>
        <UploadSimple size={16} weight="regular" /><span>import backup</span>
      </button>
    </div>
    {#if dialogs.backupMessage}<p class="inline-message">{dialogs.backupMessage}</p>{/if}
    {#if !nativeAudioAvailable}<p class="inline-message">{nativeOnlyNotice}</p>{/if}
  </section>
{/if}
</div>
{/key}

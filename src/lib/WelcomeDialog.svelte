<script lang="ts">
  import { dialogFocus } from './ui-actions';
  import MoteLogo from './MoteLogo.svelte';

  interface Props {
    scanning: boolean;
    folderActionDisabled?: boolean;
    libraryMessage: string;
    onboardingScanDone: boolean;
    songsCount: number;
    nativeAudioAvailable: boolean;
    nativeOnlyNotice: string;
    onboardingError: string;
    onStartScan: () => void | Promise<void>;
    onScanFolder: () => void | Promise<void>;
    onDismiss: () => void;
  }

  let {
    scanning,
    folderActionDisabled = false,
    libraryMessage,
    onboardingScanDone,
    songsCount,
    nativeAudioAvailable,
    nativeOnlyNotice,
    onboardingError,
    onStartScan,
    onScanFolder,
    onDismiss,
  }: Props = $props();
</script>

<div class="onboarding-overlay" use:dialogFocus={onDismiss} role="dialog" aria-modal="true" aria-label="Welcome to MOTE" tabindex="-1">
  <div class="onboarding-content">
    <div class="onboarding-brand">
      <MoteLogo size={64} showWordmark wordmarkSize={22} wordmarkBelow reveal />
    </div>
    <p class="onboarding-tagline">sound, without noise.</p>
    <p class="onboarding-desc">
      A quiet, offline music player built strictly for your own collection.
    </p>

    {#if scanning}
      <div class="onboarding-progress" role="status">
        <div class="spinner"></div>
        <p>{libraryMessage || 'Scanning device for audio files…'}</p>
      </div>
    {:else if onboardingScanDone}
      <div class="onboarding-success">
        <p>found <strong>{songsCount}</strong> {songsCount === 1 ? 'song' : 'songs'}.</p>
        <button type="button" class="primary-btn full-width" onclick={onDismiss}>start listening</button>
      </div>
    {:else}
      {#if !nativeAudioAvailable}
        <p class="inline-message" role="status">{nativeOnlyNotice}</p>
      {/if}
      <div class="onboarding-actions">
        <button
          type="button"
          class="primary-btn full-width"
          disabled={!nativeAudioAvailable || folderActionDisabled}
          onclick={onStartScan}
        >
          scan all music
        </button>
        <button
          type="button"
          class="secondary-btn full-width"
          disabled={!nativeAudioAvailable || folderActionDisabled}
          onclick={onScanFolder}
        >
          {folderActionDisabled ? 'updating music sources…' : 'choose a music folder'}
        </button>
        <button type="button" class="text-action onboarding-skip" onclick={onDismiss}>
          open player first
        </button>
      </div>
    {/if}

    {#if onboardingError}
      <p class="inline-message" role="alert">{onboardingError}</p>
    {/if}
  </div>
</div>

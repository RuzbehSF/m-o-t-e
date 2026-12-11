<script lang="ts">
  import { ArrowsClockwise, FolderOpen, Scan, Trash } from 'phosphor-svelte';
  import { nativeAudioAvailable } from '../../lib/audio';
  import { formatLibraryDuration, library } from '../../state/library.svelte';

  const totalTracks = $derived(library.libraryStatsData?.trackCount ?? library.songs.length);
  const missingMax = $derived(
    library.healthReport
      ? Math.max(library.healthReport.missingArtist, library.healthReport.missingAlbum, library.healthReport.missingYear)
      : 0
  );
  const completeness = $derived(
    library.healthReport && library.healthReport.totalTracks > 0
      ? Math.max(0.1, Math.min(1, (library.healthReport.totalTracks - missingMax) / library.healthReport.totalTracks))
      : (totalTracks > 0 ? 1 : 0.15)
  );
  const arcX = $derived((18 + completeness * 204).toFixed(1));
  const arcY = $derived((54 - Math.sin(completeness * Math.PI) * 34).toFixed(1));
</script>

<section class="settings-section">
  <h2>overview</h2>
  <div class="library-balance-card">
    <span class="balance-pill">{totalTracks > 0 ? 'collection indexed' : 'no tracks yet'}</span>
    <strong class="balance-total">{totalTracks}</strong>
    <span class="balance-sub">{Math.round(completeness * 100)}% metadata completeness</span>
    <svg class="balance-arc-svg" viewBox="0 0 240 66" fill="none" aria-hidden="true">
      <path d="M 18 54 Q 120 -14 222 54" stroke="var(--mote-border)" stroke-width="1.5" stroke-linecap="round" />
      <path d={`M 18 54 Q ${(18 + completeness * 102).toFixed(1)} ${(54 - completeness * 34).toFixed(1)} ${arcX} ${arcY}`} stroke="var(--mote-accent)" stroke-width="2" stroke-linecap="round" />
      <circle cx="18" cy="54" r="3" fill="var(--mote-text-secondary)" />
      <circle cx="222" cy="54" r="3" fill="var(--mote-text-secondary)" />
      <circle cx={arcX} cy={arcY} r="4.5" fill="var(--mote-text-primary)" stroke="var(--mote-bg)" stroke-width="1.5" />
    </svg>
    <div class="metric-strip-3col">
      <div><strong>{library.libraryStatsData?.albumCount ?? library.albums.length}</strong><span>albums</span></div>
      <div><strong>{library.libraryStatsData?.artistCount ?? library.artists.length}</strong><span>artists</span></div>
      <div><strong>{library.libraryStatsData ? formatLibraryDuration(library.libraryStatsData.totalDurationMs) : '0m'}</strong><span>duration</span></div>
    </div>
  </div>
  {#if library.healthReport && library.healthReport.totalTracks > 0}
    <p class="inline-message">
      missing metadata: {library.healthReport.missingArtist} artist, {library.healthReport.missingAlbum} album, {library.healthReport.missingYear} year tags.
    </p>
  {/if}
  <div class="settings-actions-grid">
    {#if !library.initialScanDone}
      <button type="button" class="secondary-btn" disabled={library.scanning || !nativeAudioAvailable} onclick={library.scanMusic}>
        <Scan size={16} weight="regular" /><span>scan all music</span>
      </button>
    {/if}
    <button type="button" class="secondary-btn" disabled={library.scanning || !nativeAudioAvailable} onclick={library.scanFolderMusic}>
      <FolderOpen size={16} weight="regular" /><span>add folder</span>
    </button>
    <button type="button" class="secondary-btn" disabled={library.scanning || !nativeAudioAvailable} onclick={library.handleRescanFolders}>
      <ArrowsClockwise size={16} weight="regular" /><span>rescan folders</span>
    </button>
    <button type="button" class="secondary-btn" disabled={!nativeAudioAvailable} onclick={library.handleClearHistory}>
      <Trash size={16} weight="regular" /><span>clear history</span>
    </button>
  </div>
  <div style="margin-top: 12px;">
    <button type="button" class="danger-btn" disabled={!nativeAudioAvailable || library.scanning} onclick={library.handleRebuildIndex}>
      rebuild library index
    </button>
  </div>
  {#if library.folderSources.length}
    <div style="margin-top: 22px;">
      <h2>added folders</h2>
      <div class="setting-card">
        {#each library.folderSources as src (src.id)}
          <div class="toggle-row">
            <div>
              <strong dir="auto">{src.displayName}</strong>
              <small>{src.trackCount} {src.trackCount === 1 ? 'song' : 'songs'}</small>
            </div>
            <button
              type="button"
              class="secondary-btn"
              disabled={library.removingFolderSourceId === src.id}
              onclick={() => library.removeFolderMusicSource(src)}
            >
              remove
            </button>
          </div>
        {/each}
      </div>
    </div>
  {/if}
  {#if library.folderSourceMessage || library.libraryMessage}
    <p class="inline-message">{library.folderSourceMessage || library.libraryMessage}</p>
  {/if}
</section>

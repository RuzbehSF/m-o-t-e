<script lang="ts">
  import { nativeAudioAvailable } from '../../lib/audio';
  import DotMatrixText from '../../lib/DotMatrixText.svelte';
  import { player } from '../../state/playback.svelte';
  import { theme } from '../../state/theme.svelte';
  import {
    EQ_BAND_LABELS,
    EQ_BAND_SHORT,
    EQ_BAND_UNITS,
    EQ_PRESETS,
    nativeOnlyNotice,
  } from '../../state/types';

  function eqPoints(bands: number[]) {
    const xs = [26, 93, 160, 227, 294];
    return bands.map((db, i) => ({
      x: xs[i] ?? 160,
      y: 44 - (Math.max(-12, Math.min(12, db)) / 12) * 30,
    }));
  }

  function eqCurvePath(pts: { x: number; y: number }[]) {
    if (!pts.length) return '';
    let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
    for (let i = 0; i < pts.length - 1; i++) {
      const p0 = pts[Math.max(0, i - 1)];
      const p1 = pts[i];
      const p2 = pts[i + 1];
      const p3 = pts[Math.min(pts.length - 1, i + 2)];
      const cp1x = p1.x + (p2.x - p0.x) / 6;
      const cp1y = p1.y + (p2.y - p0.y) / 6;
      const cp2x = p2.x - (p3.x - p1.x) / 6;
      const cp2y = p2.y - (p3.y - p1.y) / 6;
      d += ` C ${cp1x.toFixed(1)} ${cp1y.toFixed(1)}, ${cp2x.toFixed(1)} ${cp2y.toFixed(1)}, ${p2.x.toFixed(1)} ${p2.y.toFixed(1)}`;
    }
    return d;
  }

  function eqAreaPath(pts: { x: number; y: number }[]) {
    if (!pts.length) return '';
    return `${eqCurvePath(pts)} L ${pts[pts.length - 1].x.toFixed(1)} 84 L ${pts[0].x.toFixed(1)} 84 Z`;
  }

  const eqPts = $derived(eqPoints(player.audioLabBands));
  const isLight = $derived(theme.themeMode === 'light');
  const eqColor = $derived(theme.accentPrimary);
  const bandXs = [26, 93, 160, 227, 294];
  let eqDragging = $state(false);
</script>

<section class="settings-section">
  <div class="setting-card eq-card">
    <button
      type="button"
      class="toggle-row"
      onclick={() => { player.audioLabEnabled = !player.audioLabEnabled; void player.saveAudioLab(); }}
    >
      <div>
        <strong>5-band equalizer</strong>
        <small>{player.audioLabEnabled ? 'active on media3 audio output' : 'off · tap to enable'}</small>
      </div>
      <span class="switch" class:on={player.audioLabEnabled} role="switch" aria-checked={player.audioLabEnabled}>
        <span class="switch-knob"></span>
      </span>
    </button>

    <div class="eq-panel" class:eq-dimmed={!player.audioLabEnabled || !nativeAudioAvailable}>
      <!-- Live Frequency Response Curve -->
      <div class="eq-curve-stage" aria-hidden="true">
        <svg class="eq-curve-svg" viewBox="0 0 320 88" preserveAspectRatio="none">
          <defs>
            <linearGradient id="eqAreaGrad" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color={eqColor} stop-opacity={isLight ? '0.26' : '0.32'} />
              <stop offset="100%" stop-color={eqColor} stop-opacity="0.01" />
            </linearGradient>
          </defs>
          {#each bandXs as bx (bx)}
            <line class="eq-band-guide" x1={bx} y1="10" x2={bx} y2="78" />
          {/each}
          <line class="eq-grid-line" x1="12" y1="14" x2="308" y2="14" />
          <line class="eq-zero-line" x1="12" y1="44" x2="308" y2="44" />
          <line class="eq-grid-line" x1="12" y1="74" x2="308" y2="74" />
          <path d={eqAreaPath(eqPts)} fill="url(#eqAreaGrad)" />
          <path class="eq-curve-stroke" d={eqCurvePath(eqPts)} />
          {#each eqPts as pt, i (i)}
            <circle
              class="eq-curve-dot"
              class:active={player.audioLabBands[i] !== 0}
              cx={pt.x}
              cy={pt.y}
              r={player.audioLabBands[i] !== 0 ? 3.8 : 3.2}
            />
          {/each}
        </svg>
        <span class="eq-scale-label top">+12</span>
        <span class="eq-scale-label mid">0 db</span>
        <span class="eq-scale-label bot">-12</span>
      </div>

      <!-- 5 Vertical Hardware Faders -->
      <div class="eq-faders" class:eq-smooth={!eqDragging && !theme.motionReduced}>
        {#each player.audioLabBands as gain, index (index)}
          {@const pct = ((gain + 12) / 24) * 100}
          {@const fillBottom = gain >= 0 ? 50 : pct}
          {@const fillHeight = Math.abs(pct - 50)}
          <div class="eq-fader-col">
            <span class="eq-db-readout" class:nonzero={gain !== 0}>
              <DotMatrixText
                value={gain > 0 ? `+${gain}` : String(gain)}
                height={13}
                color={gain !== 0 ? eqColor : (isLight ? '#5E6B64' : '#7E8C84')}
              />
            </span>
            <div
              class="eq-fader-track"
              role="slider"
              tabindex={player.audioLabEnabled && nativeAudioAvailable ? 0 : -1}
              aria-label={EQ_BAND_LABELS[index]}
              aria-valuemin={-12}
              aria-valuemax={12}
              aria-valuenow={gain}
              onpointerdown={(e) => { eqDragging = true; player.onEqFaderDown(index, e); }}
              onpointermove={(e) => player.onEqFaderMove(index, e)}
              onpointerup={(e) => { eqDragging = false; player.onEqFaderUp(index, e); }}
              onpointercancel={(e) => { eqDragging = false; player.onEqFaderUp(index, e); }}
              ondblclick={() => player.resetEqBand(index)}
            >
              <span class="eq-fader-rail"></span>
              <span class="eq-fader-zero"></span>
              <span
                class="eq-fader-fill"
                style:bottom={`${fillBottom}%`}
                style:height={`${fillHeight}%`}
              ></span>
              <span class="eq-fader-thumb" class:active={gain !== 0} style:bottom={`${pct}%`}></span>
            </div>
            <span class="eq-freq-label">
              <strong>{EQ_BAND_SHORT[index]}</strong>
              <small>{EQ_BAND_UNITS[index]}</small>
            </span>
          </div>
        {/each}
      </div>

      <!-- Preset Pills -->
      <div class="eq-presets-row">
        {#each EQ_PRESETS as preset (preset.name)}
          <button
            type="button"
            class="filter-pill"
            class:active={preset.bands.every((b, i) => b === player.audioLabBands[i])}
            disabled={!nativeAudioAvailable}
            onclick={() => { player.audioLabBands = [...preset.bands]; player.audioLabEnabled = true; void player.saveAudioLab(); }}
          >
            {preset.name}
          </button>
        {/each}
      </div>

      {#if player.audioLabMessage}<p class="inline-message">{player.audioLabMessage}</p>{/if}
      {#if !nativeAudioAvailable}<p class="inline-message">{nativeOnlyNotice}</p>{/if}
    </div>
  </div>
</section>

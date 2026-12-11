<script lang="ts">
  import {
    CaretDown,
    DotsThreeVertical,
    Heart,
    Queue,
    Repeat,
    RepeatOnce,
    Shuffle,
    SkipBack,
    SkipForward,
  } from 'phosphor-svelte';
  import { formatTime } from '../../lib/audio';
  import BrandArtworkFallback from '../../lib/BrandArtworkFallback.svelte';
  import DotMatrixText from '../../lib/DotMatrixText.svelte';
  import PlayPauseIcon from '../../lib/PlayPauseIcon.svelte';
  import ProgressBar from '../../lib/ProgressBar.svelte';
  import { dialogs } from '../../state/dialogs.svelte';
  import { library } from '../../state/library.svelte';
  import { nav } from '../../state/navigation.svelte';
  import { NP_PARTICLES, player } from '../../state/playback.svelte';
  import { theme } from '../../state/theme.svelte';
</script>

<!-- SEPARATE FULL-SCREEN DESTINATION: NOW PLAYING -->
{#if nav.nowPlayingOpen && player.playback?.hasTrack}
  {@const p = player.playback}
  {@const metaKey = `${p.trackId ?? ''}-${p.artworkKey ?? ''}-${player.displayTrackTitle}`}
  {@const artKey = player.playerArtworkResolvedKey || p.artworkKey || String(p.trackId ?? '')}
  <div
    class="now-playing-screen"
    class:opening={nav.nowPlayingOpening}
    class:swiping={nav.npSwiping}
    class:closing={nav.nowPlayingClosing}
    bind:this={nav.nowPlayingScreenEl}
    role="dialog"
    aria-modal="true"
    aria-label="Now Playing"
    tabindex="-1"
    style:transform={nav.nowPlayingClosing
      ? `translate3d(0, ${Math.max(48, nav.npSwipeOffsetY + 64)}px, 0)`
      : (nav.npSwipeOffsetY > 0 ? `translate3d(0, ${nav.npSwipeOffsetY}px, 0)` : undefined)}
    style:opacity={nav.nowPlayingClosing ? 0 : undefined}
    style:--cover-accent-1={player.coverAccentStops[0]}
    style:--cover-accent-2={player.coverAccentStops[1]}
    style:--cover-accent-3={player.coverAccentStops[2]}
    style:--cover-progress-grad={`linear-gradient(90deg, ${player.coverAccentStops[0]} 0%, ${player.coverAccentStops[1]} 50%, ${player.coverAccentStops[2]} 100%)`}
    use:nav.nowPlayingDismissGesture
  >
    <div class="now-playing-backdrop" aria-hidden="true">
      {#if player.playerBackdropArtwork}
        {#key p.artworkKey}
          <img class="now-playing-backdrop-img" src={player.playerBackdropArtwork} alt="" />
        {/key}
      {:else}
        <div class="now-playing-backdrop-fallback"></div>
      {/if}
      <div class="np-particles-layer" class:paused={!p.playing || theme.motionReduced}>
        {#each NP_PARTICLES as pt, i (i)}
          <span
            class="np-particle"
            style:left={`${pt.x}%`}
            style:top={`${pt.y}%`}
            style:width={`${pt.size}px`}
            style:height={`${pt.size}px`}
            style:--p-color={player.coverParticleColors[i % player.coverParticleColors.length]}
            style:--p-dx={`${pt.dx}px`}
            style:--p-dy={`${pt.dy}px`}
            style:animation-duration={`${pt.dur}s`}
            style:animation-delay={`${pt.delay}s`}
          ></span>
        {/each}
      </div>
    </div>
    <header class="now-playing-topbar">
      <div class="now-playing-topbar-left">
        <button
          type="button"
          class="icon-button-ghost"
          aria-label="Back"
          onclick={() => nav.closeNowPlaying()}
        >
          <CaretDown size={22} weight="regular" />
        </button>
      </div>
      <h2 class="now-playing-topbar-title">
        <DotMatrixText value={formatTime(p.positionMs)} height={18} color={theme.themeMode === 'light' ? '#0F141F' : '#FFFFFF'} />
      </h2>
      <div class="now-playing-topbar-right">
        <button
          type="button"
          class="icon-button-ghost"
          class:active-icon={p.sleepTimerActive}
          aria-label="Playback queue"
          onclick={player.openQueue}
        >
          <Queue size={22} weight="regular" />
        </button>
        <button
          type="button"
          class="icon-button-ghost"
          aria-label="Player options"
          onclick={() => dialogs.menuSheetOpen = true}
        >
          <DotsThreeVertical size={22} weight="bold" />
        </button>
      </div>
    </header>

    <section class="player-stage" aria-label="Playback controls">
      <div
        class="player-art-frame"
        class:idle={!player.playerArtwork}
        class:dragging={player.artDragging}
        role="region"
        aria-label="Current track artwork"
        bind:this={player.nowPlayingArtEl}
        style:transform={player.artDragX !== 0
          ? `translateX(${player.artDragX}px) scale(${(1 - Math.abs(player.artDragX) / 900).toFixed(4)})`
          : undefined}
        style:opacity={player.artDragX !== 0 ? Math.max(0.58, 1 - Math.abs(player.artDragX) / 220) : undefined}
        onpointerdown={player.onArtPointerDown}
        onpointermove={player.onArtPointerMove}
        onpointerup={player.onArtPointerUp}
        onpointercancel={player.onArtPointerCancel}
      >
        {#key artKey}
          <div
            class="player-art-stage"
            class:track-glide-next={!theme.motionReduced && player.artTransition === 'next'}
            class:track-glide-prev={!theme.motionReduced && player.artTransition === 'prev'}
            class:artwork-crossfade-in={!theme.motionReduced && player.artTransition === 'fade'}
          >
            {#if player.playerArtwork}
              {#if player.previousPlayerArtwork && player.artTransition === 'fade'}
                <img class="player-art-crossfade-prev" src={player.previousPlayerArtwork} alt="" />
              {/if}
              <img
                class="player-art-image art-image"
                src={player.playerArtwork}
                alt={player.displayTrackTitle}
              />
            {:else}
              <BrandArtworkFallback
                variant="hero"
                seed={p.trackId ?? p.artworkKey ?? 'mote'}
                playing={p.playing}
                active={nav.nowPlayingOpen && !theme.documentHidden}
                motionReduced={theme.motionReduced}
              />
            {/if}
          </div>
        {/key}
        {#if player.coverLikeBurst}
          <span class="cover-like-burst" aria-hidden="true">
            <Heart size={36} weight={player.coverLikeBurst === 'like' ? 'fill' : 'regular'} />
          </span>
        {/if}
      </div>

      <div class="player-glass-deck">
        <div class="now-playing-meta-bar" bind:this={player.nowPlayingMetaEl}>
          <span aria-hidden="true"></span>
          {#key metaKey}
            <div
              class="player-meta"
              class:track-glide-next={!theme.motionReduced && player.artTransition === 'next'}
              class:track-glide-prev={!theme.motionReduced && player.artTransition === 'prev'}
            >
              <h1 dir="auto">{player.displayTrackTitle}</h1>
              <p dir="auto">{player.displayTrackArtist}</p>
            </div>
          {/key}
          {#if player.currentPlayingLibraryTrack}
            {@const currentTrack = player.currentPlayingLibraryTrack}
            <button
              type="button"
              class="now-playing-fav-btn"
              class:is-favorite={currentTrack.favorite}
              disabled={library.favoritePendingSet.has(currentTrack.id)}
              aria-label={currentTrack.favorite ? 'Remove from favorites' : 'Add to favorites'}
              aria-pressed={currentTrack.favorite}
              onclick={() => void library.favoriteSong(currentTrack)}
            >
              <Heart size={22} weight={currentTrack.favorite ? 'fill' : 'regular'} />
            </button>
          {:else}
            <span aria-hidden="true"></span>
          {/if}
        </div>

        <ProgressBar
          positionMs={player.playbackPositionMs}
          durationMs={player.playbackDurationMs}
          playing={player.isPlaybackPlaying}
          active={nav.nowPlayingOpen && !theme.documentHidden}
          disabled={!p.hasTrack}
          motionReduced={theme.motionReduced}
          onSeek={player.seekToMs}
        />

        <div class="player-controls">
          <button
            type="button"
            class="player-mode"
            aria-label="Shuffle"
            aria-pressed={p.shuffleEnabled}
            disabled={player.shuffleBusy}
            onclick={player.toggleShuffle}
          >
            <Shuffle size={20} weight={p.shuffleEnabled ? 'bold' : 'regular'} />
          </button>

          <button
            type="button"
            class="player-skip"
            aria-label="Previous track"
            disabled={!p.hasPrevious}
            onclick={() => player.skipTrack(false)}
          >
            <SkipBack size={22} weight="fill" />
          </button>

          <button
            type="button"
            class="player-main-control"
            bind:this={player.nowPlayingPlayEl}
            aria-label={p.playing ? 'Pause' : 'Play'}
            onclick={player.toggle}
          >
            <PlayPauseIcon playing={p.playing} size={24} motionReduced={theme.motionReduced} />
          </button>

          <button
            type="button"
            class="player-skip"
            aria-label="Next track"
            disabled={!p.hasNext}
            onclick={() => player.skipTrack(true)}
          >
            <SkipForward size={22} weight="fill" />
          </button>

          <button
            type="button"
            class="player-mode"
            aria-label="Repeat"
            aria-pressed={p.repeatMode !== 'off'}
            disabled={player.repeatBusy}
            onclick={player.toggleRepeat}
          >
            {#if p.repeatMode === 'one'}
              <RepeatOnce size={20} weight="bold" />
            {:else}
              <Repeat size={20} weight={p.repeatMode !== 'off' ? 'bold' : 'regular'} />
            {/if}
          </button>
        </div>
      </div>
    </section>
  </div>
{/if}

<script lang="ts">
  import { onMount } from 'svelte';
  import {
    getTrackArtworkUrl,
    isArtworkUrlLoaded,
    markArtworkUrlLoaded,
    markArtworkUrlMissing,
    observeVisibility,
    onArtworkCacheCleared,
  } from './artwork';
  import BrandArtworkFallback from './BrandArtworkFallback.svelte';

  let {
    id,
    className,
    iconSize = 20,
    fallbackVariant,
    previewSrc = null,
    cacheKey,
  }: {
    id: number;
    className: string;
    iconSize?: number;
    fallbackVariant?: 'hero' | 'compact';
    previewSrc?: string | null;
    cacheKey?: string;
  } = $props();

  const artworkFallbackVariant = $derived(fallbackVariant ?? (iconSize >= 32 ? 'hero' : 'compact'));
  const targetMaxSize = $derived(iconSize >= 32 ? 512 : 160);
  let element: HTMLSpanElement;
  let visible = $state(false);
  let cacheRevision = $state(0);
  let loadedUrl = $state<string | null>(null);
  let failedUrl = $state<string | null>(null);

  onMount(() => {
    const unsubscribe = onArtworkCacheCleared(() => cacheRevision++);
    const unobserve = observeVisibility(element, (isVisible) => { visible = isVisible; });
    return () => { unobserve(); unsubscribe(); };
  });

  const resolvedUrl = $derived.by(() => {
    void cacheRevision;
    if (!visible) return null;
    if (previewSrc || id >= 9_000_000_000_000) return previewSrc ?? null;
    return getTrackArtworkUrl(id, cacheKey, targetMaxSize);
  });

  const showImage = $derived(Boolean(resolvedUrl && resolvedUrl !== failedUrl));
  const isReady = $derived(
    Boolean(resolvedUrl && showImage && (loadedUrl === resolvedUrl || previewSrc || isArtworkUrlLoaded(resolvedUrl)))
  );

  function handleLoad() {
    if (!resolvedUrl) return;
    loadedUrl = resolvedUrl;
    if (!previewSrc) {
      markArtworkUrlLoaded(resolvedUrl, cacheKey, targetMaxSize);
    }
  }

  function handleError() {
    if (!resolvedUrl) return;
    failedUrl = resolvedUrl;
    if (loadedUrl === resolvedUrl) loadedUrl = null;
    if (!previewSrc) {
      markArtworkUrlMissing(resolvedUrl, cacheKey, targetMaxSize);
    }
  }
</script>

<span class={`${className} mote-artwork-host`} class:icon-only={!isReady} bind:this={element} aria-hidden="true">
  {#if !isReady}
    <BrandArtworkFallback variant={artworkFallbackVariant} seed={id} />
  {/if}
  {#if showImage && resolvedUrl}
    <img
      class="art-image"
      class:art-pending={!isReady}
      src={resolvedUrl}
      crossorigin={previewSrc ? undefined : 'anonymous'}
      alt=""
      decoding="async"
      onload={handleLoad}
      onerror={handleError}
    />
  {/if}
</span>

<style>
  .mote-artwork-host {
    position: relative;
  }
  .art-pending {
    position: absolute;
    inset: 0;
    opacity: 0;
    pointer-events: none;
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte';
  import { trackArtwork, onArtworkCacheCleared } from './artwork';
  import BrandArtworkFallback from './BrandArtworkFallback.svelte';
  let { id, className, iconSize = 20, fallbackVariant, previewSrc = null, cacheKey }: { id: number; className: string; iconSize?: number; fallbackVariant?: 'hero' | 'compact'; previewSrc?: string | null; cacheKey?: string } = $props();
  const artworkFallbackVariant = $derived(fallbackVariant ?? (iconSize >= 32 ? 'hero' : 'compact'));
  let element: HTMLSpanElement;
  let visible = $state(false);
  let image = $state<string | null>(null);
  let cacheRevision = $state(0);
  let loadedSignature = '';
  onMount(() => {
    const unsubscribe = onArtworkCacheCleared(() => cacheRevision++);
    if (typeof IntersectionObserver === 'undefined') { visible = true; return unsubscribe; }
    const observer = new IntersectionObserver(entries => {
      const entry = entries.find(candidate => candidate.target === element);
      if (!entry) return;
      visible = entry.isIntersecting;
    }, { rootMargin: '280px' });
    observer.observe(element);
    return () => { observer.disconnect(); unsubscribe(); };
  });
  $effect(() => {
    const trackId = id;
    const key = cacheKey;
    const browserArtwork = previewSrc;
    const revision = cacheRevision;
    const signature = `${trackId}\0${key ?? ''}\0${browserArtwork ?? ''}\0${revision}`;
    if (signature !== loadedSignature) image = null;
    if (!visible) return;
    if (browserArtwork || trackId >= 9_000_000_000_000) {
      loadedSignature = signature;
      image = browserArtwork ?? null;
      return;
    }
    if (signature === loadedSignature && image !== null) return;
    let cancelled = false;
    void trackArtwork(trackId, key)
      .then(value => {
        if (cancelled) return;
        loadedSignature = signature;
        image = value;
      })
      .catch(() => {
        if (cancelled) return;
        loadedSignature = signature;
        image = null;
      });
    return () => { cancelled = true; };
  });
</script>

<span class={className} class:icon-only={!image} bind:this={element} aria-hidden="true">
  {#if image}
    <img class="art-image" src={image} alt="" loading="lazy" decoding="async" onerror={() => image = null}/>
  {:else}
    <BrandArtworkFallback variant={artworkFallbackVariant} seed={id} />
  {/if}
</span>

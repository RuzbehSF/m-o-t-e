import { convertFileSrc } from '@tauri-apps/api/core';
import { nativeAudioAvailable } from './audio';

const ARTWORK_URL_CACHE_LIMIT = 600;
const ALBUM_URL_CACHE_LIMIT = 240;

const loadedUrls = new Set<string>();
const missingUrls = new Set<string>();
const albumUrlByKey = new Map<string, string>();
const trackVersions = new Map<number, number>();
const resetListeners = new Set<() => void>();
let generation = 0;

let sharedObserver: IntersectionObserver | null = null;
const visibilityCallbacks = new WeakMap<Element, (visible: boolean) => void>();

export interface ArtworkPalette {
  stops: [string, string, string];
  particles: string[];
}

export interface ArtworkAnalysis extends ArtworkPalette {
  backdrop: string | null;
}

export interface PreparedArtwork {
  src: string;
  image: HTMLImageElement;
}

function addBounded(set: Set<string>, value: string, limit: number): void {
  set.delete(value);
  set.add(value);
  while (set.size > limit) {
    const oldest = set.values().next().value;
    if (oldest !== undefined) set.delete(oldest);
    else break;
  }
}

function setBounded<K, V>(map: Map<K, V>, key: K, value: V, limit: number): void {
  map.delete(key);
  map.set(key, value);
  while (map.size > limit) {
    const oldest = map.keys().next().value;
    if (oldest !== undefined) map.delete(oldest);
    else break;
  }
}

function getMoteArtEndpoint(route: 'track' | 'current'): string {
  return convertFileSrc(route, 'moteart');
}

export function observeVisibility(element: Element, onChange: (visible: boolean) => void): () => void {
  if (typeof IntersectionObserver === 'undefined') {
    onChange(true);
    return () => {};
  }
  if (!sharedObserver) {
    sharedObserver = new IntersectionObserver(entries => {
      for (const entry of entries) {
        const cb = visibilityCallbacks.get(entry.target);
        if (cb) cb(entry.isIntersecting);
      }
    }, { rootMargin: '280px' });
  }
  visibilityCallbacks.set(element, onChange);
  sharedObserver.observe(element);
  return () => {
    visibilityCallbacks.delete(element);
    sharedObserver?.unobserve(element);
  };
}

export function onArtworkCacheCleared(listener: () => void): () => void {
  resetListeners.add(listener);
  return () => { resetListeners.delete(listener); };
}

export function getTrackArtworkUrl(id: number, cacheKey?: string, maxSize = 200): string | null {
  if (!nativeAudioAvailable || !Number.isFinite(id) || id <= 0) return null;
  const clampedSize = Math.max(96, Math.min(512, Math.round(maxSize)));
  const albumKey = cacheKey?.trim() ? `${cacheKey.trim()}@${clampedSize}` : null;
  if (albumKey) {
    const shared = albumUrlByKey.get(albumKey);
    if (shared && !missingUrls.has(shared)) {
      setBounded(albumUrlByKey, albumKey, shared, ALBUM_URL_CACHE_LIMIT);
      return shared;
    }
  }
  const trackRev = trackVersions.get(id) ?? 0;
  const url = `${getMoteArtEndpoint('track')}?id=${id}&s=${clampedSize}&v=${generation}_${trackRev}`;
  if (missingUrls.has(url)) return null;
  return url;
}

export function getCurrentArtworkUrl(
  trackId: number | null | undefined,
  artworkKey: string,
  maxSize = 512,
): string | null {
  if (!nativeAudioAvailable || !artworkKey) return null;
  const clampedSize = Math.max(96, Math.min(512, Math.round(maxSize)));
  if (typeof trackId === 'number' && Number.isFinite(trackId) && trackId > 0) {
    const trackRev = trackVersions.get(trackId) ?? 0;
    const url = `${getMoteArtEndpoint('track')}?id=${trackId}&s=${clampedSize}&v=${generation}_${trackRev}`;
    return missingUrls.has(url) ? null : url;
  }
  const url = `${getMoteArtEndpoint('current')}?s=${clampedSize}&k=${encodeURIComponent(artworkKey)}&v=${generation}`;
  return missingUrls.has(url) ? null : url;
}

export function isArtworkUrlLoaded(url: string | null): boolean {
  return Boolean(url && loadedUrls.has(url));
}

export function markArtworkUrlLoaded(url: string, cacheKey?: string, maxSize = 200): void {
  missingUrls.delete(url);
  addBounded(loadedUrls, url, ARTWORK_URL_CACHE_LIMIT);
  const clampedSize = Math.max(96, Math.min(512, Math.round(maxSize)));
  const albumKey = cacheKey?.trim() ? `${cacheKey.trim()}@${clampedSize}` : null;
  if (albumKey) {
    setBounded(albumUrlByKey, albumKey, url, ALBUM_URL_CACHE_LIMIT);
  }
}

export function markArtworkUrlMissing(url: string, cacheKey?: string, maxSize = 200): void {
  loadedUrls.delete(url);
  addBounded(missingUrls, url, ARTWORK_URL_CACHE_LIMIT);
  const clampedSize = Math.max(96, Math.min(512, Math.round(maxSize)));
  const albumKey = cacheKey?.trim() ? `${cacheKey.trim()}@${clampedSize}` : null;
  if (albumKey && albumUrlByKey.get(albumKey) === url) {
    albumUrlByKey.delete(albumKey);
  }
}

/** Validate and decode artwork before exposing it to visible player stages. */
export function prepareArtworkImage(source: string | null): Promise<PreparedArtwork | null> {
  if (!source || missingUrls.has(source)) return Promise.resolve(null);
  return new Promise(resolve => {
    const image = new Image();
    image.crossOrigin = 'anonymous';
    let finished = false;
    const finish = (ok: boolean, permanentMiss = false) => {
      if (finished) return;
      finished = true;
      window.clearTimeout(timeout);
      image.onload = null;
      image.onerror = null;
      if (ok) {
        markArtworkUrlLoaded(source);
        resolve({ src: source, image });
      } else {
        if (permanentMiss) markArtworkUrlMissing(source);
        resolve(null);
      }
    };
    const timeout = window.setTimeout(() => finish(false, false), 8000);
    image.onerror = () => finish(false, true);
    image.onload = () => {
      if (!image.naturalWidth || !image.naturalHeight) {
        finish(false, true);
        return;
      }
      if (typeof image.decode === 'function') {
        void image.decode().then(() => finish(true), () => finish(false, true));
      } else {
        finish(true);
      }
    };
    image.src = source;
  });
}

export async function prepareArtwork(source: string | null): Promise<string | null> {
  const prepared = await prepareArtworkImage(source);
  return prepared?.src ?? null;
}

function boxBlurPass(
  src: Uint8ClampedArray,
  dst: Uint8ClampedArray,
  size: number,
  radius: number,
  horizontal: boolean,
): void {
  const windowSize = radius * 2 + 1;
  for (let outer = 0; outer < size; outer++) {
    let r = 0;
    let g = 0;
    let b = 0;
    let a = 0;
    for (let k = -radius; k <= radius; k++) {
      const clamped = Math.max(0, Math.min(size - 1, k));
      const idx = horizontal ? (outer * size + clamped) * 4 : (clamped * size + outer) * 4;
      r += src[idx];
      g += src[idx + 1];
      b += src[idx + 2];
      a += src[idx + 3];
    }
    for (let inner = 0; inner < size; inner++) {
      const outIdx = horizontal ? (outer * size + inner) * 4 : (inner * size + outer) * 4;
      dst[outIdx] = Math.round(r / windowSize);
      dst[outIdx + 1] = Math.round(g / windowSize);
      dst[outIdx + 2] = Math.round(b / windowSize);
      dst[outIdx + 3] = Math.round(a / windowSize);
      const removePos = Math.max(0, inner - radius);
      const addPos = Math.min(size - 1, inner + radius + 1);
      const removeIdx = horizontal ? (outer * size + removePos) * 4 : (removePos * size + outer) * 4;
      const addIdx = horizontal ? (outer * size + addPos) * 4 : (addPos * size + outer) * 4;
      r += src[addIdx] - src[removeIdx];
      g += src[addIdx + 1] - src[removeIdx + 1];
      b += src[addIdx + 2] - src[removeIdx + 2];
      a += src[addIdx + 3] - src[removeIdx + 3];
    }
  }
}

/** Extract accent palette and generate a tiny pre-blurred atmospheric backdrop PNG in one decode pass. */
export function extractArtworkAnalysis(
  image: HTMLImageElement,
  fallback: ArtworkPalette,
): ArtworkAnalysis {
  if (typeof document === 'undefined') {
    return { ...fallback, backdrop: null };
  }
  try {
    const sampleSize = 32;
    const sampleCanvas = document.createElement('canvas');
    sampleCanvas.width = sampleSize;
    sampleCanvas.height = sampleSize;
    const sampleCtx = sampleCanvas.getContext('2d');
    if (!sampleCtx) return { ...fallback, backdrop: null };

    sampleCtx.drawImage(image, 0, 0, sampleSize, sampleSize);
    const imageData = sampleCtx.getImageData(0, 0, sampleSize, sampleSize);
    const data = imageData.data;

    const particleSamples: string[] = [];
    const vibrantStops: { color: string; score: number }[] = [];
    const coords = [
      [6, 6], [24, 6], [16, 16], [6, 24], [24, 24], [12, 8], [20, 22],
    ];
    for (const [cx, cy] of coords) {
      const idx = (cy * sampleSize + cx) * 4;
      const r = data[idx];
      const g = data[idx + 1];
      const b = data[idx + 2];
      if (r + g + b > 45) {
        const boostR = Math.min(255, Math.round(r * 1.2 + 30));
        const boostG = Math.min(255, Math.round(g * 1.2 + 30));
        const boostB = Math.min(255, Math.round(b * 1.2 + 30));
        particleSamples.push(`rgba(${boostR}, ${boostG}, ${boostB}, 0.58)`);
        const spread = Math.max(r, g, b) - Math.min(r, g, b);
        const lum = (r + g + b) / 3;
        if (lum > 24 && lum < 245) {
          const score = spread * 1.5 + lum * 0.25;
          vibrantStops.push({ color: `rgb(${boostR}, ${boostG}, ${boostB})`, score });
        }
      }
    }

    const particles = particleSamples.length >= 2 ? particleSamples : fallback.particles;
    let stops: [string, string, string] = fallback.stops;
    if (vibrantStops.length >= 3) {
      vibrantStops.sort((a, b) => b.score - a.score);
      const unique: string[] = [];
      for (const item of vibrantStops) {
        if (!unique.includes(item.color)) unique.push(item.color);
        if (unique.length === 3) break;
      }
      if (unique.length === 3) stops = [unique[0], unique[1], unique[2]];
      else if (unique.length === 2) stops = [unique[0], unique[1], unique[0]];
    } else if (vibrantStops.length === 2) {
      stops = [vibrantStops[0].color, vibrantStops[1].color, vibrantStops[0].color];
    } else if (vibrantStops.length === 1) {
      stops = [vibrantStops[0].color, fallback.stops[1], vibrantStops[0].color];
    }

    // Apply saturation boost + 2-pass separable box blur directly on the 32x32 pixel buffer.
    for (let i = 0; i < data.length; i += 4) {
      const r = data[i];
      const g = data[i + 1];
      const b = data[i + 2];
      const luma = 0.299 * r + 0.587 * g + 0.114 * b;
      data[i] = Math.max(0, Math.min(255, Math.round(luma + (r - luma) * 1.35)));
      data[i + 1] = Math.max(0, Math.min(255, Math.round(luma + (g - luma) * 1.35)));
      data[i + 2] = Math.max(0, Math.min(255, Math.round(luma + (b - luma) * 1.35)));
    }
    const scratch = new Uint8ClampedArray(data.length);
    for (let pass = 0; pass < 2; pass++) {
      boxBlurPass(data, scratch, sampleSize, 2, true);
      boxBlurPass(scratch, data, sampleSize, 2, false);
    }
    sampleCtx.putImageData(imageData, 0, 0);

    const outSize = 48;
    const outCanvas = document.createElement('canvas');
    outCanvas.width = outSize;
    outCanvas.height = outSize;
    const outCtx = outCanvas.getContext('2d');
    if (!outCtx) return { stops, particles, backdrop: null };

    outCtx.imageSmoothingEnabled = true;
    outCtx.imageSmoothingQuality = 'high';
    outCtx.drawImage(sampleCanvas, 0, 0, outSize, outSize);

    // Bake the vertical bottom-edge fade into alpha so CSS avoids an extra mask-image pass.
    outCtx.globalCompositeOperation = 'destination-in';
    const maskGrad = outCtx.createLinearGradient(0, 0, 0, outSize);
    maskGrad.addColorStop(0, 'rgba(0, 0, 0, 1)');
    maskGrad.addColorStop(0.55, 'rgba(0, 0, 0, 0.85)');
    maskGrad.addColorStop(1, 'rgba(0, 0, 0, 0)');
    outCtx.fillStyle = maskGrad;
    outCtx.fillRect(0, 0, outSize, outSize);

    const backdrop = outCanvas.toDataURL('image/png');
    return { stops, particles, backdrop: backdrop.startsWith('data:image/') ? backdrop : null };
  } catch {
    return { ...fallback, backdrop: null };
  }
}

export function evictArtworkCacheKey(id: number, cacheKey?: string): void {
  if (Number.isFinite(id) && id > 0) {
    trackVersions.set(id, (trackVersions.get(id) ?? 0) + 1);
    const idNeedle = `?id=${id}&`;
    for (const url of loadedUrls) {
      if (url.includes(idNeedle)) loadedUrls.delete(url);
    }
    for (const url of missingUrls) {
      if (url.includes(idNeedle)) missingUrls.delete(url);
    }
    for (const [albumKey, url] of albumUrlByKey) {
      if (url.includes(idNeedle)) albumUrlByKey.delete(albumKey);
    }
  }
  if (cacheKey?.trim()) {
    const prefix = `${cacheKey.trim()}@`;
    for (const key of albumUrlByKey.keys()) {
      if (key.startsWith(prefix)) albumUrlByKey.delete(key);
    }
  }
}

export function clearArtworkCache(): void {
  generation++;
  loadedUrls.clear();
  missingUrls.clear();
  albumUrlByKey.clear();
  trackVersions.clear();
  for (const listener of resetListeners) listener();
}

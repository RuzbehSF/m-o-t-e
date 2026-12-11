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

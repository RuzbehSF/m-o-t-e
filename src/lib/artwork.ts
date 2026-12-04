import { nativeAudioAvailable } from './audio';
import { invokeNative as invoke } from './native-bridge';

const ARTWORK_CACHE_LIMIT = 120;
const cache = new Map<string, Promise<string | null>>();
const pending: Array<() => void> = [];
let active = 0;
let generation = 0;
const resetListeners = new Set<() => void>();

let sharedObserver: IntersectionObserver | null = null;
const visibilityCallbacks = new WeakMap<Element, (visible: boolean) => void>();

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

function resolveArtworkCacheKey(id: number, cacheKey?: string, maxSize = 200): string {
  const base = cacheKey?.trim() || `track:${id}`;
  return `${base}@${maxSize}`;
}

/** Validate and decode before exposing artwork to a visible image element. */
export function prepareArtwork(source: string | null): Promise<string | null> {
  if (!source) return Promise.resolve(null);
  return new Promise(resolve => {
    const image = new Image();
    let finished = false;
    const finish = (value: string | null) => {
      if (finished) return;
      finished = true;
      window.clearTimeout(timeout);
      image.onload = null;
      image.onerror = null;
      resolve(value);
    };
    const timeout = window.setTimeout(() => finish(null), 8000);
    image.onerror = () => finish(null);
    image.onload = () => {
      if (!image.naturalWidth || !image.naturalHeight) { finish(null); return; }
      if (typeof image.decode === 'function') void image.decode().then(() => finish(source), () => finish(null));
      else finish(source);
    };
    image.src = source;
  });
}

export function onArtworkCacheCleared(listener: () => void): () => void {
  resetListeners.add(listener);
  return () => { resetListeners.delete(listener); };
}
function pump() {
  while (active < 3 && pending.length) { active++; pending.shift()?.(); }
}
export function trackArtwork(id: number, cacheKey?: string, maxSize = 200): Promise<string | null> {
  if (!nativeAudioAvailable) return Promise.resolve(null);
  const key = resolveArtworkCacheKey(id, cacheKey, maxSize);
  const existing = cache.get(key);
  if (existing) { cache.delete(key); cache.set(key, existing); return existing; }
  const requestGeneration = generation;
  const request: Promise<string | null> = new Promise<string | null>(resolve => {
    pending.push(() => {
      if (requestGeneration !== generation) { active--; resolve(null); pump(); return; }
      invoke<string | null>('track_artwork', { id, maxSize })
        .then(source => {
          if (requestGeneration !== generation) return null;
          return prepareArtwork(source).then(value => {
            if (source && !value && cache.get(key) === request) cache.delete(key);
            return value;
          });
        })
        .then(value => resolve(requestGeneration === generation ? value : null), () => {
          if (cache.get(key) === request) cache.delete(key);
          resolve(null);
        })
        .finally(() => { active--; pump(); });
    });
    pump();
  });
  cache.set(key, request);
  while (cache.size > ARTWORK_CACHE_LIMIT) cache.delete(cache.keys().next().value!);
  return request;
}

export function evictArtworkCacheKey(id: number, cacheKey?: string): void {
  cache.delete(resolveArtworkCacheKey(id, cacheKey));
}

export function clearArtworkCache(): void {
  generation++;
  cache.clear();
  for (const listener of resetListeners) listener();
}

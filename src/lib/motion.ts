/**
 * MOTE Motion Design System — Tokens, Easings, and Transition Utilities
 * "Everything rests. Music moves."
 */

export const MOTION_DURATION = {
  tap: 120,        // Tap feedback
  icon: 200,       // Icon morph (Play <-> Pause)
  nav: 220,        // Navbar sliding indicator & color
  content: 250,    // Content fade / category crossfade
  screen: 300,     // Screen transitions (Home / Library / Search)
  artwork: 350,    // Artwork appear / crossfade
  player: 450,     // Mini to Full Player shared transition
  reveal: 900,     // Logo reveal sequence
  instant: 120,
  micro: 120,
  fast: 200,
  normal: 250,
  smooth: 300,
  expressive: 450,
} as const;

export const EASING = {
  standard: 'cubic-bezier(0.2, 0, 0, 1)',
  decel: 'cubic-bezier(0, 0, 0, 1)',
  accel: 'cubic-bezier(0.3, 0, 1, 1)',
  inout: 'cubic-bezier(0.4, 0, 0.2, 1)',
  soft: 'cubic-bezier(0, 0, 0, 1)',
  sharp: 'cubic-bezier(0.3, 0, 1, 1)',
} as const;

export const MOTION_DISTANCE = {
  micro: 3,
  small: 6,
  medium: 8,
  sheet: 20,
} as const;

export const MOTION_SCALE = {
  pressButton: 0.96,
  pressIcon: 0.96,
  pressArt: 0.97,
  pressCard: 0.98,
} as const;

export function isReducedMotion(): boolean {
  if (typeof window === 'undefined') return false;
  const sysPref = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const appPref = document.documentElement.classList.contains('reduce-motion') ||
                  document.body.classList.contains('reduce-motion');
  return sysPref || appPref;
}

const sharedAnimations = new WeakMap<HTMLElement, Animation>();

/**
 * Generates an interruptible flat 2D FLIP animation between two DOM rects.
 */
export function animateSharedRect(
  source: HTMLElement | DOMRect,
  targetEl: HTMLElement,
  options?: { duration?: number; easing?: string; sourceBorderRadius?: string; onComplete?: () => void }
): Animation | null {
  sharedAnimations.get(targetEl)?.cancel();
  if (isReducedMotion() || document.hidden || typeof targetEl.animate !== 'function') {
    options?.onComplete?.();
    return null;
  }

  const sourceIsElement = typeof HTMLElement !== 'undefined' && source instanceof HTMLElement;
  const sourceRect = sourceIsElement ? source.getBoundingClientRect() : source as DOMRect;
  const targetRect = targetEl.getBoundingClientRect();
  if (!sourceRect.width || !sourceRect.height || !targetRect.width || !targetRect.height) {
    options?.onComplete?.();
    return null;
  }

  const dx = sourceRect.left - targetRect.left;
  const dy = sourceRect.top - targetRect.top;
  const scaleX = sourceRect.width / Math.max(1, targetRect.width);
  const scaleY = sourceRect.height / Math.max(1, targetRect.height);

  const duration = options?.duration ?? MOTION_DURATION.player;
  const easing = options?.easing ?? EASING.standard;
  const sourceBorderRadius = options?.sourceBorderRadius ?? (
    sourceIsElement ? window.getComputedStyle(source as HTMLElement).borderRadius : '14px'
  );

  const animation = targetEl.animate(
    [
      {
        transformOrigin: 'top left',
        transform: `translate3d(${dx}px, ${dy}px, 0) scale(${scaleX}, ${scaleY})`,
        borderRadius: sourceBorderRadius || '14px',
        opacity: 0.9,
      },
      {
        transformOrigin: 'top left',
        transform: 'translate3d(0, 0, 0) scale(1, 1)',
        borderRadius: window.getComputedStyle(targetEl).borderRadius || '14px',
        opacity: 1,
      },
    ],
    {
      duration,
      easing,
      fill: 'both',
    }
  );

  sharedAnimations.set(targetEl, animation);
  const preference = window.matchMedia('(prefers-reduced-motion: reduce)');
  const stopWhenHidden = () => { if (document.hidden) animation.cancel(); };
  const stopForPreference = () => { if (preference.matches) animation.cancel(); };
  const observer = new MutationObserver(() => { if (isReducedMotion()) animation.cancel(); });
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] });
  observer.observe(document.body, { attributes: true, attributeFilter: ['class'] });
  document.addEventListener('visibilitychange', stopWhenHidden);
  preference.addEventListener('change', stopForPreference);
  let cleaned = false;
  const cleanup = () => {
    if (cleaned) return;
    cleaned = true;
    document.removeEventListener('visibilitychange', stopWhenHidden);
    preference.removeEventListener('change', stopForPreference);
    observer.disconnect();
    if (sharedAnimations.get(targetEl) === animation) sharedAnimations.delete(targetEl);
  };
  animation.oncancel = cleanup;
  animation.onfinish = () => {
    cleanup();
    animation.cancel();
    options?.onComplete?.();
  };

  return animation;
}

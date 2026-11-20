<script lang="ts">
  import { onDestroy } from 'svelte';

  let {
    playing = false,
    size = 24,
    motionReduced = false,
  }: {
    playing: boolean;
    size?: number;
    motionReduced?: boolean;
  } = $props();

  // [x0, y0, x1, y1, x2, y2, x3, y3] clockwise quads for seamless Play <-> Pause morph
  const PLAY_LEFT = [7.5, 5, 13.6, 8.55, 13.6, 15.45, 7.5, 19];
  const PLAY_RIGHT = [13.4, 8.45, 19.5, 12, 19.5, 12, 13.4, 15.55];
  const PAUSE_LEFT = [6.5, 5, 10.2, 5, 10.2, 19, 6.5, 19];
  const PAUSE_RIGHT = [13.8, 5, 17.5, 5, 17.5, 19, 13.8, 19];

  function toPath(pts: number[]): string {
    return `M ${pts[0].toFixed(2)} ${pts[1].toFixed(2)} L ${pts[2].toFixed(2)} ${pts[3].toFixed(2)} L ${pts[4].toFixed(2)} ${pts[5].toFixed(2)} L ${pts[6].toFixed(2)} ${pts[7].toFixed(2)} Z`;
  }

  let currentLeft = $state<number[]>(PLAY_LEFT);
  let currentRight = $state<number[]>(PLAY_RIGHT);
  let initialized = false;
  let lastPlaying = false;
  let animId = 0;

  function easeInOut(t: number): number {
    return t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2;
  }

  function stopAnim() {
    if (animId) {
      cancelAnimationFrame(animId);
      animId = 0;
    }
  }

  $effect(() => {
    const targetPlaying = playing;
    const destLeft = targetPlaying ? PAUSE_LEFT : PLAY_LEFT;
    const destRight = targetPlaying ? PAUSE_RIGHT : PLAY_RIGHT;
    if (!initialized) {
      initialized = true;
      lastPlaying = targetPlaying;
      currentLeft = destLeft;
      currentRight = destRight;
      return;
    }
    if (targetPlaying === lastPlaying) return;
    lastPlaying = targetPlaying;
    stopAnim();

    if (motionReduced || document.hidden) {
      currentLeft = destLeft;
      currentRight = destRight;
      return;
    }

    const fromLeft = [...currentLeft];
    const fromRight = [...currentRight];
    const startAt = performance.now();
    const duration = 200;

    const step = (now: number) => {
      const t = Math.min(1, (now - startAt) / duration);
      const e = easeInOut(t);
      currentLeft = fromLeft.map((v, i) => v + (destLeft[i] - v) * e);
      currentRight = fromRight.map((v, i) => v + (destRight[i] - v) * e);
      if (t < 1) {
        animId = requestAnimationFrame(step);
      } else {
        currentLeft = destLeft;
        currentRight = destRight;
        animId = 0;
      }
    };
    animId = requestAnimationFrame(step);
  });

  onDestroy(stopAnim);
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
  <path d={toPath(currentLeft)} />
  <path d={toPath(currentRight)} />
</svg>

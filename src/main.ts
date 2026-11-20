import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';

async function startApp() {
  const startedAt = performance.now();
  let fontReady = false;
  let timeoutId: number | undefined;
  try {
    const fontLoads = Promise.all([
      document.fonts.load('300 16px "Jost"', 'mote'),
      document.fonts.load('400 16px "Jost"', 'mote'),
      document.fonts.load('500 16px "Jost"', 'mote'),
      document.fonts.load('400 16px "SF Arabic"', 'صدا'),
    ]).then((faces) => {
      if (faces.some((loadedFaces) => loadedFaces.length === 0 || loadedFaces.some((face) => face.status !== 'loaded'))) {
        throw new Error('A required local font could not be loaded.');
      }
      return true;
    });
    fontReady = await Promise.race([
      fontLoads,
      new Promise<boolean>((resolve) => {
        timeoutId = window.setTimeout(() => resolve(false), 4000);
      }),
    ]);
  } catch {
    fontReady = false;
  } finally {
    if (timeoutId !== undefined) window.clearTimeout(timeoutId);
  }
  if (!fontReady) document.documentElement.dataset.fontFallback = 'true';

  const target = document.getElementById('app');
  if (!target) throw new Error('MOTE app mount point is missing.');
  mount(App, { target });

  const reducedMotion =
    window.matchMedia('(prefers-reduced-motion: reduce)').matches ||
    localStorage.getItem('mote-reduced-motion') === 'true';

  if (!reducedMotion) {
    const remainingRevealMs = Math.max(0, 900 - (performance.now() - startedAt));
    if (remainingRevealMs > 0) {
      await new Promise<void>(resolve => window.setTimeout(resolve, remainingRevealMs));
    }
  }

  await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
  const boot = document.getElementById('font-boot');
  if (boot) {
    if (reducedMotion) {
      boot.remove();
    } else {
      boot.classList.add('fading');
      window.setTimeout(() => boot.remove(), 220);
    }
  }
}

void startApp();

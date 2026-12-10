const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { JSDOM } = require('jsdom');
const esbuild = require('esbuild');
const svelte = require('svelte/compiler');

const ROOT = path.resolve(__dirname, '..');

function makeTracks(count, startId = 1) {
  const list = new Array(count);
  for (let i = 0; i < count; i++) {
    const id = startId + i;
    list[i] = {
      id,
      title: `Track ${id}`,
      artist: `Artist ${(id % 25) + 1}`,
      album: `Album ${(id % 10) + 1}`,
      durationMs: 180000 + (i % 60) * 1000,
      artworkKey: `track:${id}`,
      favorite: id % 7 === 0,
      sourceType: 'mediastore',
    };
  }
  return list;
}

async function buildHarnessBundle() {
  const harnessCode = `
    <script lang="ts">
      import { SvelteSet } from 'svelte/reactivity';
      import VirtualSongList from './src/lib/VirtualSongList.svelte';
      import ProgressBar from './src/lib/ProgressBar.svelte';
      import type { LibraryTrack } from './src/lib/library';

      let { initialSongs = [] }: { initialSongs: LibraryTrack[] } = $props();

      let songs = $state<LibraryTrack[]>(initialSongs);
      let scrollEl = $state<HTMLElement | undefined>(undefined);
      let playback = $state({
        hasTrack: true,
        trackId: 2,
        playing: true,
        positionMs: 1000,
        durationMs: 200000,
      });

      const activeTrackId = $derived<number | null>(playback.hasTrack ? playback.trackId : null);
      const isPlaying = $derived(Boolean(playback.hasTrack && playback.playing));
      const positionMs = $derived(playback.positionMs);
      const durationMs = $derived(playback.durationMs);

      const favoritePendingSet = new SvelteSet<number>();
      const selectedIdSet = new SvelteSet<string>();
      let selectionMode = $state(false);
      let events: string[] = [];

      export function setSongs(next: LibraryTrack[]) {
        songs = next;
      }
      export function setPositionMs(ms: number) {
        playback = { ...playback, positionMs: ms };
      }
      export function setPlaybackTrack(trackId: number | null, playing: boolean) {
        playback = { ...playback, hasTrack: trackId !== null, trackId: trackId ?? 0, playing };
      }
      export function addFavoritePending(id: number) {
        favoritePendingSet.add(id);
      }
      export function deleteFavoritePending(id: number) {
        favoritePendingSet.delete(id);
      }
      export function addSelected(id: number) {
        selectionMode = true;
        selectedIdSet.add(String(id));
      }
      export function deleteSelected(id: number) {
        selectedIdSet.delete(String(id));
        if (selectedIdSet.size === 0) selectionMode = false;
      }
      export function clearSelected() {
        selectedIdSet.clear();
        selectionMode = false;
      }
      export function getEvents() {
        return events.slice();
      }
      export function clearEvents() {
        events = [];
      }
    </script>

    <div class="scroll-viewport" bind:this={scrollEl} style="height:600px;overflow:auto;">
      <VirtualSongList
        {songs}
        scrollElement={scrollEl}
        {activeTrackId}
        {isPlaying}
        {favoritePendingSet}
        {selectionMode}
        {selectedIdSet}
        onLongPress={(s) => { events.push('longpress:' + s.id); addSelected(s.id); }}
        onPlay={(s) => {
          if (selectionMode) {
            const key = String(s.id);
            if (selectedIdSet.has(key)) deleteSelected(s.id);
            else addSelected(s.id);
          } else {
            events.push('play:' + s.id);
          }
        }}
        onFavorite={(s) => {
          events.push('favorite:' + s.id);
          songs = songs.map(t => t.id === s.id ? { ...t, favorite: !t.favorite } : t);
        }}
        onAdd={(s) => events.push('add:' + s.id)}
        onQueue={(s) => events.push('queue:' + s.id)}
        onQueueNext={(s) => events.push('queueNext:' + s.id)}
        onDetails={(s) => events.push('details:' + s.id)}
        onDelete={(s) => events.push('delete:' + s.id)}
      />
    </div>
    <ProgressBar {positionMs} {durationMs} playing={isPlaying} active={activeTrackId !== null} motionReduced={true} />
  `;

  const tmpEntry = path.join(os.tmpdir(), `mote-harness-${process.pid}.svelte`);
  const tmpBootstrap = path.join(os.tmpdir(), `mote-bootstrap-${process.pid}.js`);
  fs.writeFileSync(tmpEntry, harnessCode, 'utf8');
  fs.writeFileSync(
    tmpBootstrap,
    `import { mount, unmount, flushSync } from 'svelte';
     import Harness from ${JSON.stringify(tmpEntry)};
     export { mount, unmount, flushSync, Harness };`,
    'utf8'
  );

  const sveltePlugin = {
    name: 'svelte-compile',
    setup(build) {
      build.onResolve({ filter: /\.svelte$/ }, (args) => {
        if (path.isAbsolute(args.path)) return { path: args.path };
        const base = args.resolveDir === path.dirname(tmpEntry) ? ROOT : args.resolveDir;
        const resolved = path.resolve(base, args.path);
        return { path: resolved };
      });
      build.onLoad({ filter: /\.svelte$/ }, async (args) => {
        const raw = fs.readFileSync(args.path, 'utf8');
        const preprocessed = await svelte.preprocess(raw, {
          script: async ({ content, attributes }) => {
            if (attributes && attributes.lang === 'ts') {
              const out = await esbuild.transform(content, {
                loader: 'ts',
                target: 'es2022',
                tsconfigRaw: { compilerOptions: { verbatimModuleSyntax: true } },
              });
              return { code: out.code };
            }
            return { code: content };
          },
        }, { filename: args.path });

        const compiled = svelte.compile(preprocessed.code, {
          filename: args.path,
          generate: 'client',
          dev: false,
          css: 'injected',
        });
        return {
          contents: compiled.js.code,
          loader: 'js',
          resolveDir: path.dirname(args.path),
        };
      });
    },
  };

  try {
    const result = await esbuild.build({
      entryPoints: [tmpBootstrap],
      bundle: true,
      write: false,
      format: 'cjs',
      platform: 'browser',
      conditions: ['browser', 'svelte', 'import', 'default'],
      nodePaths: [path.join(ROOT, 'node_modules')],
      plugins: [sveltePlugin],
    });
    return result.outputFiles[0].text;
  } finally {
    try { fs.unlinkSync(tmpEntry); } catch {}
    try { fs.unlinkSync(tmpBootstrap); } catch {}
  }
}

function setupDomEnv() {
  const dom = new JSDOM('<!doctype html><html><body><div id="app"></div></body></html>', {
    url: 'http://localhost/',
    pretendToBeVisual: true,
  });
  const win = dom.window;

  const props = [
    'window', 'document', 'Node', 'Element', 'HTMLElement', 'SVGElement',
    'HTMLMediaElement', 'HTMLInputElement', 'HTMLDetailsElement',
    'DocumentFragment', 'Text', 'Comment', 'Event', 'CustomEvent', 'MouseEvent',
    'PointerEvent', 'KeyboardEvent', 'MutationObserver', 'getComputedStyle',
    'requestAnimationFrame', 'cancelAnimationFrame', 'navigator',
  ];
  const prev = {};
  for (const key of props) {
    prev[key] = globalThis[key];
    if (win[key] !== undefined) globalThis[key] = win[key];
  }
  if (!globalThis.PointerEvent) globalThis.PointerEvent = win.MouseEvent;
  const roInstances = new Set();
  globalThis.ResizeObserver = class ResizeObserver {
    constructor(cb) {
      this.cb = cb;
      this.targets = new Set();
      roInstances.add(this);
    }
    observe(el) {
      this.targets.add(el);
      setTimeout(() => this.trigger(), 0);
    }
    unobserve(el) {
      this.targets.delete(el);
    }
    disconnect() {
      this.targets.clear();
      roInstances.delete(this);
    }
    trigger() {
      if (!this.targets.size) return;
      const entries = [];
      for (const el of this.targets) {
        const rect = el.getBoundingClientRect();
        entries.push({
          target: el,
          contentRect: rect,
          borderBoxSize: [{ inlineSize: rect.width, blockSize: rect.height }],
          contentBoxSize: [{ inlineSize: rect.width, blockSize: rect.height }],
        });
      }
      this.cb(entries, this);
    }
  };
  win.ResizeObserver = globalThis.ResizeObserver;
  win.IntersectionObserver = globalThis.IntersectionObserver;
  win.addEventListener('resize', () => {
    for (const ro of roInstances) ro.trigger();
  });
  globalThis.IntersectionObserver = class IntersectionObserver {
    observe() {}
    unobserve() {}
    disconnect() {}
  };

  return {
    dom,
    cleanup() {
      for (const key of props) {
        if (prev[key] === undefined) delete globalThis[key];
        else globalThis[key] = prev[key];
      }
      dom.window.close();
    },
  };
}

function mockViewportMetrics(viewport, height = 600, width = 360) {
  let scrollTopVal = 0;
  Object.defineProperty(viewport, 'clientHeight', { configurable: true, get: () => height });
  Object.defineProperty(viewport, 'offsetHeight', { configurable: true, get: () => height });
  Object.defineProperty(viewport, 'clientWidth', { configurable: true, get: () => width });
  Object.defineProperty(viewport, 'scrollTop', {
    configurable: true,
    get: () => scrollTopVal,
    set: (v) => { scrollTopVal = Number(v) || 0; },
  });
  viewport.getBoundingClientRect = () => ({
    top: 0, left: 0, bottom: height, right: width, width, height, x: 0, y: 0, toJSON() {},
  });
  viewport.scrollTo = (opts) => {
    scrollTopVal = typeof opts === 'object' ? (opts.top ?? 0) : Number(opts) || 0;
    viewport.dispatchEvent(new window.Event('scroll'));
  };
}

async function flushUi(flushSync) {
  flushSync();
  await new Promise(r => setTimeout(r, 20));
  flushSync();
}

test('Real DOM integration: VirtualSongList mounts bounded .song-row elements for 500, 2000, and 10000 songs, isolates positionMs, and handles SvelteSet + interactions', async () => {
  const bundleCode = await buildHarnessBundle();
  const env = setupDomEnv();
  try {
    const mod = { exports: {} };
    const fn = new Function('exports', 'require', 'module', bundleCode);
    fn(mod.exports, require, mod);
    const { mount, unmount, flushSync, Harness } = mod.exports;

    const target = document.getElementById('app');
    const instance = mount(Harness, {
      target,
      props: { initialSongs: makeTracks(500) },
    });
    flushSync();

    const viewport = target.querySelector('.scroll-viewport');
    assert.ok(viewport, 'scroll viewport should mount');
    mockViewportMetrics(viewport, 600, 360);
    // Trigger resize/scroll measurement in @tanstack/svelte-virtual
    window.dispatchEvent(new window.Event('resize'));
    viewport.dispatchEvent(new window.Event('scroll'));
    await flushUi(flushSync);

    const count500 = target.querySelectorAll('.song-row').length;
    assert.ok(count500 > 0 && count500 <= 30, `500 songs rendered ${count500} .song-row elements (expected <= 30)`);

    // 2000 songs
    instance.setSongs(makeTracks(2000));
    await flushUi(flushSync);
    const count2000 = target.querySelectorAll('.song-row').length;
    assert.ok(count2000 > 0 && count2000 <= 30, `2000 songs rendered ${count2000} .song-row elements (expected <= 30)`);

    // 10000 songs
    instance.setSongs(makeTracks(10000));
    await flushUi(flushSync);
    const count10000 = target.querySelectorAll('.song-row').length;
    assert.ok(count10000 > 0 && count10000 <= 30, `10000 songs rendered ${count10000} .song-row elements (expected <= 30)`);

    // Scroll deep into 10000-song list and verify new tracks materialize while DOM count stays bounded
    viewport.scrollTop = 300000; // index ~5000
    viewport.dispatchEvent(new window.Event('scroll'));
    await flushUi(flushSync);
    const countMid = target.querySelectorAll('.song-row').length;
    assert.ok(countMid > 0 && countMid <= 35, `Mid-scroll 10000 songs rendered ${countMid} .song-row elements`);
    const visibleText = Array.from(target.querySelectorAll('.song-row .song-info strong')).map(el => el.textContent);
    assert.ok(visibleText.some(t => t && t.includes('Track 50')), `Expected tracks around 5000, got: ${visibleText.slice(0, 3).join(', ')}`);

    // Scroll back to top for interaction + MutationObserver tests
    viewport.scrollTop = 0;
    viewport.dispatchEvent(new window.Event('scroll'));
    await flushUi(flushSync);

    // Real MutationObserver on .virtual-song-list during positionMs ticks
    const listRoot = target.querySelector('.virtual-song-list');
    assert.ok(listRoot, '.virtual-song-list should exist');
    let listMutations = 0;
    const observer = new MutationObserver((records) => {
      listMutations += records.length;
    });
    observer.observe(listRoot, { attributes: true, childList: true, subtree: true, characterData: true });

    for (const ms of [2000, 3500, 15000, 90000]) {
      instance.setPositionMs(ms);
      flushSync();
    }
    await new Promise(r => setTimeout(r, 15));
    assert.equal(listMutations, 0, 'positionMs ticks must cause 0 DOM mutations inside .virtual-song-list');
    observer.disconnect();

    // Active track switch should update ONLY relevant .song-row.active
    assert.ok(target.querySelector('.song-row.active')?.textContent.includes('Track 2'));
    instance.setPlaybackTrack(4, true);
    await flushUi(flushSync);
    const activeRows = target.querySelectorAll('.song-row.active');
    assert.equal(activeRows.length, 1);
    assert.ok(activeRows[0].textContent.includes('Track 4'));

    // SvelteSet reactivity: selectedIdSet.add / delete / clear toggles .song-row.selected
    const row1 = target.querySelectorAll('.song-row')[0];
    assert.equal(row1.classList.contains('selected'), false);
    instance.addSelected(1);
    flushSync();
    assert.equal(row1.classList.contains('selected'), true, 'SvelteSet.add("1") must apply .selected');
    instance.deleteSelected(1);
    flushSync();
    assert.equal(row1.classList.contains('selected'), false, 'SvelteSet.delete("1") must remove .selected');
    instance.addSelected(1);
    instance.addSelected(2);
    flushSync();
    assert.equal(target.querySelectorAll('.song-row.selected').length, 2);
    instance.clearSelected();
    flushSync();
    assert.equal(target.querySelectorAll('.song-row.selected').length, 0, 'SvelteSet.clear() must clear .selected');

    // Context menu open + SvelteSet favoritePendingSet.add / delete + Favorite & Add actions
    const detailsEl = row1.querySelector('details.song-actions');
    assert.ok(detailsEl, 'details.song-actions should render when not in selectionMode');
    detailsEl.open = true;
    detailsEl.dispatchEvent(new window.Event('toggle'));
    flushSync();

    const menuButtons = row1.querySelectorAll('.song-action-menu button');
    assert.equal(menuButtons.length, 6, 'Context menu should mount 6 action buttons when opened');
    const row1Fav = menuButtons[0];
    assert.equal(row1Fav.disabled, false);
    instance.addFavoritePending(1);
    flushSync();
    assert.equal(row1Fav.disabled, true, 'SvelteSet.add(1) must disable Track 1 favorite button');
    instance.deleteFavoritePending(1);
    flushSync();
    assert.equal(row1Fav.disabled, false, 'SvelteSet.delete(1) must re-enable Track 1 favorite button');

    instance.clearEvents();
    row1Fav.click();
    flushSync();
    assert.ok(instance.getEvents().includes('favorite:1'), 'Favorite button should invoke onFavorite');

    // Re-open context menu and trigger "add to playlist"
    detailsEl.open = true;
    detailsEl.dispatchEvent(new window.Event('toggle'));
    flushSync();
    const reopenedButtons = row1.querySelectorAll('.song-action-menu button');
    reopenedButtons[3].click();
    flushSync();
    assert.ok(instance.getEvents().includes('add:1'), 'Context menu item should invoke onAdd');

    console.log(`DOM counts -> 500: ${count500}, 2000: ${count2000}, 10000: ${count10000}, midScroll10000: ${countMid}, positionMsMutations: ${listMutations}`);

    unmount(instance);
  } finally {
    env.cleanup();
  }
});

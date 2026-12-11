const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const os = require('node:os');
const { JSDOM } = require('jsdom');
const esbuild = require('esbuild');
const svelte = require('svelte/compiler');

const ROOT = path.resolve(__dirname, '..');

async function buildBundle() {
  const harnessCode = `
    <script lang="ts">
      import BottomNavigation, { type Tab } from './src/lib/BottomNavigation.svelte';
      import LiquidThemeToggle from './src/lib/LiquidThemeToggle.svelte';

      let activeTab = $state<Tab>('Home');
      let checked = $state(true);
      let tone = $derived<'dark' | 'light'>(checked ? 'dark' : 'light');
      const tabEvents: Tab[] = [];
      const themeEvents: boolean[] = [];

      export function setTab(next: Tab) {
        activeTab = next;
      }
      export function getTabEvents() {
        return tabEvents.slice();
      }
      export function getThemeEvents() {
        return themeEvents.slice();
      }
    </script>

    <LiquidThemeToggle
      size={30}
      {checked}
      {tone}
      onCheckedChange={(v) => {
        checked = v;
        themeEvents.push(v);
      }}
    />
    <BottomNavigation
      {activeTab}
      {tone}
      onSelect={(next) => {
        activeTab = next;
        tabEvents.push(next);
      }}
    />
  `;

  const tmpEntry = path.join(os.tmpdir(), `mote-nav-harness-${process.pid}.svelte`);
  const tmpBootstrap = path.join(os.tmpdir(), `mote-nav-bootstrap-${process.pid}.js`);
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
        return { path: path.resolve(base, args.path) };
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

function setupEnv() {
  const dom = new JSDOM('<!doctype html><html><body><div id="app"></div></body></html>', {
    url: 'http://localhost/',
    pretendToBeVisual: true,
  });
  const win = dom.window;
  const props = [
    'window', 'document', 'Node', 'Element', 'HTMLElement', 'SVGElement',
    'HTMLMediaElement', 'HTMLInputElement', 'HTMLDetailsElement',
    'DocumentFragment', 'Text', 'Comment', 'Event', 'CustomEvent', 'MouseEvent',
    'PointerEvent', 'KeyboardEvent', 'MutationObserver', 'getComputedStyle', 'navigator',
  ];
  const prev = {};
  for (const k of props) {
    prev[k] = globalThis[k];
    if (win[k] !== undefined) globalThis[k] = win[k];
  }
  if (!globalThis.PointerEvent) globalThis.PointerEvent = win.MouseEvent;

  let rafSeq = 0;
  let rafCount = 0;
  const rafTimers = new Map();
  const prevRaf = globalThis.requestAnimationFrame;
  const prevCancelRaf = globalThis.cancelAnimationFrame;
  globalThis.requestAnimationFrame = (cb) => {
    rafCount += 1;
    const id = ++rafSeq;
    const t = setTimeout(() => {
      rafTimers.delete(id);
      cb(performance.now());
    }, 16);
    rafTimers.set(id, t);
    return id;
  };
  globalThis.cancelAnimationFrame = (id) => {
    const t = rafTimers.get(id);
    if (t) {
      clearTimeout(t);
      rafTimers.delete(id);
    }
  };
  win.requestAnimationFrame = globalThis.requestAnimationFrame;
  win.cancelAnimationFrame = globalThis.cancelAnimationFrame;

  globalThis.ResizeObserver = win.ResizeObserver = class {
    observe() {}
    unobserve() {}
    disconnect() {}
  };
  globalThis.IntersectionObserver = win.IntersectionObserver = class {
    constructor(cb) { this.cb = cb; }
    observe(el) { this.cb([{ target: el, isIntersecting: true }]); }
    unobserve() {}
    disconnect() {}
  };

  let glCreated = 0;
  let glLostCalls = 0;
  let glDeletedPrograms = 0;
  win.HTMLCanvasElement.prototype.getContext = function (type) {
    if (type !== 'webgl') return null;
    glCreated += 1;
    let lost = false;
    return {
      VERTEX_SHADER: 1,
      FRAGMENT_SHADER: 2,
      COMPILE_STATUS: 3,
      LINK_STATUS: 4,
      ARRAY_BUFFER: 5,
      STATIC_DRAW: 6,
      FLOAT: 7,
      COLOR_BUFFER_BIT: 8,
      TRIANGLES: 9,
      drawingBufferWidth: 100,
      drawingBufferHeight: 60,
      createShader: () => ({}),
      shaderSource: () => {},
      compileShader: () => {},
      getShaderParameter: () => true,
      deleteShader: () => {},
      createProgram: () => ({}),
      attachShader: () => {},
      linkProgram: () => {},
      getProgramParameter: () => true,
      deleteProgram: () => { glDeletedPrograms += 1; },
      useProgram: () => {},
      createBuffer: () => ({}),
      deleteBuffer: () => {},
      bindBuffer: () => {},
      bufferData: () => {},
      getAttribLocation: () => 0,
      enableVertexAttribArray: () => {},
      vertexAttribPointer: () => {},
      getUniformLocation: () => ({}),
      viewport: () => {},
      uniform1f: () => {},
      uniform2f: () => {},
      uniform3f: () => {},
      uniform4f: () => {},
      uniform4fv: () => {},
      uniform1fv: () => {},
      clearColor: () => {},
      clear: () => {},
      drawArrays: () => {},
      isContextLost: () => lost,
      getExtension: (name) => {
        if (name === 'WEBGL_lose_context') {
          return {
            loseContext: () => {
              lost = true;
              glLostCalls += 1;
            },
          };
        }
        return null;
      },
    };
  };

  return {
    getStats: () => ({ rafCount, pendingRafs: rafTimers.size, glCreated, glLostCalls, glDeletedPrograms }),
    resetRafCount: () => { rafCount = 0; },
    cleanup() {
      for (const t of rafTimers.values()) clearTimeout(t);
      rafTimers.clear();
      globalThis.requestAnimationFrame = prevRaf;
      globalThis.cancelAnimationFrame = prevCancelRaf;
      for (const k of props) {
        if (prev[k] === undefined) delete globalThis[k];
        else globalThis[k] = prev[k];
      }
      dom.window.close();
    },
  };
}

test('BottomNavigation & LiquidThemeToggle: no idle rAF spin, clean GL release/restore, and rapid tab fx restart', async () => {
  const bundleCode = await buildBundle();
  const env = setupEnv();
  try {
    const mod = { exports: {} };
    new Function('exports', 'require', 'module', bundleCode)(mod.exports, require, mod);
    const { mount, unmount, flushSync, Harness } = mod.exports;

    const target = document.getElementById('app');
    const instance = mount(Harness, { target });
    flushSync();

    // Wait past LiquidThemeToggle 140ms deferred GL init and settle
    await new Promise(r => setTimeout(r, 220));
    flushSync();

    // Idle rAF check: neither component should spin rAF continuously while idle
    env.resetRafCount();
    await new Promise(r => setTimeout(r, 90));
    assert.equal(env.getStats().rafCount, 0, 'Idle BottomNavigation + LiquidThemeToggle must schedule 0 rAF frames');

    // BottomNavigation WebGL context lost + restored recovers data-gl="on"
    const navEl = target.querySelector('.nimbus-nav');
    const navCanvas = target.querySelector('.nimbus-water');
    assert.equal(navEl.getAttribute('data-gl'), 'on');
    navCanvas.dispatchEvent(new window.Event('webglcontextlost'));
    flushSync();
    assert.equal(navEl.getAttribute('data-gl'), 'off');
    navCanvas.dispatchEvent(new window.Event('webglcontextrestored'));
    flushSync();
    assert.equal(navEl.getAttribute('data-gl'), 'on', 'webglcontextrestored must recover data-gl="on"');

    // Rapid repeated clicks on tabs must trigger and restart .nv-ico[data-fx] reliably
    const tabs = target.querySelectorAll('.nav-tab');
    tabs[1].click(); // Library
    flushSync();
    assert.equal(tabs[1].querySelector('.nv-ico').getAttribute('data-fx'), null, 'fx resets for 1 rAF before applying');
    await new Promise(r => setTimeout(r, 30));
    flushSync();
    assert.equal(tabs[1].querySelector('.nv-ico').getAttribute('data-fx'), 'drop');

    // Repeated tap on same tab within 950ms must restart data-fx via 1-frame reset
    tabs[1].click();
    flushSync();
    assert.equal(tabs[1].querySelector('.nv-ico').getAttribute('data-fx'), null);
    await new Promise(r => setTimeout(r, 30));
    flushSync();
    assert.equal(tabs[1].querySelector('.nv-ico').getAttribute('data-fx'), 'drop');
    assert.deepEqual(instance.getTabEvents(), ['Library', 'Library']);

    // LiquidThemeToggle click notifies onCheckedChange on next frame cleanly
    const toggleBtn = target.querySelector('.nimbus-toggle');
    toggleBtn.click();
    flushSync();
    await new Promise(r => setTimeout(r, 40));
    flushSync();
    assert.deepEqual(instance.getThemeEvents(), [false]);
    assert.equal(toggleBtn.getAttribute('data-state'), 'off');

    // Unmount cleans up and loses both WebGL contexts cleanly
    const beforeUnmount = env.getStats();
    unmount(instance);
    const afterUnmount = env.getStats();
    assert.equal(afterUnmount.glCreated, 3, 'Expected 3 WebGL init calls (nav + toggle + nav restore)');
    assert.equal(afterUnmount.glDeletedPrograms - beforeUnmount.glDeletedPrograms, 2, 'Both WebGL programs must be deleted on unmount');
    assert.equal(afterUnmount.glLostCalls - beforeUnmount.glLostCalls, 2, 'Both WebGL contexts must release via WEBGL_lose_context on unmount');
  } finally {
    env.cleanup();
  }
});

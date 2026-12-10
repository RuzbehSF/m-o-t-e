const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const ts = require('typescript');

function fixture(reduced = false) {
  const listeners = new Map(); let observers = 0;
  const preference = { matches: reduced, addEventListener: (k,v) => listeners.set('pref:'+k,v), removeEventListener: k => listeners.delete('pref:'+k) };
  const element = () => ({ classList: { contains: () => false } });
  const document = { hidden: false, documentElement: element(), body: element(), addEventListener: (k,v) => listeners.set(k,v), removeEventListener: k => listeners.delete(k) };
  const exports = {};
  const frames = [];
  class HTMLElement {
    getBoundingClientRect() { return { left: 100, top: 200, width: 200, height: 200 }; }
    animate(keyframes) {
      frames.push(keyframes);
      return { cancelled: false, cancel() { this.cancelled = true; this.oncancel?.(); } };
    }
  }
  vm.runInNewContext(ts.transpileModule(fs.readFileSync('src/lib/motion.ts','utf8'), { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText, {
    exports, document, HTMLElement,
    window: { matchMedia: () => preference, getComputedStyle: () => ({ borderRadius: '18px' }) },
    MutationObserver: class { constructor() { observers++; } observe() {} disconnect() { observers--; } },
  });
  return { exports, document, listeners, frames, target: new HTMLElement(), observers: () => observers };
}
const rect = { left: 10, top: 20, width: 50, height: 50 };

test('shared artwork uses top-left geometry and releases lifecycle resources', () => {
  const f = fixture();
  const animation = f.exports.animateSharedRect(rect, f.target);
  assert.equal(f.frames[0][0].transformOrigin, 'top left');
  assert.equal(f.frames[0][0].transform, 'translate3d(-90px, -180px, 0) scale(0.25, 0.25)');
  assert.equal('borderRadius' in f.frames[0][0], false);
  assert.equal('borderRadius' in f.frames[0][1], false);
  animation.onfinish();
  assert.equal(f.listeners.size, 0);
  assert.equal(f.observers(), 0);
});
test('replacement cancels obsolete movement and backgrounding cancels the latest', () => {
  const f = fixture();
  const first = f.exports.animateSharedRect(rect, f.target);
  const second = f.exports.animateSharedRect(rect, f.target);
  assert.equal(first.cancelled, true);
  f.document.hidden = true; f.listeners.get('visibilitychange')();
  assert.equal(second.cancelled, true);
  assert.equal(f.listeners.size, 0);
  assert.equal(f.observers(), 0);
});
test('reduced motion skips animation and still completes the transition contract', () => {
  const f = fixture(true); let completed = false;
  assert.equal(f.exports.animateSharedRect(rect, f.target, { onComplete: () => completed = true }), null);
  assert.equal(completed, true);
  assert.equal(f.frames.length, 0);
  assert.equal(f.observers(), 0);
});

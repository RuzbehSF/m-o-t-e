const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const ts = require('typescript');

function fixture() {
  const document = { activeElement: null };
  const listeners = new Map();
  class Element {
    isConnected = true;
    tabIndex = 0;
    style = (() => {
      const values = new Map(), priorities = new Map();
      return {
        getPropertyValue: key => values.get(key) || '',
        getPropertyPriority: key => priorities.get(key) || '',
        setProperty: (key, value, priority = '') => { values.set(key, value); priorities.set(key, priority); },
        removeProperty: key => { values.delete(key); priorities.delete(key); },
      };
    })();
    eventListeners = new Map();
    classes = new Set();
    captures = new Set();
    closestSelectors = [];
    classList = {
      add: (...names) => names.forEach(name => this.classes.add(name)),
      remove: (...names) => names.forEach(name => this.classes.delete(name)),
      contains: name => this.classes.has(name),
    };
    focus() { document.activeElement = this; }
    getClientRects() { return [{}]; }
    matches() { return false; }
    closest(selector) { return this.closestSelectors.includes(selector) ? this : null; }
    contains(element) { return element === this || (this.children ?? []).includes(element); }
    setPointerCapture(id) { this.captures.add(id); }
    hasPointerCapture(id) { return this.captures.has(id); }
    releasePointerCapture(id) { this.captures.delete(id); }
    querySelector() { return null; }
    querySelectorAll() { return []; }
    addEventListener(name, callback) { this.eventListeners.set(name, callback); listeners.set(name, callback); }
    removeEventListener(name) { this.eventListeners.delete(name); listeners.delete(name); }
  }
  document.documentElement = new Element();
  document.body = new Element();
  const trigger = new Element();
  trigger.focus();
  const first = new Element(), last = new Element();
  const node = new Element();
  node.children = [first, last];
  node.tabIndex = -1;
  node.querySelectorAll = () => [first, last];
  node.getBoundingClientRect = () => ({ x: 10, y: 20, width: 100, height: 80 });
  let cancelled = false;
  const source = fs.readFileSync('src/lib/ui-actions.ts', 'utf8');
  const code = ts.transpileModule(source, { compilerOptions: { module: ts.ModuleKind.CommonJS } }).outputText;
  const exports = {};
  vm.runInNewContext(code, {
    exports, document, Element, HTMLElement: Element,
    DOMRect: class { constructor(x,y,width,height) { Object.assign(this,{x,y,width,height}); } },
    require: () => ({ MOTION_DURATION: { normal: 220 }, animateSharedRect: () => ({ cancel() { cancelled = true; } }) }),
  });
  const key = (value, shiftKey = false, target = node) => {
    let prevented = false, stopped = false;
    target.eventListeners.get('keydown')({ key: value, shiftKey, preventDefault() { prevented = true; }, stopPropagation() { stopped = true; } });
    return { prevented, stopped };
  };
  return { exports, node, first, last, trigger, document, listeners, key, cancelled: () => cancelled };
}

test('dialog contains forward and reverse keyboard focus and restores its trigger', () => {
  const f = fixture();
  const action = f.exports.dialogFocus(f.node, () => {});
  assert.equal(f.document.activeElement, f.node);
  assert.equal(f.key('Tab').prevented, true);
  assert.equal(f.document.activeElement, f.first);
  f.last.focus(); f.key('Tab');
  assert.equal(f.document.activeElement, f.first);
  f.key('Tab', true);
  assert.equal(f.document.activeElement, f.last);
  action.destroy();
  assert.equal(f.document.activeElement, f.trigger);
  assert.equal(f.listeners.size, 0);
});

test('Escape closes only the current dialog and consumes the keyboard event', () => {
  const f = fixture(); let closed = 0;
  const action = f.exports.dialogFocus(f.node, () => closed++);
  const result = f.key('Escape');
  assert.equal(closed, 1);
  assert.equal(result.prevented, true);
  assert.equal(result.stopped, true);
  action.destroy();
});

test('nested dialogs keep background scroll locked until the last dialog closes', () => {
  const f = fixture();
  f.document.body.style.setProperty('overflow', 'clip');
  const firstNode = f.node;
  const firstAction = f.exports.dialogFocus(firstNode, () => {});
  const secondNode = new firstNode.constructor();
  secondNode.tabIndex = -1;
  const secondAction = f.exports.dialogFocus(secondNode, () => {});
  assert.equal(f.document.body.style.getPropertyValue('overflow'), 'hidden');
  f.key('Escape', false, firstNode);
  assert.equal(f.document.activeElement, secondNode);
  secondAction.destroy();
  assert.equal(f.document.body.style.getPropertyValue('overflow'), 'hidden');
  firstAction.destroy();
  assert.equal(f.document.body.style.getPropertyValue('overflow'), 'clip');
});

test('detail transition is cancelled when its element unmounts', () => {
  const f = fixture();
  const action = f.exports.collectionEntrance(f.node);
  assert.equal(f.cancelled(), false);
  action.destroy();
  assert.equal(f.cancelled(), true);
});

test('sheet swipe dismisses after a firm pull or a short deliberate flick', () => {
  const { exports } = fixture();
  assert.equal(exports.shouldDismissSheetGesture(96, 900), true);
  assert.equal(exports.shouldDismissSheetGesture(56, 220), true);
  assert.equal(exports.shouldDismissSheetGesture(55, 120), false);
  assert.equal(exports.shouldDismissSheetGesture(56, 221), false);
});

test('sheet swipe ignores horizontal and invalid gesture measurements', () => {
  const { exports } = fixture();
  assert.equal(exports.shouldDismissSheetGesture(80, 140, 70), false);
  assert.equal(exports.shouldDismissSheetGesture(-80, 140, 0), false);
  assert.equal(exports.shouldDismissSheetGesture(Number.NaN, 140, 0), false);
});

test('drag reorder rounds by row height and caps large movements', () => {
  const { exports } = fixture();
  assert.equal(exports.reorderStepsForDrag(72, 64), 1);
  assert.equal(exports.reorderStepsForDrag(-160, 64), -3);
  assert.equal(exports.reorderStepsForDrag(5000, 64, 4), 4);
  assert.equal(exports.reorderStepsForDrag(20, 0), 0);
});

test('list drag only starts on its handle and releases the row before FLIP', () => {
  const f = fixture();
  const handle = new f.node.constructor();
  handle.closestSelectors = ['.list-reorder-handle'];
  const moves = [];
  const action = f.exports.listReorderGesture(f.node, steps => moves.push(steps));
  const pointer = (clientY, extra = {}) => ({
    isPrimary: true, button: 0, pointerId: 4, clientY, target: handle,
    preventDefault() { this.prevented = true; }, ...extra,
  });

  f.node.eventListeners.get('pointerdown')(pointer(0, { target: f.first }));
  assert.equal(f.node.classList.contains('list-reorder-dragging'), false);
  f.node.eventListeners.get('pointerdown')(pointer(0));
  assert.equal(f.node.classList.contains('list-reorder-dragging'), true);
  const move = pointer(88);
  f.node.eventListeners.get('pointermove')(move);
  assert.equal(move.prevented, true);
  f.node.eventListeners.get('pointerup')(pointer(88));
  assert.deepEqual(moves, [1]);
  assert.equal(f.node.classList.contains('list-reorder-dragging'), false);
  assert.equal(f.node.style.getPropertyValue('--list-reorder-y'), '');
  action.destroy();
  assert.equal(f.node.eventListeners.size, 0);
});

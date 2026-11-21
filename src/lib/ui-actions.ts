import { animateSharedRect, isReducedMotion, MOTION_DURATION } from './motion';

/** Keep arrow-key selection consistent across horizontal navigation strips. */
export function horizontalChoices(node: HTMLElement) {
  const keydown = (event: KeyboardEvent) => {
    if (event.altKey || event.ctrlKey || event.metaKey || !['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    const buttons = Array.from(node.children).filter((child): child is HTMLButtonElement => child instanceof HTMLButtonElement && !child.disabled);
    const current = buttons.findIndex(button => button.contains(event.target as Node));
    if (current < 0 || !buttons.length) return;
    const rtl = getComputedStyle(node).direction === 'rtl';
    const step = (event.key === 'ArrowRight' ? 1 : -1) * (rtl ? -1 : 1);
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? buttons.length - 1 : (current + step + buttons.length) % buttons.length;
    event.preventDefault(); event.stopPropagation();
    if (next === current) return;
    const button = buttons[next];
    button.focus({ preventScroll: true });
    button.click();
    if (node.scrollWidth > node.clientWidth) {
      const bounds = button.getBoundingClientRect();
      const viewport = node.getBoundingClientRect();
      const delta = bounds.left < viewport.left + 16 ? bounds.left - viewport.left - 16 : bounds.right > viewport.right - 16 ? bounds.right - viewport.right + 16 : 0;
      if (delta) node.scrollBy({ left: delta, behavior: isReducedMotion() ? 'auto' : 'smooth' });
    }
  };
  node.addEventListener('keydown', keydown);
  return { destroy() { node.removeEventListener('keydown', keydown); } };
}

const dialogStack: HTMLElement[] = [];
let releasePageScroll: (() => void) | null = null;
function lockPageScroll() {
  const elements = [document.documentElement, document.body];
  const saved = elements.map(element => ({ element, value: element.style.getPropertyValue('overflow'), priority: element.style.getPropertyPriority('overflow') }));
  for (const element of elements) element.style.setProperty('overflow', 'hidden', 'important');
  return () => {
    for (const { element, value, priority } of saved) {
      if (value) element.style.setProperty('overflow', value, priority);
      else element.style.removeProperty('overflow');
    }
  };
}

/** Animate the cover into its detail position, with a restrained fallback when no source exists. */
export function collectionEntrance(node: HTMLElement, source: DOMRect | { rect: DOMRect; borderRadius?: string } | null = null) {
  const target = node.querySelector<HTMLElement>('.collection-art-large') ?? node;
  const bounds = target.getBoundingClientRect();
  const sourceRect = source instanceof DOMRect ? source : source?.rect;
  const origin = sourceRect ?? new DOMRect(bounds.x, bounds.y + 8, bounds.width, bounds.height);
  const animation = animateSharedRect(origin, target, {
    duration: MOTION_DURATION.normal,
    sourceBorderRadius: source instanceof DOMRect ? undefined : source?.borderRadius,
  });
  return { destroy() { animation?.cancel(); } };
}

export function shouldDismissSheetGesture(distance: number, elapsedMs: number, horizontalDistance = 0): boolean {
  if (![distance, elapsedMs, horizontalDistance].every(Number.isFinite) || distance <= horizontalDistance * 1.2) return false;
  return distance >= 96 || (distance >= 56 && elapsedMs <= 220);
}

/** Trigger callback on ~400ms press without scrolling, suppressing the trailing click. */
export function longPress(node: HTMLElement, callback?: () => void) {
  let currentCallback = callback;
  let timer: number | null = null;
  let startX = 0;
  let startY = 0;
  let suppressClickUntil = 0;

  const clearTimer = () => {
    if (timer !== null) {
      window.clearTimeout(timer);
      timer = null;
    }
  };

  const onPointerDown = (event: PointerEvent) => {
    if (!currentCallback || !event.isPrimary || event.button > 0) return;
    if (event.target instanceof Element && event.target.closest('details, summary, .song-actions')) return;
    startX = event.clientX;
    startY = event.clientY;
    clearTimer();
    timer = window.setTimeout(() => {
      timer = null;
      suppressClickUntil = performance.now() + 450;
      currentCallback?.();
    }, 400);
  };

  const onPointerMove = (event: PointerEvent) => {
    if (timer === null) return;
    if (Math.hypot(event.clientX - startX, event.clientY - startY) > 10) clearTimer();
  };

  const onClickCapture = (event: MouseEvent) => {
    if (performance.now() < suppressClickUntil) {
      event.preventDefault();
      event.stopPropagation();
    }
  };

  node.addEventListener('pointerdown', onPointerDown, { passive: true });
  node.addEventListener('pointermove', onPointerMove, { passive: true });
  node.addEventListener('pointerup', clearTimer, { passive: true });
  node.addEventListener('pointercancel', clearTimer, { passive: true });
  node.addEventListener('click', onClickCapture, true);

  return {
    update(nextCallback?: () => void) {
      currentCallback = nextCallback;
    },
    destroy() {
      clearTimer();
      node.removeEventListener('pointerdown', onPointerDown);
      node.removeEventListener('pointermove', onPointerMove);
      node.removeEventListener('pointerup', clearTimer);
      node.removeEventListener('pointercancel', clearTimer);
      node.removeEventListener('click', onClickCapture, true);
    },
  };
}

/** Allow a deliberate downward drag from the sheet handle to dismiss the sheet. */
export function sheetDismissGesture(node: HTMLElement, initialDismiss: () => void) {
  let dismiss = initialDismiss;
  let pointerId: number | null = null;
  let startX = 0;
  let startY = 0;
  let startTime = 0;
  let distance = 0;
  let horizontalDistance = 0;
  let settleTimer: number | null = null;
  let dismissTimer: number | null = null;

  const clearVisualState = () => {
    node.classList.remove('sheet-gesture-dragging', 'sheet-gesture-settling', 'sheet-gesture-dismissing');
    node.style.removeProperty('--sheet-gesture-y');
    node.parentElement?.classList.remove('sheet-dismiss-in-progress');
  };

  const settle = () => {
    node.classList.remove('sheet-gesture-dragging', 'sheet-gesture-dismissing');
    node.classList.add('sheet-gesture-settling');
    node.style.setProperty('--sheet-gesture-y', '0px');
    if (settleTimer !== null) window.clearTimeout(settleTimer);
    settleTimer = window.setTimeout(() => {
      node.classList.remove('sheet-gesture-settling');
      node.style.removeProperty('--sheet-gesture-y');
      settleTimer = null;
    }, 190);
  };

  const onPointerDown = (event: PointerEvent) => {
    const target = event.target instanceof Element ? event.target : null;
    if (!event.isPrimary || event.pointerType === 'mouse' || dismissTimer !== null || !target?.closest('.sheet-handle')) return;
    pointerId = event.pointerId;
    startX = event.clientX;
    startY = event.clientY;
    startTime = performance.now();
    distance = 0;
    horizontalDistance = 0;
    if (settleTimer !== null) window.clearTimeout(settleTimer);
    settleTimer = null;
    node.classList.remove('sheet-gesture-settling', 'sheet-gesture-dismissing');
    node.classList.add('sheet-gesture-dragging');
    try { node.setPointerCapture(event.pointerId); } catch { /* Capture may be unavailable in embedded webviews. */ }
  };

  const onPointerMove = (event: PointerEvent) => {
    if (event.pointerId !== pointerId) return;
    distance = Math.max(0, event.clientY - startY);
    horizontalDistance = Math.abs(event.clientX - startX);
    const offset = distance > horizontalDistance * 1.2 ? Math.min(distance, Math.max(160, node.clientHeight * 0.85)) : 0;
    node.style.setProperty('--sheet-gesture-y', `${offset}px`);
    if (offset > 0) event.preventDefault();
  };

  const finishPointer = (event: PointerEvent, cancelled = false) => {
    if (event.pointerId !== pointerId) return;
    const shouldDismiss = !cancelled && shouldDismissSheetGesture(distance, performance.now() - startTime, horizontalDistance);
    pointerId = null;
    try { if (node.hasPointerCapture(event.pointerId)) node.releasePointerCapture(event.pointerId); } catch { /* Ignore detached pointer captures. */ }
    if (!shouldDismiss) { settle(); return; }
    if (isReducedMotion()) { dismiss(); return; }

    node.classList.remove('sheet-gesture-dragging', 'sheet-gesture-settling');
    node.classList.add('sheet-gesture-dismissing');
    node.style.setProperty('--sheet-gesture-y', '110%');
    node.parentElement?.classList.add('sheet-dismiss-in-progress');
    dismissTimer = window.setTimeout(() => {
      dismissTimer = null;
      dismiss();
    }, 160);
  };
  const onPointerUp = (event: PointerEvent) => finishPointer(event);
  const onPointerCancel = (event: PointerEvent) => finishPointer(event, true);

  node.addEventListener('pointerdown', onPointerDown);
  node.addEventListener('pointermove', onPointerMove);
  node.addEventListener('pointerup', onPointerUp);
  node.addEventListener('pointercancel', onPointerCancel);

  return {
    update(nextDismiss: () => void) { dismiss = nextDismiss; },
    destroy() {
      node.removeEventListener('pointerdown', onPointerDown);
      node.removeEventListener('pointermove', onPointerMove);
      node.removeEventListener('pointerup', onPointerUp);
      node.removeEventListener('pointercancel', onPointerCancel);
      if (settleTimer !== null) window.clearTimeout(settleTimer);
      if (dismissTimer !== null) window.clearTimeout(dismissTimer);
      clearVisualState();
    },
  };
}

export function reorderStepsForDrag(deltaY: number, rowHeight: number, maxSteps = 20): number {
  if (![deltaY, rowHeight, maxSteps].every(Number.isFinite) || rowHeight <= 0 || maxSteps < 1) return 0;
  const steps = Math.sign(deltaY) * Math.round(Math.abs(deltaY) / rowHeight);
  return Math.max(-Math.floor(maxSteps), Math.min(Math.floor(maxSteps), steps));
}

/** Reorder a row from its dedicated handle while retaining keyboard move controls. */
export function listReorderGesture(node: HTMLElement, initialMove: (steps: number) => void) {
  let move = initialMove;
  let pointerId: number | null = null;
  let startY = 0;
  let rowHeight = 1;
  let deltaY = 0;
  let settleTimer: number | null = null;

  const settle = () => {
    node.classList.remove('list-reorder-dragging');
    node.classList.add('list-reorder-settling');
    node.style.setProperty('--list-reorder-y', '0px');
    if (settleTimer !== null) window.clearTimeout(settleTimer);
    settleTimer = window.setTimeout(() => {
      node.classList.remove('list-reorder-settling');
      node.style.removeProperty('--list-reorder-y');
      settleTimer = null;
    }, 180);
  };

  const onPointerDown = (event: PointerEvent) => {
    const target = event.target instanceof Element ? event.target : null;
    if (!event.isPrimary || event.button !== 0 || pointerId !== null || !target?.closest('.list-reorder-handle')) return;
    pointerId = event.pointerId;
    startY = event.clientY;
    deltaY = 0;
    rowHeight = Math.max(1, node.getBoundingClientRect().height);
    if (settleTimer !== null) window.clearTimeout(settleTimer);
    settleTimer = null;
    node.classList.remove('list-reorder-settling');
    node.classList.add('list-reorder-dragging');
    try { node.setPointerCapture(event.pointerId); } catch { /* Pointer capture may be unavailable in embedded webviews. */ }
  };

  const onPointerMove = (event: PointerEvent) => {
    if (event.pointerId !== pointerId) return;
    deltaY = event.clientY - startY;
    const limit = rowHeight * 4;
    node.style.setProperty('--list-reorder-y', `${Math.max(-limit, Math.min(limit, deltaY))}px`);
    if (Math.abs(deltaY) > 6) event.preventDefault();
  };

  const finishPointer = (event: PointerEvent, cancelled = false) => {
    if (event.pointerId !== pointerId) return;
    const steps = cancelled ? 0 : reorderStepsForDrag(deltaY, rowHeight, 4);
    pointerId = null;
    try { if (node.hasPointerCapture(event.pointerId)) node.releasePointerCapture(event.pointerId); } catch { /* Ignore detached pointer captures. */ }
    if (!steps) { settle(); return; }
    // Return the dragged row to its old layout position before Svelte's FLIP
    // transition measures the reordered list. Keeping our transform active
    // here would mask FLIP and make the row snap to its new slot.
    node.classList.remove('list-reorder-dragging', 'list-reorder-settling');
    node.style.removeProperty('--list-reorder-y');
    move(steps);
  };
  const onPointerUp = (event: PointerEvent) => finishPointer(event);
  const onPointerCancel = (event: PointerEvent) => finishPointer(event, true);

  node.addEventListener('pointerdown', onPointerDown);
  node.addEventListener('pointermove', onPointerMove);
  node.addEventListener('pointerup', onPointerUp);
  node.addEventListener('pointercancel', onPointerCancel);

  return {
    update(nextMove: (steps: number) => void) { move = nextMove; },
    destroy() {
      node.removeEventListener('pointerdown', onPointerDown);
      node.removeEventListener('pointermove', onPointerMove);
      node.removeEventListener('pointerup', onPointerUp);
      node.removeEventListener('pointercancel', onPointerCancel);
      if (settleTimer !== null) window.clearTimeout(settleTimer);
      node.classList.remove('list-reorder-dragging', 'list-reorder-settling');
      node.style.removeProperty('--list-reorder-y');
    },
  };
}

/** Dialog focus is contained while open and returned to its trigger on dismissal. */
export function dialogFocus(node: HTMLElement, close: () => void) {
  const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  if (!dialogStack.length) releasePageScroll = lockPageScroll();
  dialogStack.push(node);
  const selector = 'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), summary, [tabindex]';
  const controls = () => Array.from(node.querySelectorAll<HTMLElement>(selector)).filter(item => item.tabIndex >= 0 && !item.matches(':disabled') && !item.closest('[inert]') && item.getClientRects().length > 0);
  node.focus({ preventScroll: true });
  function keydown(event: KeyboardEvent) {
    if (dialogStack[dialogStack.length - 1] !== node || event.defaultPrevented) return;
    if (event.key === 'Escape') { event.preventDefault(); event.stopPropagation(); close(); return; }
    if (event.key !== 'Tab') return;
    const items = controls();
    const first = items[0];
    const last = items[items.length - 1];
    if (!first || !last) { event.preventDefault(); node.focus(); return; }
    if (event.shiftKey && (document.activeElement === first || document.activeElement === node)) {
      event.preventDefault(); last.focus();
    } else if (!event.shiftKey && (document.activeElement === last || document.activeElement === node)) {
      event.preventDefault(); first.focus();
    }
  }
  node.addEventListener('keydown', keydown);
  return { destroy() {
    node.removeEventListener('keydown', keydown);
    const wasTop = dialogStack[dialogStack.length - 1] === node;
    const index = dialogStack.indexOf(node);
    if (index >= 0) dialogStack.splice(index, 1);
    if (!dialogStack.length) { releasePageScroll?.(); releasePageScroll = null; }
    const remaining = dialogStack[dialogStack.length - 1];
    if (wasTop) {
      if (previous?.isConnected && (!remaining || remaining.contains(previous))) previous.focus({ preventScroll: true });
      else remaining?.focus({ preventScroll: true });
    }
  } };
}

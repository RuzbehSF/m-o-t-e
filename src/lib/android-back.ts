import { invoke } from '@tauri-apps/api/core';
import { onBackButtonPress } from '@tauri-apps/api/app';

type BackAction = () => boolean;

declare global {
  interface Window {
    __MOTE_HANDLE_BACK__?: () => boolean;
  }
}

async function minimizeAtRoot() {
  try {
    await invoke('minimize_app');
  } catch {
    // Browser / desktop preview fallback
  }
}

/** Registers MOTE's direct native Android Back bridge and Tauri listener without ever terminating the playback process. */
export function registerAndroidBack(handleBackAction: BackAction): () => void {
  let disposed = false;
  let unregisterPluginListener: (() => void) | null = null;
  let lastBackHandledAt = 0;

  const invokeBack = (): boolean => {
    const now = performance.now();
    if (now - lastBackHandledAt < 90) return true;
    const consumed = handleBackAction();
    if (consumed) {
      lastBackHandledAt = now;
    }
    return consumed;
  };

  if (typeof window !== 'undefined') {
    window.__MOTE_HANDLE_BACK__ = invokeBack;
  }

  void onBackButtonPress(async () => {
    if (!invokeBack()) await minimizeAtRoot();
  }).then((listener) => {
    if (disposed) void listener.unregister();
    else unregisterPluginListener = () => { void listener.unregister(); };
  }).catch(() => {
    // Direct native bridge via AudioPlugin OnBackPressedCallback handles Android hardware/gesture Back.
  });

  return () => {
    disposed = true;
    if (typeof window !== 'undefined' && window.__MOTE_HANDLE_BACK__ === invokeBack) {
      delete window.__MOTE_HANDLE_BACK__;
    }
    unregisterPluginListener?.();
    unregisterPluginListener = null;
  };
}

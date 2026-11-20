import { exit, onBackButtonPress } from '@tauri-apps/api/app';

type BackAction = () => boolean;

async function exitAtRoot() {
  try {
    await exit(0);
  } catch {
    window.history.back();
  }
}

/** Registers Tauri's Android Back callback and installs a history fallback only if registration fails. */
export function registerAndroidBack(handleBackAction: BackAction): () => void {
  let disposed = false;
  let unregisterPluginListener: (() => void) | null = null;
  let fallbackInstalled = false;

  const installHistoryFallback = (error: unknown) => {
    if (disposed || fallbackInstalled) return;
    fallbackInstalled = true;
    console.warn('MOTE could not register the native Back callback; using WebView history fallback.', error);

    const pushBackGuard = () => window.history.pushState({ __moteBackGuard: true }, '', window.location.href);
    const onPopState = () => {
      if (handleBackAction()) pushBackGuard();
      else void exitAtRoot();
    };

    try {
      pushBackGuard();
      window.addEventListener('popstate', onPopState);
      unregisterPluginListener = () => window.removeEventListener('popstate', onPopState);
    } catch (fallbackError) {
      console.error('MOTE could not install its Back fallback.', fallbackError);
    }
  };

  void onBackButtonPress(async () => {
    if (!handleBackAction()) await exitAtRoot();
  }).then((listener) => {
    if (disposed) void listener.unregister();
    else unregisterPluginListener = () => { void listener.unregister(); };
  }).catch(installHistoryFallback);

  return () => {
    disposed = true;
    unregisterPluginListener?.();
    unregisterPluginListener = null;
  };
}

import {
  invoke as tauriInvoke,
  isTauri,
  type InvokeArgs,
  type InvokeOptions,
} from '@tauri-apps/api/core';

export const nativeFeaturesAvailable = isTauri();

export class NativeFeatureUnavailableError extends Error {
  readonly code = 'NATIVE_FEATURE_UNAVAILABLE';

  constructor(message = 'This action is available in the installed MOTE app.') {
    super(message);
    this.name = 'NativeFeatureUnavailableError';
  }
}

export function isNativeFeatureUnavailable(error: unknown): error is NativeFeatureUnavailableError {
  return error instanceof NativeFeatureUnavailableError || (
    typeof error === 'object' && error !== null &&
    'code' in error && error.code === 'NATIVE_FEATURE_UNAVAILABLE'
  );
}

export function invokeNative<T>(command: string, args?: InvokeArgs, options?: InvokeOptions): Promise<T> {
  if (!nativeFeaturesAvailable) return Promise.reject(new NativeFeatureUnavailableError());
  return tauriInvoke<T>(command, args, options);
}

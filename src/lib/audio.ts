import { invokeNative as invoke, nativeFeaturesAvailable } from './native-bridge';

export interface PlaybackState {
  hasTrack: boolean;
  trackId?: number | null;
  artworkKey: string;
  queueRevision: number;
  queueUpdating: boolean;
  queueCount: number;
  queueIndex: number;
  title: string;
  artist: string;
  playing: boolean;
  repeatMode: 'off' | 'all' | 'one';
  shuffleEnabled: boolean;
  hasNext: boolean;
  hasPrevious: boolean;
  positionMs: number;
  durationMs: number;
  error: string | null;
  sleepTimerActive?: boolean;
  sleepTimerEndOfTrack?: boolean;
  sleepTimerRemainingMs?: number;
}
export const nativeAudioAvailable = nativeFeaturesAvailable;
export const chooseAudio = () => invoke<{ cancelled: boolean }>('choose_audio');
export const getPlaybackState = () => invoke<PlaybackState>('playback_state');
export interface QueueItem { index: number; title: string; artist: string }
export interface QueuePage { items: QueueItem[]; count: number; currentIndex: number; revision: number }
export const getQueuePage = (offset = 0, expectedRevision: number | null = null) => invoke<QueuePage>('queue_page', { offset, expectedRevision });
export const selectQueueItem = (index: number, revision: number) => invoke<void>('select_queue_item', { index, revision });
export const removeQueueItem = (index: number, revision: number) => invoke<void>('remove_queue_item', { index, revision });
export const moveQueueItem = (index: number, revision: number, down: boolean) => invoke<void>('move_queue_item', { index, revision, down });
export const clearQueue = (revision: number) => invoke<void>('clear_queue', { revision });
export const getCurrentArtwork = () => invoke<string | null>('current_artwork');
export const togglePlayback = () => invoke<void>('toggle_playback');
export const setRepeatMode = (mode: PlaybackState['repeatMode']) => invoke<void>('set_repeat_mode', { mode });
export const setShuffle = (enabled: boolean) => invoke<void>('set_shuffle', { enabled });
export const skipNext = () => invoke<void>('skip_next');
export const skipPrevious = () => invoke<void>('skip_previous');
export const seekPlayback = (positionMs: number) => invoke<void>('seek_playback', { positionMs });
export const setSleepTimer = (minutes: number | null, endOfTrack = false) =>
  invoke<void>('set_sleep_timer', { minutes, endOfTrack });
export const setAudioEqualizer = (enabled: boolean, bandsDb: number[]) =>
  invoke<void>('set_audio_equalizer', { enabled, bandsDb });
export const cancelSleepTimer = () => invoke<void>('cancel_sleep_timer');
export function formatTime(milliseconds: number): string {
  const seconds = Math.floor(milliseconds / 1000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
}

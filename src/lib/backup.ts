import type {
  BackupMetadataOverride,
  BackupTrackRef,
  UserDataBackup,
} from './library';

export const MAX_BACKUP_BYTES = 20 * 1024 * 1024;

export type ParsedUserDataBackup = UserDataBackup;

export interface BackupSummary {
  favorites: number;
  playlists: number;
  tracks: number;
  metadataOverrides?: number;
}

function object(value: unknown): Record<string, unknown> {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error('This is not a MOTE backup object.');
  return value as Record<string, unknown>;
}
function optionalText(value: unknown): string | null {
  if (value === null || value === undefined) return null;
  if (typeof value !== 'string') throw new Error('A song has invalid artist or album information.');
  return value;
}
function track(value: unknown): BackupTrackRef {
  const item = object(value);
  if (typeof item.title !== 'string' || typeof item.uri !== 'string') throw new Error('A song is missing its title or file reference.');
  return { title: item.title, uri: item.uri, artist: optionalText(item.artist), album: optionalText(item.album) };
}
function metadataOverride(value: unknown): BackupMetadataOverride {
  const item = object(value);
  if (typeof item.fieldKey !== 'string' || !item.fieldKey.trim() || typeof item.value !== 'string') {
    throw new Error('A metadata override has an invalid field or value.');
  }
  return { track: track(item.track), fieldKey: item.fieldKey, value: item.value };
}
function optionalArray<T>(value: unknown, field: string, parseItem: (item: unknown) => T): T[] | undefined {
  if (value === undefined || value === null) return undefined;
  if (!Array.isArray(value)) throw new Error(`The backup has an invalid ${field} list.`);
  return value.map(parseItem);
}

export function parseBackup(text: string): UserDataBackup {
  if (new Blob([text]).size > MAX_BACKUP_BYTES) throw new Error('Choose a backup smaller than 20 MB.');
  let value: unknown;
  try { value = JSON.parse(text.replace(/^\uFEFF/, '').trim()); }
  catch { throw new Error('The backup is not valid JSON. Choose a MOTE backup file or paste its complete contents.'); }
  const backup = object(value);
  if (backup.version !== 1 && backup.version !== 2) {
    throw new Error('This backup version is not supported. Use a version 1 or 2 MOTE backup.');
  }
  if (typeof backup.exportedAt !== 'number' || !Number.isSafeInteger(backup.exportedAt) || backup.exportedAt < 0) throw new Error('The backup has an invalid export date.');
  if (!Array.isArray(backup.favorites) || !Array.isArray(backup.playlists)) throw new Error('The backup is missing favorites or playlists.');
  const parsed: UserDataBackup = {
    version: backup.version,
    exportedAt: backup.exportedAt,
    favorites: backup.favorites.map(track),
    playlists: backup.playlists.map(entry => {
      const playlist = object(entry);
      if (typeof playlist.name !== 'string' || !playlist.name.trim() || !Array.isArray(playlist.tracks)) throw new Error('A playlist has an invalid name or song list.');
      return { name: playlist.name, tracks: playlist.tracks.map(track) };
    }),
  };
  if (backup.version === 2) {
    const metadataOverrides = optionalArray(backup.metadataOverrides, 'metadataOverrides', metadataOverride);
    if (metadataOverrides !== undefined) parsed.metadataOverrides = metadataOverrides;
  }
  return parsed;
}

export function summarizeBackup(backup: UserDataBackup): BackupSummary {
  const summary: BackupSummary = {
    favorites: backup.favorites.length,
    playlists: backup.playlists.length,
    tracks: backup.playlists.reduce((count, playlist) => count + playlist.tracks.length, 0),
  };
  if (Array.isArray(backup.metadataOverrides)) summary.metadataOverrides = backup.metadataOverrides.length;
  return summary;
}

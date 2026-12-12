import { invokeNative as invoke } from './native-bridge';
import { isTauri } from '@tauri-apps/api/core';

export interface LibraryTrack {
  id: number;
  title: string;
  artist: string | null;
  album: string | null;
  genre: string | null;
  trackNumber: number | null;
  discNumber: number | null;
  year: number | null;
  durationMs: number | null;
  favorite: boolean;
  playCount?: number;
  previewArtwork?: string;
}

export const scanLibrary = () => invoke<number>('scan_library');
export const autoSyncLibrary = () => invoke<number | null>('auto_sync_library');
export const scanFolder = () => invoke<number | null>('scan_folder');
export const rescanRegisteredFolders = () => invoke<number>('rescan_registered_folders');
export interface FolderSource { id: number; displayName: string; trackCount: number }
export interface FolderGrantCleanupResult { releasedCount: number; deferredCount: number; failedCount: number }
export interface FolderSourceRemovalResult { grantCleanup: FolderGrantCleanupResult }
export const getFolderSources = () => invoke<FolderSource[]>('folder_sources');
export const removeFolderSource = (sourceId: number) => invoke<FolderSourceRemovalResult>('remove_folder_source', { sourceId });
export const syncFolderGrants = () => invoke<FolderGrantCleanupResult>('sync_folder_grants');
export type TrackSort = 'title' | 'artist' | 'album' | 'duration' | 'recent';
export const getLibraryTracks = (offset = 0, favoritesOnly = false, sort: TrackSort = 'title') =>
  invoke<LibraryTrack[]>('library_tracks', { offset, favoritesOnly, sort });
export const setFavorite = (id: number, favorite: boolean) => invoke<void>('set_favorite', { id, favorite });
export const playLibraryTrack = (id: number) => invoke<void>('play_library_track', { id });
export const playLibraryQueue = (trackIds: number[], startIndex: number) =>
  invoke<void>('play_library_queue', { trackIds, startIndex });
export const playSearchResults = (query: string, startTrackId: number) =>
  invoke<void>('play_search_results', { query, startTrackId });
export const playLibraryShuffled = () => invoke<void>('play_library_shuffled');
export const playLibrarySorted = (sort: TrackSort, favoritesOnly = false, startTrackId: number | null = null) =>
  invoke<void>('play_library_sorted', { sort, favoritesOnly, startTrackId });
export const appendLibraryTrack = (id: number, playNext = false) => invoke<void>('append_library_track', { id, playNext });
export const appendLibraryTracks = (trackIds: number[], playNext = false) =>
  invoke<void>('append_library_tracks', { trackIds, playNext });
export const syncPlaybackHistory = () => invoke<number>('sync_playback_history');
export const getRecentlyPlayedTracks = (offset = 0) => invoke<LibraryTrack[]>('recently_played_tracks', { offset });

export interface LibraryStats {
  trackCount: number;
  albumCount: number;
  artistCount: number;
  playlistCount: number;
  favoriteCount: number;
  totalDurationMs: number;
}
export const getLibraryStats = () => invoke<LibraryStats>('library_stats');

export interface MetadataIssueTrack {
  id: number;
  uri: string;
  title: string;
  artist: string | null;
  album: string | null;
  genre: string | null;
  year: number | null;
  missingFields: string[];
}
export interface LibraryHealthReport {
  totalTracks: number;
  missingArtist: number;
  missingAlbum: number;
  missingGenre: number;
  missingYear: number;
  missingTrackNumber: number;
  issueTracks: MetadataIssueTrack[];
}
export const getLibraryHealth = async (): Promise<LibraryHealthReport> => {
  if (!isTauri()) return { totalTracks: 0, missingArtist: 0, missingAlbum: 0, missingGenre: 0, missingYear: 0, missingTrackNumber: 0, issueTracks: [] };
  return invoke<LibraryHealthReport>('library_health');
};

export interface LibraryAlbum {
  title: string;
  artist: string | null;
  year: number | null;
  trackCount: number;
  durationMs: number;
  coverTrackId: number;
}
export interface LibraryArtist {
  name: string;
  albumCount: number;
  trackCount: number;
}
export interface LibrarySearchResults {
  tracks: LibraryTrack[];
  albums: LibraryAlbum[];
  artists: LibraryArtist[];
  playlists: Playlist[];
}
export const getAlbums = (offset = 0) => invoke<LibraryAlbum[]>('library_albums', { offset });
export const getArtists = (offset = 0) => invoke<LibraryArtist[]>('library_artists', { offset });
export const getAlbumTracks = (album: string, artist: string | null, offset = 0) =>
  invoke<LibraryTrack[]>('album_tracks', { album, artist, offset });
export const getArtistTracks = (artist: string, offset = 0) => invoke<LibraryTrack[]>('artist_tracks', { artist, offset });
export const playAlbum = (album: string, artist: string | null, startTrackId: number) =>
  invoke<void>('play_album', { album, artist, startTrackId });
export const playArtist = (artist: string, startTrackId: number) => invoke<void>('play_artist', { artist, startTrackId });

export const searchTracks = (query: string, offset = 0) => invoke<LibraryTrack[]>('search_tracks', { query, offset });
export const searchLibrary = (query: string, offset = 0, includeCollections = true) =>
  invoke<LibrarySearchResults>('search_library', { query, offset, includeCollections });
export const searchAlbums = (query: string) => invoke<LibraryAlbum[]>('search_albums', { query });
export const searchArtists = (query: string) => invoke<LibraryArtist[]>('search_artists', { query });
export const searchPlaylists = (query: string) => invoke<Playlist[]>('search_playlists', { query });

const sortOptions: TrackSort[] = ['title', 'artist', 'album', 'duration', 'recent'];
export function readSortPreference(): TrackSort {
  try {
    const stored = localStorage.getItem('mote-library-sort');
    return sortOptions.find(option => option === stored) ?? 'recent';
  } catch { return 'recent'; }
}
export function saveSortPreference(sort: TrackSort): void {
  try { localStorage.setItem('mote-library-sort', sort); } catch { /* Storage can be unavailable; keep the session choice. */ }
}

export interface Playlist { id: number; name: string; trackCount: number }
export interface PlaylistItem { id: number; trackId: number; title: string; available: boolean }
export const listPlaylists = () => invoke<Playlist[]>('playlists');
export const listPlaylistItems = (playlistId: number, offset = 0, limit = 100) =>
  invoke<PlaylistItem[]>('playlist_items', { playlistId, offset, limit });
export const getRandomPlaylistItem = (playlistId: number) =>
  invoke<number | null>('random_playlist_item', { playlistId });
export const createPlaylist = (name: string) => invoke<number>('create_playlist', { name });
export const renamePlaylist = (id: number, name: string) => invoke<void>('rename_playlist', { id, name });
export const deletePlaylist = (id: number) => invoke<void>('delete_playlist', { id });
export const addPlaylistTrack = (playlistId: number, trackId: number) => invoke<number>('add_playlist_track', { playlistId, trackId });
export const addPlaylistTracks = (playlistId: number, trackIds: number[]) =>
  invoke<number>('add_playlist_tracks', { playlistId, trackIds });
export const removePlaylistItem = (playlistId: number, itemId: number) => invoke<void>('remove_playlist_item', { playlistId, itemId });
export const movePlaylistItem = (playlistId: number, itemId: number, down: boolean) => invoke<boolean>('move_playlist_item', { playlistId, itemId, down });
export const playPlaylist = (playlistId: number, startItemId: number | null = null) => invoke<void>('play_playlist', { playlistId, startItemId });

export interface TrackDetails {
  id: number;
  uri: string;
  title: string;
  artist: string | null;
  album: string | null;
  genre: string | null;
  trackNumber: number | null;
  discNumber: number | null;
  year: number | null;
  durationMs: number | null;
  available: boolean;
  sourceName: string | null;
}
export const getTrackDetails = (id: number) => invoke<TrackDetails | null>('track_details', { id });
export const getTrackDetailsByUri = (uri: string) => invoke<TrackDetails | null>('track_details_by_uri', { uri });
export type TrackMetadataUpdate = Pick<TrackDetails, 'title' | 'artist' | 'album' | 'genre' | 'trackNumber' | 'discNumber' | 'year'>;
export const updateTrackMetadata = (id: number, metadata: TrackMetadataUpdate) =>
  invoke<TrackDetails>('update_track_metadata', { id, metadata });
export const shareTracks = (trackIds: number[]) => invoke<void>('share_tracks', { trackIds });
export const deleteTrackFromDevice = (id: number) => invoke<void>('delete_track_from_device', { id });

export interface BackupTrackRef {
  title: string;
  artist: string | null;
  album: string | null;
  uri: string;
}
export interface BackupPlaylist {
  name: string;
  tracks: BackupTrackRef[];
}
export interface BackupMetadataOverride {
  track: BackupTrackRef;
  fieldKey: string;
  value: string;
}
export interface UserDataBackup {
  version: number;
  exportedAt: number;
  favorites: BackupTrackRef[];
  playlists: BackupPlaylist[];
  metadataOverrides?: BackupMetadataOverride[];
}
export interface ImportSummary {
  favoritesRestored: number;
  playlistsRestored: number;
  playlistTracksRestored: number;
}
export const exportUserData = () => invoke<UserDataBackup>('export_user_data');
export const importUserData = (backup: UserDataBackup) => invoke<ImportSummary>('import_user_data', { backup });
export const clearPlaybackHistory = () => invoke<void>('clear_playback_history');
export const rebuildLibraryIndex = () => invoke<void>('rebuild_library_index');

export const getUserPreference = (key: string) => invoke<string | null>('user_preference', { key });
export const setUserPreference = (key: string, value: string) => invoke<void>('set_user_preference', { key, value });
export const recordListeningSession = (sessionId: string, trackId: number, startedAt: number, durationMs: number, completed: boolean, skipped: boolean, localHour: number, sourceContext?: string) =>
  invoke<void>('record_listening_session', { sessionId, trackId, startedAt, durationMs, completed, skipped, localHour, sourceContext: sourceContext ?? null });

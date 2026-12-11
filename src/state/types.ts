import type { SelectOption } from '../lib/CustomSelect.svelte';
import type { Tab } from '../lib/BottomNavigation.svelte';
import type { LibraryAlbum, LibraryArtist, Playlist, TrackSort } from '../lib/library';

export type LibraryCategory = 'Hub' | 'Songs' | 'Albums' | 'Artists' | 'Playlists';
export type SearchCategory = 'All' | 'Songs' | 'Albums' | 'Artists';
export type SongSortChoice = TrackSort | 'played';
export type AlbumSort = 'title' | 'artist' | 'year' | 'tracks';
export type ArtistSort = 'name' | 'tracks' | 'albums';
export type PlaylistSort = 'name' | 'tracks' | 'recent';
export type SettingsPage = 'playback' | 'library' | 'backup';
export type SelectionKind = 'songs' | 'albums' | 'artists' | 'playlists';

export interface NavSnapshot {
  tab: Tab;
  libraryCategory: LibraryCategory;
  selectedAlbum: LibraryAlbum | null;
  selectedArtist: LibraryArtist | null;
  selectedPlaylist: Playlist | null;
}

export type CoverlessPalette = {
  stops: [string, string, string];
  particles: string[];
};

export const PLAYLIST_PAGE_SIZE = 100;
export const EQ_BAND_LABELS = ['60 hz', '250 hz', '1 khz', '4 khz', '12 khz'] as const;
export const EQ_BAND_SHORT = ['60', '250', '1k', '4k', '12k'] as const;
export const EQ_BAND_UNITS = ['hz', 'hz', 'khz', 'khz', 'khz'] as const;
export const EQ_PRESETS: { name: string; bands: number[] }[] = [
  { name: 'flat', bands: [0, 0, 0, 0, 0] },
  { name: 'warm', bands: [3, 2, 0, -1, -2] },
  { name: 'acoustic', bands: [2, 1, 1, 2, 1] },
  { name: 'vocal', bands: [-2, 0, 3, 2, 0] },
  { name: 'bass', bands: [5, 3, 0, 0, 1] },
];

export const COVER_PRESETS: { value: string; label: string }[] = [
  { value: 'default', label: 'album art' },
  { value: 'mote', label: 'mote mark' },
  { value: 'charcoal', label: 'charcoal' },
  { value: 'ivory', label: 'ivory' },
];

export const nativeOnlyNotice = 'this action is available in the installed mote android app.';

export const sortSelectOptions: SelectOption[] = [
  { value: 'recent', label: 'recently added' },
  { value: 'played', label: 'recently played' },
  { value: 'title', label: 'title' },
  { value: 'artist', label: 'artist' },
];

export const albumSortOptions: SelectOption[] = [
  { value: 'title', label: 'title' },
  { value: 'artist', label: 'artist' },
  { value: 'year', label: 'year' },
  { value: 'tracks', label: 'songs' },
];

export const artistSortOptions: SelectOption[] = [
  { value: 'name', label: 'a–z' },
  { value: 'tracks', label: 'most songs' },
  { value: 'albums', label: 'most albums' },
];

export const playlistSortOptions: SelectOption[] = [
  { value: 'name', label: 'a–z' },
  { value: 'tracks', label: 'songs' },
  { value: 'recent', label: 'newest' },
];

export const subCategories: { id: Exclude<LibraryCategory, 'Hub'>; label: string }[] = [
  { id: 'Songs', label: 'songs' },
  { id: 'Albums', label: 'albums' },
  { id: 'Artists', label: 'artists' },
  { id: 'Playlists', label: 'playlists' },
];

export const searchCategories: SearchCategory[] = ['All', 'Songs', 'Albums', 'Artists'];

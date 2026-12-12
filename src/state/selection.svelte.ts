import { SvelteSet } from 'svelte/reactivity';
import { nativeAudioAvailable, setShuffle } from '../lib/audio';
import { evictArtworkCacheKey } from '../lib/artwork';
import {
  appendLibraryTracks,
  deletePlaylist,
  deleteTrackFromDevice,
  getAlbumTracks,
  getArtistTracks,
  listPlaylistItems,
  playLibraryQueue,
  setFavorite,
  shareTracks,
  type LibraryAlbum,
  type LibraryTrack,
} from '../lib/library';
import { dialogs } from './dialogs.svelte';
import { library } from './library.svelte';
import { nav } from './navigation.svelte';
import { player } from './playback.svelte';
import { search } from './search.svelte';
import { theme } from './theme.svelte';
import type { SelectionKind } from './types';

const EMPTY_STRING_SET = new Set<string>();

export function albumKey(album: LibraryAlbum): string {
  return `${album.title}\0${album.artist ?? ''}`;
}

class SelectionStore {
  selectionKind = $state<SelectionKind | null>(null);
  readonly selectedIds = new SvelteSet<string>();
  selectedSongIdSet = $derived(this.selectionKind === 'songs' ? this.selectedIds : EMPTY_STRING_SET);
  selectionMenuOpen = $state(false);
  selectionBusy = $state(false);
  batchDeleteConfirmOpen = $state(false);

  isSelected = (kind: SelectionKind, key: string): boolean => {
    return this.selectionKind === kind && this.selectedIds.has(key);
  };

  enterSelection = (kind: SelectionKind, key: string) => {
    theme.triggerHaptic(15);
    this.selectionKind = kind;
    this.selectedIds.clear();
    this.selectedIds.add(key);
    this.selectionMenuOpen = false;
  };

  toggleSelection = (kind: SelectionKind, key: string) => {
    if (this.selectionKind !== kind) {
      this.enterSelection(kind, key);
      return;
    }
    if (this.selectedIds.has(key)) {
      this.selectedIds.delete(key);
      if (this.selectedIds.size === 0) this.clearSelection();
    } else {
      this.selectedIds.add(key);
    }
  };

  clearSelection = () => {
    this.selectionKind = null;
    this.selectedIds.clear();
    this.selectionMenuOpen = false;
    this.selectionBusy = false;
    this.batchDeleteConfirmOpen = false;
  };

  currentSelectableKeys = (): string[] => {
    if (this.selectionKind === 'songs') {
      if (nav.tab === 'Home') return player.homeRecentTracks.map(t => String(t.id));
      if (nav.tab === 'Search') return search.searchResults.map(t => String(t.id));
      if (nav.tab === 'Library') {
        if (library.selectedAlbum || library.selectedArtist) return library.collectionTracks.map(t => String(t.id));
        if (nav.libraryCategory === 'Songs') return library.displayedSongs.map(t => String(t.id));
        return library.recentlyPlayed.slice(0, 8).map(t => String(t.id));
      }
      return [];
    }
    if (this.selectionKind === 'albums') return library.displayedAlbums.map(albumKey);
    if (this.selectionKind === 'artists') return library.displayedArtists.map(a => a.name);
    if (this.selectionKind === 'playlists') return library.displayedPlaylists.map(p => String(p.id));
    return [];
  };

  allCurrentSelected = $derived.by(() => {
    const keys = this.currentSelectableKeys();
    return keys.length > 0 && keys.every(k => this.selectedIds.has(k));
  });

  selectAllCurrent = () => {
    const keys = this.currentSelectableKeys();
    if (!keys.length) return;
    if (this.allCurrentSelected) {
      this.clearSelection();
    } else {
      this.selectedIds.clear();
      for (const k of keys) this.selectedIds.add(k);
    }
  };

  clearOnContextChange = () => {
    void nav.tab;
    void nav.libraryCategory;
    void nav.settings;
    void nav.nowPlayingOpen;
    void library.selectedAlbum;
    void library.selectedArtist;
    void library.selectedPlaylist;
    this.clearSelection();
  };

  private async resolveSelectedTrackIds(): Promise<number[]> {
    if (!this.selectionKind || !this.selectedIds.size) return [];
    if (this.selectionKind === 'songs') {
      return Array.from(this.selectedIds, Number).filter(n => Number.isFinite(n));
    }
    const ids: number[] = [];
    const seen = new Set<number>();
    const pushTracks = (list: LibraryTrack[]) => {
      for (const t of list) {
        if (!seen.has(t.id)) {
          seen.add(t.id);
          ids.push(t.id);
        }
      }
    };
    if (this.selectionKind === 'albums') {
      for (const key of this.selectedIds) {
        const album = library.displayedAlbums.find(a => albumKey(a) === key);
        if (!album) continue;
        const tracks = await getAlbumTracks(album.title, album.artist ?? null, 0);
        pushTracks(tracks);
      }
    } else if (this.selectionKind === 'artists') {
      for (const name of this.selectedIds) {
        const tracks = await getArtistTracks(name, 0);
        pushTracks(tracks);
      }
    } else if (this.selectionKind === 'playlists') {
      for (const idStr of this.selectedIds) {
        const items = await listPlaylistItems(Number(idStr), 0, 500);
        for (const item of items) {
          if (item.available && !seen.has(item.trackId)) {
            seen.add(item.trackId);
            ids.push(item.trackId);
          }
        }
      }
    }
    return ids;
  }

  handleSelectionPlay = async (shuffle = false) => {
    if (this.selectionBusy || !this.selectedIds.size) return;
    this.selectionBusy = true;
    try {
      const trackIds = await this.resolveSelectedTrackIds();
      if (!trackIds.length) {
        player.showQueueNotice('No playable tracks selected.');
        return;
      }
      if (!nativeAudioAvailable) {
        await player.playBrowserPreviewTrack(trackIds[0], library.songs);
      } else {
        const startIdx = shuffle ? Math.floor(Math.random() * trackIds.length) : 0;
        await playLibraryQueue(trackIds, startIdx);
        if (shuffle) await setShuffle(true);
        await player.refreshPlayback(true);
      }
      this.clearSelection();
    } catch (error) {
      player.showQueueNotice(String(error));
    } finally {
      this.selectionBusy = false;
    }
  };

  handleSelectionQueue = async (playNext: boolean) => {
    if (this.selectionBusy || !this.selectedIds.size || !nativeAudioAvailable) return;
    this.selectionBusy = true;
    try {
      const trackIds = await this.resolveSelectedTrackIds();
      if (!trackIds.length) return;
      await appendLibraryTracks(trackIds, playNext);
      await player.refreshPlayback(true);
      player.showQueueNotice(playNext ? `Playing ${trackIds.length} next.` : `Added ${trackIds.length} to queue.`);
      this.clearSelection();
    } catch (error) {
      player.showQueueNotice(String(error));
    } finally {
      this.selectionBusy = false;
    }
  };

  handleSelectionAddToPlaylist = async () => {
    if (this.selectionBusy || !this.selectedIds.size) return;
    this.selectionBusy = true;
    try {
      const trackIds = await this.resolveSelectedTrackIds();
      if (!trackIds.length) return;
      dialogs.playlistPickerTrack = null;
      dialogs.playlistPickerTrackIds = trackIds;
      dialogs.newPlaylistNameInPicker = '';
      this.clearSelection();
    } catch (error) {
      player.showQueueNotice(String(error));
    } finally {
      this.selectionBusy = false;
    }
  };

  handleSelectionShare = async () => {
    if (this.selectionBusy || !this.selectedIds.size || !nativeAudioAvailable) return;
    this.selectionBusy = true;
    this.selectionMenuOpen = false;
    try {
      const trackIds = await this.resolveSelectedTrackIds();
      if (!trackIds.length) {
        player.showQueueNotice('No shareable songs selected.');
        return;
      }
      if (trackIds.length > 100) {
        player.showQueueNotice('Sharing the first 100 selected songs.');
      }
      await shareTracks(trackIds.slice(0, 100));
      this.clearSelection();
    } catch (error) {
      player.showQueueNotice(String(error));
    } finally {
      this.selectionBusy = false;
    }
  };

  handleSelectionFavorite = async (favorite: boolean) => {
    if (this.selectionBusy || this.selectionKind !== 'songs' || !this.selectedIds.size) return;
    this.selectionBusy = true;
    this.selectionMenuOpen = false;
    try {
      const ids = Array.from(this.selectedIds, Number).filter(n => Number.isFinite(n));
      for (const id of ids) {
        if (nativeAudioAvailable) await setFavorite(id, favorite);
      }
      const idSet = new Set(ids);
      const patch = (list: LibraryTrack[]) => list.map(t => idSet.has(t.id) ? { ...t, favorite } : t);
      library.songs = patch(library.songs);
      library.recentlyPlayed = patch(library.recentlyPlayed);
      library.collectionTracks = patch(library.collectionTracks);
      search.searchResults = patch(search.searchResults);
      player.showQueueNotice(favorite ? `Added ${ids.length} to favorites.` : `Removed ${ids.length} from favorites.`);
      this.clearSelection();
    } catch (error) {
      player.showQueueNotice(String(error));
    } finally {
      this.selectionBusy = false;
    }
  };

  confirmBatchDelete = async () => {
    if (this.selectionBusy || !this.selectedIds.size) return;
    this.selectionBusy = true;
    try {
      if (this.selectionKind === 'songs') {
        const ids = Array.from(this.selectedIds, Number).filter(n => Number.isFinite(n));
        for (const id of ids) {
          if (nativeAudioAvailable) {
            await deleteTrackFromDevice(id);
            evictArtworkCacheKey(id);
          }
        }
        const idSet = new Set(ids);
        library.songs = library.songs.filter(t => !idSet.has(t.id));
        library.recentlyPlayed = library.recentlyPlayed.filter(t => !idSet.has(t.id));
        library.collectionTracks = library.collectionTracks.filter(t => !idSet.has(t.id));
        search.searchResults = search.searchResults.filter(t => !idSet.has(t.id));
        player.showQueueNotice(`Deleted ${ids.length} ${ids.length === 1 ? 'song' : 'songs'}.`);
      } else if (this.selectionKind === 'playlists') {
        const ids = Array.from(this.selectedIds, Number).filter(n => Number.isFinite(n));
        for (const id of ids) {
          await deletePlaylist(id);
        }
        await library.refreshPlaylists();
        player.showQueueNotice(`Deleted ${ids.length} ${ids.length === 1 ? 'playlist' : 'playlists'}.`);
      }
      this.clearSelection();
    } catch (error) {
      player.showQueueNotice(String(error));
    } finally {
      this.selectionBusy = false;
    }
  };
}

export const selection = new SelectionStore();

import { nativeAudioAvailable } from '../lib/audio';
import { evictArtworkCacheKey } from '../lib/artwork';
import { MAX_BACKUP_BYTES, parseBackup, summarizeBackup, type BackupSummary } from '../lib/backup';
import {
  addPlaylistTrack,
  addPlaylistTracks,
  createPlaylist,
  deleteTrackFromDevice,
  exportUserData,
  getTrackDetails,
  getTrackDetailsByUri,
  importUserData,
  updateTrackMetadata,
  type LibraryTrack,
  type TrackDetails,
  type TrackMetadataUpdate,
  type UserDataBackup,
} from '../lib/library';
import { library } from './library.svelte';
import { player } from './playback.svelte';
import { search } from './search.svelte';

class DialogsStore {
  menuSheetOpen = $state(false);

  // Track details & metadata editor
  detailsOpen = $state(false);
  detailsLoading = $state(false);
  selectedTrackDetails = $state<TrackDetails | null>(null);
  metadataEditorOpen = $state(false);
  metadataSaving = $state(false);
  metadataMessage = $state('');
  metadataDraft = $state({
    title: '',
    artist: '',
    album: '',
    genre: '',
    trackNumber: '',
    discNumber: '',
    year: '',
  });

  // Add to playlist sheet
  playlistPickerTrack = $state<LibraryTrack | null>(null);
  playlistPickerTrackIds = $state<number[]>([]);
  newPlaylistNameInPicker = $state('');
  playlistPickerBusy = $state(false);

  // Single track delete confirmation
  deleteTargetTrack = $state<LibraryTrack | null>(null);
  deleteBusy = $state(false);
  deleteError = $state('');

  // Backups
  backupBusy = $state(false);
  backupMessage = $state('');
  backupJsonModalOpen = $state(false);
  backupJsonContent = $state('');
  backupExportSummary = $state<BackupSummary | null>(null);
  backupExportMessage = $state('');
  backupShareAvailable = $state(false);
  backupTransferBusy = $state(false);
  restoreOpen = $state(false);
  restoreText = $state('');
  restoreData = $state<UserDataBackup | null>(null);
  restoreMessage = $state('');
  restoreReading = $state(false);
  restoreCompleted = $state(false);
  restoreFileRevision = $state(0);

  openAddToPlaylist = (song: LibraryTrack) => {
    this.menuSheetOpen = false;
    this.playlistPickerTrack = song;
    this.playlistPickerTrackIds = [];
    this.newPlaylistNameInPicker = '';
  };

  closeAddToPlaylist = () => {
    if (!this.playlistPickerBusy) {
      this.playlistPickerTrack = null;
      this.playlistPickerTrackIds = [];
    }
  };

  addTrackToSpecificPlaylist = async (playlistId: number, name: string) => {
    const targetIds = this.playlistPickerTrackIds.length
      ? this.playlistPickerTrackIds
      : (this.playlistPickerTrack ? [this.playlistPickerTrack.id] : []);
    if (!targetIds.length || this.playlistPickerBusy || !nativeAudioAvailable) return;
    this.playlistPickerBusy = true;
    try {
      if (targetIds.length === 1) {
        await addPlaylistTrack(playlistId, targetIds[0]);
      } else {
        await addPlaylistTracks(playlistId, targetIds);
      }
      await library.refreshPlaylists();
      if (library.selectedPlaylist?.id === playlistId) await library.refreshVisiblePlaylistItems();
      player.showQueueNotice(
        this.playlistPickerTrack
          ? `Added "${this.playlistPickerTrack.title}" to ${name}.`
          : `Added ${targetIds.length} songs to ${name}.`
      );
      this.playlistPickerTrack = null;
      this.playlistPickerTrackIds = [];
    } catch (error) {
      player.showQueueNotice(String(error));
    } finally {
      this.playlistPickerBusy = false;
    }
  };

  createPlaylistWithCurrentTrack = async () => {
    const name = this.newPlaylistNameInPicker.trim();
    const targetIds = this.playlistPickerTrackIds.length
      ? this.playlistPickerTrackIds
      : (this.playlistPickerTrack ? [this.playlistPickerTrack.id] : []);
    if (!name || !targetIds.length || this.playlistPickerBusy || !nativeAudioAvailable) return;
    this.playlistPickerBusy = true;
    try {
      const newId = await createPlaylist(name);
      if (targetIds.length === 1) {
        await addPlaylistTrack(newId, targetIds[0]);
      } else {
        await addPlaylistTracks(newId, targetIds);
      }
      await library.refreshPlaylists();
      player.showQueueNotice(`Created "${name}".`);
      this.playlistPickerTrack = null;
      this.playlistPickerTrackIds = [];
    } catch (error) {
      player.showQueueNotice(String(error));
    } finally {
      this.playlistPickerBusy = false;
    }
  };

  openTrackDetails = async (target: LibraryTrack | number | string) => {
    this.menuSheetOpen = false;
    if (!nativeAudioAvailable) {
      const id = typeof target === 'number'
        ? target
        : typeof target === 'string' && target.startsWith('browser-preview://')
          ? Number(target.slice('browser-preview://'.length))
          : typeof target !== 'string' ? target.id : NaN;
      const track = library.songs.find(t => t.id === id);
      if (!track) return;
      this.detailsOpen = true;
      this.detailsLoading = false;
      this.metadataEditorOpen = false;
      this.selectedTrackDetails = {
        id: track.id,
        uri: `Browser preview · ${track.title}`,
        title: track.title,
        artist: track.artist,
        album: track.album,
        genre: track.genre,
        trackNumber: track.trackNumber,
        discNumber: track.discNumber,
        year: track.year,
        durationMs: track.durationMs,
        available: true,
        sourceName: 'Browser preview',
      };
      return;
    }
    this.detailsOpen = true;
    this.detailsLoading = true;
    this.metadataEditorOpen = false;
    this.metadataMessage = '';
    this.selectedTrackDetails = null;
    try {
      this.selectedTrackDetails = typeof target === 'string'
        ? await getTrackDetailsByUri(target)
        : await getTrackDetails(typeof target === 'number' ? target : target.id);
    } catch (error) {
      player.playerError = String(error);
      this.detailsOpen = false;
    } finally {
      this.detailsLoading = false;
    }
  };

  beginMetadataEdit = () => {
    if (!this.selectedTrackDetails) return;
    const t = this.selectedTrackDetails;
    this.metadataDraft = {
      title: t.title,
      artist: t.artist ?? '',
      album: t.album ?? '',
      genre: t.genre ?? '',
      trackNumber: t.trackNumber ? String(t.trackNumber) : '',
      discNumber: t.discNumber ? String(t.discNumber) : '',
      year: t.year ? String(t.year) : '',
    };
    this.metadataMessage = '';
    this.metadataEditorOpen = true;
  };

  saveMetadataEdit = async () => {
    if (!this.selectedTrackDetails || this.metadataSaving || !nativeAudioAvailable) return;
    const title = this.metadataDraft.title.trim();
    if (!title) { this.metadataMessage = 'A title is required.'; return; }
    const toNum = (v: string) => (v.trim() ? Number.parseInt(v, 10) : null);
    const update: TrackMetadataUpdate = {
      title,
      artist: this.metadataDraft.artist.trim() || null,
      album: this.metadataDraft.album.trim() || null,
      genre: this.metadataDraft.genre.trim() || null,
      trackNumber: toNum(this.metadataDraft.trackNumber),
      discNumber: toNum(this.metadataDraft.discNumber),
      year: toNum(this.metadataDraft.year),
    };
    if (
      [update.trackNumber, update.discNumber].some(v => v !== null && (!Number.isInteger(v) || v < 1 || v > 9999)) ||
      (update.year !== null && (!Number.isInteger(update.year) || update.year < 1000 || update.year > 9999))
    ) {
      this.metadataMessage = 'Track and disc must be 1–9999; year must be 1000–9999.';
      return;
    }
    this.metadataSaving = true;
    this.metadataMessage = '';
    try {
      const saved = await updateTrackMetadata(this.selectedTrackDetails.id, update);
      this.selectedTrackDetails = saved;
      this.metadataEditorOpen = false;
      this.metadataMessage = 'Saved to your MOTE library.';
      const patch = (list: LibraryTrack[]) =>
        list.map(item =>
          item.id === saved.id
            ? { ...item, title: saved.title, artist: saved.artist, album: saved.album, genre: saved.genre, trackNumber: saved.trackNumber, discNumber: saved.discNumber, year: saved.year }
            : item
        );
      library.songs = patch(library.songs);
      library.recentlyPlayed = patch(library.recentlyPlayed);
      library.collectionTracks = patch(library.collectionTracks);
      search.searchResults = patch(search.searchResults);
    } catch (error) {
      this.metadataMessage = String(error);
    } finally {
      this.metadataSaving = false;
    }
  };

  confirmDeleteTrack = async () => {
    const target = this.deleteTargetTrack;
    if (!target || this.deleteBusy) return;
    this.deleteBusy = true;
    this.deleteError = '';
    try {
      if (!nativeAudioAvailable) {
        player.previewQueue = player.previewQueue.filter(t => t.id !== target.id);
        library.songs = library.songs.filter(t => t.id !== target.id);
        this.deleteTargetTrack = null;
        player.showQueueNotice(`Removed "${target.title}".`);
        return;
      }
      await deleteTrackFromDevice(target.id);
      evictArtworkCacheKey(target.id);
      library.songs = library.songs.filter(t => t.id !== target.id);
      library.recentlyPlayed = library.recentlyPlayed.filter(t => t.id !== target.id);
      library.collectionTracks = library.collectionTracks.filter(t => t.id !== target.id);
      search.searchResults = search.searchResults.filter(t => t.id !== target.id);
      if (this.selectedTrackDetails?.id === target.id) {
        this.detailsOpen = false;
        this.selectedTrackDetails = null;
      }
      this.deleteTargetTrack = null;
      player.showQueueNotice(`Deleted "${target.title}".`);
      void library.loadStats();
    } catch (error) {
      this.deleteError = String(error);
    } finally {
      this.deleteBusy = false;
    }
  };

  handleExportUserData = async () => {
    if (!nativeAudioAvailable || this.backupBusy) return;
    this.backupBusy = true;
    this.backupMessage = '';
    try {
      const data = await exportUserData();
      this.backupJsonContent = JSON.stringify(data, null, 2);
      this.backupExportSummary = summarizeBackup(data);
      this.backupExportMessage = '';
      try {
        this.backupShareAvailable = !!navigator.canShare?.({
          files: [new File([this.backupJsonContent], 'mote-backup.json', { type: 'application/json' })],
        });
      } catch {
        this.backupShareAvailable = false;
      }
      this.backupJsonModalOpen = true;
    } catch {
      this.backupMessage = 'Could not export backup.';
    } finally {
      this.backupBusy = false;
    }
  };

  copyBackup = async () => {
    if (this.backupTransferBusy) return;
    this.backupTransferBusy = true;
    try {
      await navigator.clipboard.writeText(this.backupJsonContent);
      this.backupExportMessage = 'Copied JSON to clipboard.';
    } catch {
      this.backupExportMessage = 'Select and copy the JSON text manually.';
    } finally {
      this.backupTransferBusy = false;
    }
  };

  shareBackup = async () => {
    if (this.backupTransferBusy) return;
    this.backupTransferBusy = true;
    try {
      const file = new File([this.backupJsonContent], `mote-backup-${new Date().toISOString().slice(0, 10)}.json`, {
        type: 'application/json',
      });
      await navigator.share({ files: [file], title: 'MOTE backup' });
      this.backupExportMessage = 'Backup shared.';
    } catch {
      this.backupExportMessage = 'Could not open share sheet.';
    } finally {
      this.backupTransferBusy = false;
    }
  };

  reviewBackup = () => {
    this.restoreMessage = '';
    if (!this.restoreText.trim()) { this.restoreData = null; return; }
    try { this.restoreData = parseBackup(this.restoreText); }
    catch (error) { this.restoreData = null; this.restoreMessage = error instanceof Error ? error.message : String(error); }
  };

  readBackupFile = async (event: Event) => {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    if (file.size > MAX_BACKUP_BYTES) { this.restoreMessage = 'Backup must be smaller than 20 MB.'; return; }
    this.restoreReading = true;
    try {
      this.restoreText = await file.text();
      this.reviewBackup();
    } catch {
      this.restoreMessage = 'Could not read selected file.';
    } finally {
      this.restoreReading = false;
    }
  };

  restoreBackup = async () => {
    if (!this.restoreData || this.backupBusy || !nativeAudioAvailable) return;
    this.backupBusy = true;
    this.restoreMessage = '';
    try {
      const sum = await importUserData(this.restoreData);
      this.backupMessage = `Restored ${sum.favoritesRestored} favorites, ${sum.playlistsRestored} playlists.`;
      this.restoreCompleted = true;
      this.restoreData = null;
      this.restoreText = '';
      await Promise.allSettled([library.refreshPlaylists(), library.loadSongs(), library.loadStats()]);
    } catch {
      this.restoreMessage = 'Could not restore this backup.';
    } finally {
      this.backupBusy = false;
    }
  };
}

export const dialogs = new DialogsStore();

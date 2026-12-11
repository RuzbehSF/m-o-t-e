import { nativeAudioAvailable } from '../lib/audio';
import { searchLibrary, type LibraryAlbum, type LibraryArtist, type LibraryTrack, type Playlist } from '../lib/library';
import { library } from './library.svelte';
import { nav } from './navigation.svelte';
import type { SearchCategory } from './types';

const RECENT_SEARCHES_KEY = 'mote-recent-searches';

function readRecentSearches(): string[] {
  try {
    const raw = localStorage.getItem(RECENT_SEARCHES_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter((x): x is string => typeof x === 'string' && x.trim().length > 0).slice(0, 6) : [];
  } catch {
    return [];
  }
}

export function normalizeSearchText(value: string) {
  return value.normalize('NFKC').replace(/[يى]/g, 'ی').replace(/ك/g, 'ک').toLocaleLowerCase();
}

class SearchStore {
  query = $state('');
  searchCategory = $state<SearchCategory>('All');
  searchInput = $state<HTMLInputElement>();
  searchComposing = $state(false);
  searchBusy = $state(false);
  searchMessage = $state('');
  searchResults = $state<LibraryTrack[]>([]);
  searchAlbumMatches = $state<LibraryAlbum[]>([]);
  searchArtistMatches = $state<LibraryArtist[]>([]);
  searchPlaylistMatches = $state<Playlist[]>([]);
  moreSearch = $state(false);
  searchSequence = 0;
  recentSearches = $state<string[]>(readRecentSearches());

  private saveRecentSearches(items: string[]) {
    this.recentSearches = items;
    try { localStorage.setItem(RECENT_SEARCHES_KEY, JSON.stringify(items)); } catch {}
  }

  recordRecentSearch = (term: string) => {
    const clean = term.trim();
    if (!clean) return;
    const needle = clean.toLocaleLowerCase();
    const next = [clean, ...this.recentSearches.filter(item => item.toLocaleLowerCase() !== needle)].slice(0, 6);
    this.saveRecentSearches(next);
  };

  removeRecentSearch = (term: string) => {
    this.saveRecentSearches(this.recentSearches.filter(item => item !== term));
  };

  clearRecentSearches = () => {
    this.saveRecentSearches([]);
  };

  performSearch = async (text: string, sequence: number, append = false) => {
    try {
      const results = await searchLibrary(text, append ? this.searchResults.length : 0, !append);
      if (sequence !== this.searchSequence) return;
      this.searchResults = append ? [...this.searchResults, ...results.tracks] : results.tracks;
      if (!append) {
        this.searchAlbumMatches = results.albums;
        this.searchArtistMatches = results.artists;
        this.searchPlaylistMatches = results.playlists;
      }
      this.moreSearch = results.tracks.length === 50;
      this.searchMessage = '';
    } catch {
      if (sequence === this.searchSequence) this.searchMessage = 'Could not search your local library.';
    } finally {
      if (sequence === this.searchSequence) this.searchBusy = false;
    }
  };

  runSearchEffect = () => {
    const text = this.query.trim();
    const composing = this.searchComposing;
    const active = nav.tab === 'Search' && !nav.settings;
    const sequence = ++this.searchSequence;
    this.searchResults = [];
    this.searchAlbumMatches = [];
    this.searchArtistMatches = [];
    this.searchPlaylistMatches = [];
    this.searchMessage = '';
    this.moreSearch = false;
    this.searchBusy = false;
    if (!active || !text) return;
    if (!nativeAudioAvailable) {
      const needle = normalizeSearchText(text);
      this.searchResults = library.songs.filter(t => normalizeSearchText(`${t.title} ${t.artist ?? ''} ${t.album ?? ''}`).includes(needle));
      return;
    }
    this.searchBusy = true;
    if (composing) return;
    const timer = window.setTimeout(() => void this.performSearch(text, sequence), 180);
    return () => window.clearTimeout(timer);
  };
}

export const search = new SearchStore();

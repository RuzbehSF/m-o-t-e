//! Rust-owned local library storage. A scan must be complete before it is committed.
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{path::Path, time::Duration};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

const SCHEMA_VERSION: i64 = 14;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackEvent {
    pub id: String,
    pub uri: String,
    pub played_at: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativePlaybackSessionEvent {
    pub id: String,
    pub uri: String,
    #[serde(default)]
    pub track_id: Option<i64>,
    pub started_at: i64,
    pub duration_ms: i64,
    pub completed: bool,
    pub skipped: bool,
    pub local_hour: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedTrack {
    #[serde(default)]
    pub id: Option<i64>,
    pub uri: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub track_number: Option<i64>,
    #[serde(default)]
    pub disc_number: Option<i64>,
    #[serde(default)]
    pub year: Option<i64>,
    pub duration_ms: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaStoreScanState {
    pub volume_name: String,
    pub version: String,
    pub generation: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaStoreVolumeScan {
    pub volume_name: String,
    pub display_name: String,
    pub version: String,
    pub generation: i64,
    pub tracks: Vec<ScannedTrack>,
    pub present_uris: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTrack {
    pub id: i64,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub year: Option<i64>,
    pub duration_ms: Option<i64>,
    pub favorite: bool,
}

/// Fold accents and common Arabic/Persian character variants for local matching.
fn normalize_search(value: &str) -> String {
    value
        .nfkd()
        .filter(|c| {
            !is_combining_mark(*c) && *c != '\u{200c}' && *c != '\u{200d}' && *c != '\u{0640}'
        })
        .flat_map(|c| {
            match c {
                'ي' | 'ى' => 'ی',
                'ك' => 'ک',
                other => other,
            }
            .to_lowercase()
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn search_key(
    title: &str,
    artist: Option<&str>,
    album: Option<&str>,
    genre: Option<&str>,
) -> String {
    normalize_search(&format!(
        "{} {} {} {}",
        title,
        artist.unwrap_or(""),
        album.unwrap_or(""),
        genre.unwrap_or("")
    ))
}
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrackSort {
    Title,
    Artist,
    Album,
    Duration,
    Recent,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub track_count: u32,
    pub album_count: u32,
    pub artist_count: u32,
    pub playlist_count: u32,
    pub favorite_count: u32,
    pub total_duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFolderSource {
    pub id: i64,
    pub display_name: String,
    pub track_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InactiveFolderSourceTracks {
    pub source_uri: String,
    pub track_uris: Vec<String>,
    pub mapping_complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrackMetadataUpdate {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub year: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MetadataIssueTrack {
    pub id: i64,
    pub uri: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub year: Option<i64>,
    pub missing_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryHealthReport {
    pub total_tracks: u32,
    pub missing_artist: u32,
    pub missing_album: u32,
    pub missing_genre: u32,
    pub missing_year: u32,
    pub missing_track_number: u32,
    pub issue_tracks: Vec<MetadataIssueTrack>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub track_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItem {
    pub id: i64,
    pub track_id: i64,
    pub title: String,
    pub available: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryAlbum {
    pub title: String,
    pub artist: Option<String>,
    pub year: Option<i64>,
    pub track_count: i64,
    pub duration_ms: i64,
    pub cover_track_id: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryArtist {
    pub name: String,
    pub album_count: i64,
    pub track_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySearchResults {
    pub tracks: Vec<LibraryTrack>,
    pub albums: Vec<LibraryAlbum>,
    pub artists: Vec<LibraryArtist>,
    pub playlists: Vec<Playlist>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrackDetails {
    pub id: i64,
    pub uri: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub year: Option<i64>,
    pub duration_ms: Option<i64>,
    pub available: bool,
    pub source_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupTrackRef {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupPlaylist {
    pub name: String,
    pub tracks: Vec<BackupTrackRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupMetadataOverride {
    pub track: BackupTrackRef,
    pub field_key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserDataBackup {
    pub version: u32,
    pub exported_at: i64,
    pub favorites: Vec<BackupTrackRef>,
    pub playlists: Vec<BackupPlaylist>,
    #[serde(default)]
    pub metadata_overrides: Vec<BackupMetadataOverride>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub favorites_restored: u32,
    pub playlists_restored: u32,
    pub playlist_tracks_restored: u32,
}

pub struct LibraryDb {
    connection: Connection,
}

impl LibraryDb {
    fn configure_runtime_pragmas(connection: &Connection, read_only: bool) {
        let _ = connection.pragma_update(None, "temp_store", "MEMORY");
        let _ = connection.pragma_update(None, "cache_size", -8000i64);
        if read_only {
            let _ = connection.pragma_update(None, "query_only", "ON");
        } else {
            let _ = connection.pragma_update(None, "synchronous", "NORMAL");
        }
    }

    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::from_connection(Connection::open(path)?)
    }

    /// Open a dedicated read-only connection configured for WAL concurrent reads.
    pub fn open_read_only(path: &Path) -> rusqlite::Result<Self> {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let connection = Connection::open_with_flags(path, flags)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version != SCHEMA_VERSION {
            return Err(rusqlite::Error::InvalidQuery);
        }
        Self::configure_runtime_pragmas(&connection, true);
        Ok(Self { connection })
    }

    fn from_connection(mut connection: Connection) -> rusqlite::Result<Self> {
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        if !connection
            .is_readonly(rusqlite::MAIN_DB)
            .unwrap_or(false)
        {
            let mode: String = connection
                .pragma_query_value(None, "journal_mode", |r| r.get(0))
                .unwrap_or_default();
            let mode_lower = mode.to_ascii_lowercase();
            if mode_lower != "wal" && mode_lower != "memory" {
                let _ = connection.pragma(None, "journal_mode", "WAL", |_| Ok(()));
            }
        }
        let version: i64 = connection.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(rusqlite::Error::InvalidQuery);
        }
        if version == SCHEMA_VERSION {
            Self::configure_runtime_pragmas(&connection, false);
            return Ok(Self { connection });
        }
        // Recheck under the write lock: another connection may have migrated first.
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = transaction.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(rusqlite::Error::InvalidQuery);
        }
        if version == 0 {
            transaction.execute_batch(
                "CREATE TABLE sources (
                    id INTEGER PRIMARY KEY,
                    uri TEXT NOT NULL UNIQUE,
                    display_name TEXT NOT NULL
                );
                CREATE TABLE tracks (
                    id INTEGER PRIMARY KEY,
                    source_id INTEGER NOT NULL REFERENCES sources(id),
                    uri TEXT NOT NULL,
                    title TEXT NOT NULL,
                    artist TEXT,
                    album TEXT,
                    duration_ms INTEGER CHECK(duration_ms IS NULL OR duration_ms >= 0),
                    available INTEGER NOT NULL DEFAULT 1 CHECK(available IN (0, 1)),
                    UNIQUE(source_id, uri)
                );
                CREATE INDEX tracks_available_title ON tracks(available, title, id);
                CREATE TABLE favorites (
                    track_id INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                    created_at INTEGER NOT NULL
                );
                PRAGMA user_version = 1;",
            )?;
        }
        if version <= 1 {
            transaction.execute_batch(
                "ALTER TABLE tracks ADD COLUMN search_text TEXT NOT NULL DEFAULT ''; ",
            )?;
            {
                let mut select =
                    transaction.prepare("SELECT id, title, artist, album FROM tracks")?;
                let rows = select.query_map([], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                    ))
                })?;
                let mut update =
                    transaction.prepare("UPDATE tracks SET search_text = ?1 WHERE id = ?2")?;
                for row in rows {
                    let (id, title, artist, album) = row?;
                    update.execute(params![
                        search_key(&title, artist.as_deref(), album.as_deref(), None),
                        id
                    ])?;
                }
            }
            transaction.pragma_update(None, "user_version", 2)?;
        }
        if version <= 2 {
            transaction.execute_batch(
                "CREATE TABLE playlists (id INTEGER PRIMARY KEY, name TEXT NOT NULL CHECK(length(trim(name)) > 0), created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
                 CREATE TABLE playlist_items (id INTEGER PRIMARY KEY, playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE, track_id INTEGER NOT NULL REFERENCES tracks(id), position INTEGER NOT NULL CHECK(position >= 0), UNIQUE(playlist_id, position));
                 CREATE INDEX playlist_items_track ON playlist_items(track_id);
                 PRAGMA user_version = 3;"
            )?;
        }
        if version <= 3 {
            transaction.execute_batch(
                "CREATE INDEX tracks_available_album ON tracks(available, album COLLATE NOCASE, title COLLATE NOCASE, id);
                 CREATE INDEX tracks_available_artist ON tracks(available, artist COLLATE NOCASE, album COLLATE NOCASE, title COLLATE NOCASE, id);
                 PRAGMA user_version = 4;",
            )?;
        }
        if version <= 4 {
            transaction.execute_batch(
                "CREATE INDEX tracks_uri_lookup ON tracks(uri, id);
                 PRAGMA user_version = 5;",
            )?;
        }
        if version <= 5 {
            transaction.execute_batch(
                "CREATE TABLE play_history (
                    id INTEGER PRIMARY KEY,
                    event_id TEXT NOT NULL UNIQUE,
                    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                    played_at INTEGER NOT NULL CHECK(played_at >= 0)
                );
                CREATE INDEX play_history_recent ON play_history(played_at DESC, id DESC);
                CREATE INDEX play_history_track_recent ON play_history(track_id, played_at DESC, id DESC);
                PRAGMA user_version = 6;",
            )?;
        }
        if version <= 6 {
            transaction.execute_batch(
                "CREATE TABLE track_sources (
                    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                    source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
                    PRIMARY KEY(track_id, source_id)
                );
                INSERT OR IGNORE INTO track_sources(track_id, source_id)
                    SELECT id, source_id FROM tracks;
                CREATE INDEX track_sources_source ON track_sources(source_id, track_id);
                CREATE TABLE mediastore_scan_state (
                    volume_name TEXT PRIMARY KEY,
                    version TEXT NOT NULL,
                    generation INTEGER NOT NULL CHECK(generation >= 0)
                );
                PRAGMA user_version = 7;",
            )?;
        }
        if version <= 7 {
            transaction.execute_batch(
                "ALTER TABLE tracks ADD COLUMN genre TEXT;
                 ALTER TABLE tracks ADD COLUMN track_number INTEGER CHECK(track_number IS NULL OR track_number > 0);
                 ALTER TABLE tracks ADD COLUMN disc_number INTEGER CHECK(disc_number IS NULL OR disc_number > 0);
                 ALTER TABLE tracks ADD COLUMN year INTEGER CHECK(year IS NULL OR year > 0);
                 CREATE INDEX tracks_available_genre ON tracks(available, genre COLLATE NOCASE, title COLLATE NOCASE, id);
                 PRAGMA user_version = 8;",
            )?;
        }
        if version <= 8 {
            transaction.execute_batch(
                "CREATE TABLE IF NOT EXISTS listening_sessions (
                    id INTEGER PRIMARY KEY,
                    session_id TEXT NOT NULL,
                    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                    started_at INTEGER NOT NULL,
                    duration_ms INTEGER NOT NULL DEFAULT 0,
                    completed INTEGER NOT NULL DEFAULT 0,
                    skipped INTEGER NOT NULL DEFAULT 0,
                    local_hour INTEGER NOT NULL DEFAULT 12,
                    source_context TEXT
                );
                CREATE INDEX IF NOT EXISTS idx_listening_sessions_track ON listening_sessions(track_id, started_at);
                CREATE INDEX IF NOT EXISTS idx_listening_sessions_hour ON listening_sessions(local_hour);
                CREATE TABLE IF NOT EXISTS track_mood_tags (
                    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                    mood TEXT NOT NULL,
                    created_at INTEGER NOT NULL,
                    PRIMARY KEY(track_id, mood)
                );
                CREATE INDEX IF NOT EXISTS idx_mood_tags_mood ON track_mood_tags(mood COLLATE NOCASE);
                CREATE TABLE IF NOT EXISTS smart_playlists (
                    id INTEGER PRIMARY KEY,
                    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
                    rules_json TEXT NOT NULL,
                    created_at INTEGER NOT NULL,
                    updated_at INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS waveform_cache (
                    track_id INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
                    bars_base64 TEXT NOT NULL,
                    computed_at INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS user_preferences (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    updated_at INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS pinned_hotlist (
                    item_key TEXT PRIMARY KEY,
                    position INTEGER NOT NULL
                );
                PRAGMA user_version = 9;",
            )?;
        }
        if version <= 9 {
            transaction.execute_batch(
                "CREATE TABLE IF NOT EXISTS track_metadata_overrides (
                    track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
                    field_key TEXT NOT NULL CHECK(field_key IN ('title','artist','album','genre','track_number','disc_number','year')),
                    value TEXT NOT NULL,
                    PRIMARY KEY(track_id, field_key)
                );
                PRAGMA user_version = 10;",
            )?;
        }
        if version <= 10 {
            transaction.execute_batch(
                "CREATE INDEX IF NOT EXISTS idx_listening_sessions_session ON listening_sessions(session_id);
                PRAGMA user_version = 11;",
            )?;
        }
        if version <= 11 {
            transaction.execute_batch(
                "CREATE INDEX IF NOT EXISTS tracks_available_album_artist
                    ON tracks(available, album COLLATE NOCASE, artist COLLATE NOCASE, title COLLATE NOCASE, id);
                PRAGMA user_version = 12;",
            )?;
        }
        if version <= 12 {
            let has_active_column = {
                let mut statement = transaction.prepare("PRAGMA table_info(sources)")?;
                let columns = statement
                    .query_map([], |row| row.get::<_, String>(1))?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                columns.iter().any(|column| column == "active")
            };
            if !has_active_column {
                transaction.execute_batch(
                    "ALTER TABLE sources ADD COLUMN active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0, 1));",
                )?;
            }
            transaction.execute_batch(
                "CREATE INDEX IF NOT EXISTS sources_active_uri ON sources(active, uri);
                PRAGMA user_version = 13;",
            )?;
        }
        if version <= 13 {
            transaction.execute_batch(
                "CREATE INDEX IF NOT EXISTS tracks_available_id ON tracks(available, id DESC);
                PRAGMA user_version = 14;",
            )?;
        }
        transaction.commit()?;
        Ok(Self { connection })
    }

    /// Apply a complete scan atomically. Omitted tracks become unavailable, never deleted.
    /// Do not call this with a partial or failed provider scan.
    pub fn replace_scan(
        &mut self,
        source_uri: &str,
        display_name: &str,
        tracks: &[ScannedTrack],
    ) -> rusqlite::Result<()> {
        self.apply_scan(source_uri, display_name, tracks, true)
    }

    /// Merge a scan without marking absent records unavailable, for sources whose volumes may be transient.
    pub fn merge_scan(
        &mut self,
        source_uri: &str,
        display_name: &str,
        tracks: &[ScannedTrack],
    ) -> rusqlite::Result<()> {
        self.apply_scan(source_uri, display_name, tracks, false)
    }

    pub fn folder_sources(&self) -> rusqlite::Result<Vec<LibraryFolderSource>> {
        let mut statement = self.connection.prepare(
            "SELECT s.id, s.display_name, COUNT(DISTINCT ts.track_id)
             FROM sources s
             LEFT JOIN track_sources ts ON ts.source_id = s.id
             WHERE s.active = 1 AND s.uri LIKE 'content://%/tree/%'
             GROUP BY s.id
             ORDER BY s.display_name COLLATE NOCASE, s.id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(LibraryFolderSource {
                id: row.get(0)?,
                display_name: row.get(1)?,
                track_count: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn active_folder_source_uris(&self) -> rusqlite::Result<Vec<String>> {
        let mut statement = self.connection.prepare(
            "SELECT uri FROM sources
             WHERE active = 1 AND uri LIKE 'content://%/tree/%'
             ORDER BY uri",
        )?;
        let rows = statement.query_map([], |row| row.get(0))?;
        rows.collect()
    }

    pub fn inactive_folder_source_tracks(
        &self,
    ) -> rusqlite::Result<Vec<InactiveFolderSourceTracks>> {
        const MAX_SOURCES: usize = 500;
        const MAX_TRACKS_PER_SOURCE: usize = 10_000;
        const MAX_TRACK_URIS: usize = 50_000;
        const MAX_URI_BYTES: usize = 2_000_000;

        let mut statement = self.connection.prepare(
            "SELECT s.uri, t.uri
             FROM sources s
             LEFT JOIN track_sources ts ON ts.source_id = s.id
             LEFT JOIN tracks t ON t.id = ts.track_id
             WHERE s.active = 0 AND s.uri LIKE 'content://%/tree/%'
             ORDER BY s.uri, t.uri",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })?;

        let mut sources = Vec::<InactiveFolderSourceTracks>::new();
        let mut total_track_uris = 0usize;
        let mut total_uri_bytes = 0usize;
        let mut current_uri: Option<String> = None;
        let mut current_track_count = 0usize;
        let mut current_uri_bytes = 0usize;

        for row in rows {
            let (source_uri, track_uri) = row?;
            if current_uri.as_deref() != Some(source_uri.as_str()) {
                current_uri = Some(source_uri.clone());
                current_track_count = 0;
                current_uri_bytes = 0;
                if sources.len() >= MAX_SOURCES {
                    continue;
                }
                sources.push(InactiveFolderSourceTracks {
                    source_uri,
                    track_uris: Vec::new(),
                    mapping_complete: true,
                });
            }
            let Some(track_uri) = track_uri else { continue };
            let Some(source) = sources.last_mut().filter(|source| {
                current_uri.as_deref() == Some(source.source_uri.as_str())
            }) else {
                continue;
            };
            if !source.mapping_complete {
                continue;
            }
            if track_uri.len() > 4096
                || current_track_count >= MAX_TRACKS_PER_SOURCE
                || total_track_uris >= MAX_TRACK_URIS
                || total_uri_bytes.saturating_add(track_uri.len()) > MAX_URI_BYTES
            {
                source.mapping_complete = false;
                source.track_uris.clear();
                total_track_uris = total_track_uris.saturating_sub(current_track_count);
                total_uri_bytes = total_uri_bytes.saturating_sub(current_uri_bytes);
                current_track_count = 0;
                current_uri_bytes = 0;
                continue;
            }
            source.track_uris.push(track_uri.clone());
            total_track_uris += 1;
            total_uri_bytes += track_uri.len();
            current_track_count += 1;
            current_uri_bytes += track_uri.len();
        }
        Ok(sources)
    }

    /// Unregister an Android SAF folder without deleting tracks or their user data.
    pub fn remove_folder_source(&mut self, source_id: i64) -> rusqlite::Result<Option<String>> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let source_uri = transaction
            .query_row(
                "SELECT uri FROM sources
                 WHERE id = ?1 AND active = 1 AND uri LIKE 'content://%/tree/%'",
                [source_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        let Some(source_uri) = source_uri else {
            transaction.commit()?;
            return Ok(None);
        };

        let track_ids = {
            let mut statement = transaction.prepare(
                "SELECT track_id FROM track_sources WHERE source_id = ?1 ORDER BY track_id",
            )?;
            let rows = statement
                .query_map([source_id], |row| row.get::<_, i64>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows
        };
        transaction.execute(
            "UPDATE sources SET active = 0 WHERE id = ?1",
            [source_id],
        )?;
        for track_id in track_ids {
            let remaining_source: Option<i64> = transaction
                .query_row(
                    "SELECT ts.source_id FROM track_sources ts
                     JOIN sources s ON s.id = ts.source_id
                     WHERE ts.track_id = ?1 AND s.active = 1
                     ORDER BY ts.source_id LIMIT 1",
                    [track_id],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(remaining_source) = remaining_source {
                transaction.execute(
                    "UPDATE tracks SET source_id = ?1, available = 1 WHERE id = ?2",
                    params![remaining_source, track_id],
                )?;
            } else {
                transaction.execute(
                    "UPDATE tracks SET available = 0 WHERE id = ?1",
                    [track_id],
                )?;
            }
        }
        transaction.commit()?;
        Ok(Some(source_uri))
    }

    fn apply_scan(
        &mut self,
        source_uri: &str,
        display_name: &str,
        tracks: &[ScannedTrack],
        mark_missing: bool,
    ) -> rusqlite::Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO sources(uri, display_name) VALUES (?1, ?2)
             ON CONFLICT(uri) DO UPDATE SET display_name = excluded.display_name, active = 1",
            params![source_uri, display_name],
        )?;
        let source_id: i64 = tx.query_row(
            "SELECT id FROM sources WHERE uri = ?1",
            [source_uri],
            |row| row.get(0),
        )?;
        for track in tracks {
            upsert_track_for_source(&tx, source_id, track)?;
        }
        if mark_missing {
            let present: std::collections::HashSet<&str> =
                tracks.iter().map(|track| track.uri.as_str()).collect();
            reconcile_source(&tx, source_id, &present)?;
        }
        tx.commit()
    }

    /// Apply all successfully enumerated MediaStore volumes as one transaction. The URI inventory
    /// is complete even when metadata retrieval is incremental, so deleted rows can be reconciled
    /// without walking every audio record's full metadata on each scan.
    pub fn apply_media_store_scans(
        &mut self,
        scans: &[MediaStoreVolumeScan],
    ) -> rusqlite::Result<u64> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut count = 0u64;
        for scan in scans {
            if scan.volume_name.trim().is_empty()
                || scan.volume_name.len() > 255
                || scan.version.len() > 4096
                || scan.generation < 0
            {
                return Err(rusqlite::Error::InvalidQuery);
            }
            let source_uri = format!("mediastore:{}", scan.volume_name);
            tx.execute(
                "INSERT INTO sources(uri, display_name) VALUES (?1, ?2)
                 ON CONFLICT(uri) DO UPDATE SET display_name = excluded.display_name, active = 1",
                params![source_uri, scan.display_name],
            )?;
            let source_id: i64 = tx.query_row(
                "SELECT id FROM sources WHERE uri = ?1",
                [&source_uri],
                |row| row.get(0),
            )?;
            for track in &scan.tracks {
                upsert_track_for_source(&tx, source_id, track)?;
            }
            let present: std::collections::HashSet<&str> =
                scan.present_uris.iter().map(String::as_str).collect();
            reconcile_source(&tx, source_id, &present)?;
            tx.execute(
                "INSERT INTO mediastore_scan_state(volume_name, version, generation)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(volume_name) DO UPDATE SET
                    version = excluded.version, generation = excluded.generation",
                params![scan.volume_name, scan.version, scan.generation],
            )?;
            count = count.saturating_add(scan.present_uris.len() as u64);
        }
        tx.commit()?;
        Ok(count)
    }

    pub fn media_store_scan_states(&self) -> rusqlite::Result<Vec<MediaStoreScanState>> {
        let mut statement = self.connection.prepare(
            "SELECT volume_name, version, generation FROM mediastore_scan_state ORDER BY volume_name",
        )?;
        let rows = statement
            .query_map([], |row| {
                Ok(MediaStoreScanState {
                    volume_name: row.get(0)?,
                    version: row.get(1)?,
                    generation: row.get(2)?,
                })
            })?
            .collect();
        rows
    }

    pub fn list_tracks(
        &self,
        limit: u32,
        offset: u32,
        favorites_only: bool,
    ) -> rusqlite::Result<Vec<LibraryTrack>> {
        self.list_tracks_sorted(limit, offset, favorites_only, TrackSort::Title)
    }

    pub fn list_tracks_sorted(
        &self,
        limit: u32,
        offset: u32,
        favorites_only: bool,
        sort: TrackSort,
    ) -> rusqlite::Result<Vec<LibraryTrack>> {
        let sql = match sort {
            TrackSort::Title =>
                "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.title COLLATE NOCASE, t.id LIMIT ?2 OFFSET ?3",
            TrackSort::Artist =>
                "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.artist IS NULL, t.artist COLLATE NOCASE, t.title COLLATE NOCASE, t.id LIMIT ?2 OFFSET ?3",
            TrackSort::Album =>
                "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.album IS NULL, t.album COLLATE NOCASE, t.title COLLATE NOCASE, t.id LIMIT ?2 OFFSET ?3",
            TrackSort::Duration =>
                "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.duration_ms IS NULL, t.duration_ms, t.title COLLATE NOCASE, t.id LIMIT ?2 OFFSET ?3",
            TrackSort::Recent =>
                "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.id DESC LIMIT ?2 OFFSET ?3",
        };
        let mut statement = self.connection.prepare_cached(sql)?;
        let rows = statement.query_map(
            params![favorites_only, limit.min(200), offset],
            |row| {
                Ok(LibraryTrack {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    artist: row.get(2)?,
                    album: row.get(3)?,
                    genre: row.get(4)?,
                    track_number: row.get(5)?,
                    disc_number: row.get(6)?,
                    year: row.get(7)?,
                    duration_ms: row.get(8)?,
                    favorite: row.get(9)?,
                })
            },
        )?;
        rows.collect()
    }

    /// Bounded, Unicode-aware search with cached prepared statements for common 1-2 term queries.
    pub fn search_tracks(
        &self,
        query: &str,
        limit: u32,
        offset: u32,
    ) -> rusqlite::Result<Vec<LibraryTrack>> {
        if query.chars().count() > 256 {
            return Err(rusqlite::Error::InvalidParameterName(
                "Search is limited to 256 characters".into(),
            ));
        }
        let needle = normalize_search(query);
        let terms: Vec<&str> = needle.split_whitespace().collect();
        if terms.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let bounded_limit = i64::from(limit.min(100));
        let offset_val = i64::from(offset);
        let row_mapper = |row: &rusqlite::Row<'_>| {
            Ok(LibraryTrack {
                id: row.get(0)?,
                title: row.get(1)?,
                artist: row.get(2)?,
                album: row.get(3)?,
                genre: row.get(4)?,
                track_number: row.get(5)?,
                disc_number: row.get(6)?,
                year: row.get(7)?,
                duration_ms: row.get(8)?,
                favorite: row.get(9)?,
            })
        };
        if terms.len() == 1 {
            let mut statement = self.connection.prepare_cached(
                "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND instr(t.search_text, ?1) > 0
                 ORDER BY t.title COLLATE NOCASE, t.id LIMIT ?2 OFFSET ?3",
            )?;
            let rows = statement.query_map(params![terms[0], bounded_limit, offset_val], row_mapper)?;
            return rows.collect();
        }
        if terms.len() == 2 {
            let mut statement = self.connection.prepare_cached(
                "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND instr(t.search_text, ?1) > 0 AND instr(t.search_text, ?2) > 0
                 ORDER BY t.title COLLATE NOCASE, t.id LIMIT ?3 OFFSET ?4",
            )?;
            let rows = statement.query_map(params![terms[0], terms[1], bounded_limit, offset_val], row_mapper)?;
            return rows.collect();
        }
        // SQL structure contains only fixed text; every user term is bound as a parameter.
        let mut sql = String::from("SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id WHERE t.available = 1");
        let mut values: Vec<rusqlite::types::Value> = Vec::with_capacity(terms.len() + 2);
        for term in terms {
            sql.push_str(" AND instr(t.search_text, ?) > 0");
            values.push(rusqlite::types::Value::Text(term.to_owned()));
        }
        sql.push_str(" ORDER BY t.title COLLATE NOCASE, t.id LIMIT ? OFFSET ?");
        values.push(rusqlite::types::Value::Integer(bounded_limit));
        values.push(rusqlite::types::Value::Integer(offset_val));
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement.query_map(rusqlite::params_from_iter(values), row_mapper)?;
        rows.collect()
    }

    pub fn search_playback_queue(
        &self,
        query: &str,
        start_track_id: i64,
    ) -> rusqlite::Result<Option<(Vec<ScannedTrack>, usize)>> {
        if query.chars().count() > 256 {
            return Err(rusqlite::Error::InvalidParameterName(
                "Search is limited to 256 characters".into(),
            ));
        }
        let needle = normalize_search(query);
        let terms: Vec<&str> = needle.split_whitespace().collect();
        if terms.is_empty() {
            return Ok(None);
        }

        let mut sql = String::from(
            "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms
             FROM tracks t WHERE t.available = 1",
        );
        let mut values: Vec<rusqlite::types::Value> = Vec::with_capacity(terms.len());
        for term in terms {
            sql.push_str(" AND instr(t.search_text, ?) > 0");
            values.push(rusqlite::types::Value::Text(term.to_owned()));
        }
        sql.push_str(" ORDER BY t.title COLLATE NOCASE, t.id LIMIT 10000");

        let mut statement = self.connection.prepare(&sql)?;
        let mut rows = statement.query(rusqlite::params_from_iter(values))?;
        let mut tracks = Vec::new();
        let mut start_index = None;
        while let Some(row) = rows.next()? {
            let (id, track) = row_to_scanned_track(row)?;
            if id == start_track_id {
                start_index = Some(tracks.len());
            }
            tracks.push(track);
        }
        Ok(start_index.map(|index| (tracks, index)))
    }

    pub fn sorted_playback_queue(
        &self,
        sort: TrackSort,
        favorites_only: bool,
        start_track_id: Option<i64>,
    ) -> rusqlite::Result<Option<(Vec<ScannedTrack>, usize)>> {
        let sql = match sort {
            TrackSort::Title =>
                "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.title COLLATE NOCASE, t.id LIMIT 10000",
            TrackSort::Artist =>
                "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.artist IS NULL, t.artist COLLATE NOCASE, t.title COLLATE NOCASE, t.id LIMIT 10000",
            TrackSort::Album =>
                "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.album IS NULL, t.album COLLATE NOCASE, t.title COLLATE NOCASE, t.id LIMIT 10000",
            TrackSort::Duration =>
                "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.duration_ms IS NULL, t.duration_ms, t.title COLLATE NOCASE, t.id LIMIT 10000",
            TrackSort::Recent =>
                "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms
                 FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
                 WHERE t.available = 1 AND (?1 = 0 OR f.track_id IS NOT NULL)
                 ORDER BY t.id DESC LIMIT 10000",
        };
        let mut statement = self.connection.prepare_cached(sql)?;
        let mut rows = statement.query(params![favorites_only])?;
        let mut tracks = Vec::new();
        let mut start_index = None;
        while let Some(row) = rows.next()? {
            let (id, track) = row_to_scanned_track(row)?;
            if start_track_id == Some(id) {
                start_index = Some(tracks.len());
            }
            tracks.push(track);
        }
        let resolved_index = match start_track_id {
            Some(_) => start_index,
            None if !tracks.is_empty() => Some(0),
            None => None,
        };
        Ok(resolved_index.map(|index| (tracks, index)))
    }

    pub fn search_albums(&self, query: &str, limit: u32) -> rusqlite::Result<Vec<LibraryAlbum>> {
        let terms: Vec<String> = normalize_search(query)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        if query.chars().count() > 256 {
            return Err(rusqlite::Error::InvalidParameterName(
                "Search is limited to 256 characters".into(),
            ));
        }
        if terms.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let mut sql = String::from(
            "SELECT t.album, t.artist,
                    MAX(t.year), COUNT(*),
                    COALESCE(SUM(t.duration_ms), 0), MIN(t.id)
             FROM tracks t WHERE t.available = 1 AND t.album IS NOT NULL AND trim(t.album) != ''
             GROUP BY t.album COLLATE NOCASE, t.artist COLLATE NOCASE
             HAVING MAX(CASE WHEN 1=1",
        );
        let mut values = Vec::with_capacity(terms.len() + 1);
        for term in terms {
            sql.push_str(" AND instr(t.search_text, ?) > 0");
            values.push(rusqlite::types::Value::Text(term));
        }
        sql.push_str(" THEN 1 ELSE 0 END) = 1
                     ORDER BY t.album COLLATE NOCASE, t.artist COLLATE NOCASE LIMIT ?");
        values.push(rusqlite::types::Value::Integer(i64::from(limit.min(20))));
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement.query_map(rusqlite::params_from_iter(values), |row| {
            Ok(LibraryAlbum {
                title: row.get(0)?,
                artist: row.get(1)?,
                year: row.get(2)?,
                track_count: row.get(3)?,
                duration_ms: row.get(4)?,
                cover_track_id: row.get(5)?,
            })
        })?;
        rows.collect()
    }

    pub fn search_artists(&self, query: &str, limit: u32) -> rusqlite::Result<Vec<LibraryArtist>> {
        let terms: Vec<String> = normalize_search(query)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        if query.chars().count() > 256 {
            return Err(rusqlite::Error::InvalidParameterName(
                "Search is limited to 256 characters".into(),
            ));
        }
        if terms.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let mut sql = String::from(
            "SELECT t.artist, COUNT(DISTINCT t.album), COUNT(*)
             FROM tracks t WHERE t.available = 1 AND t.artist IS NOT NULL AND trim(t.artist) != ''
             GROUP BY t.artist COLLATE NOCASE
             HAVING MAX(CASE WHEN 1=1",
        );
        let mut values = Vec::with_capacity(terms.len() + 1);
        for term in terms {
            sql.push_str(" AND instr(t.search_text, ?) > 0");
            values.push(rusqlite::types::Value::Text(term));
        }
        sql.push_str(" THEN 1 ELSE 0 END) = 1
                     ORDER BY t.artist COLLATE NOCASE LIMIT ?");
        values.push(rusqlite::types::Value::Integer(i64::from(limit.min(20))));
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement.query_map(rusqlite::params_from_iter(values), |row| {
            Ok(LibraryArtist {
                name: row.get(0)?,
                album_count: row.get(1)?,
                track_count: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn search_playlists(&self, query: &str, limit: u32) -> rusqlite::Result<Vec<Playlist>> {
        let terms: Vec<String> = normalize_search(query)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        if query.chars().count() > 256 {
            return Err(rusqlite::Error::InvalidParameterName(
                "Search is limited to 256 characters".into(),
            ));
        }
        if terms.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let all = self.list_playlists()?;
        let mut matches = Vec::new();
        for playlist in all {
            let normalized = normalize_search(&playlist.name);
            if terms.iter().all(|term| normalized.contains(term)) {
                matches.push(playlist);
                if matches.len() >= limit.min(20) as usize {
                    break;
                }
            }
        }
        Ok(matches)
    }

    pub fn search_library(
        &self,
        query: &str,
        offset: u32,
        include_collections: bool,
    ) -> rusqlite::Result<LibrarySearchResults> {
        let tracks = self.search_tracks(query, 50, offset)?;
        let (albums, artists, playlists) = if include_collections {
            (
                self.search_albums(query, 12)?,
                self.search_artists(query, 12)?,
                self.search_playlists(query, 12)?,
            )
        } else {
            (Vec::new(), Vec::new(), Vec::new())
        };

        Ok(LibrarySearchResults {
            tracks,
            albums,
            artists,
            playlists,
        })
    }
    /// Set an explicit desired value, so retrying a command cannot reverse it.
    pub fn set_favorite(&mut self, id: i64, favorite: bool) -> rusqlite::Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM tracks WHERE id = ?1)",
            [id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        if favorite {
            tx.execute("INSERT INTO favorites(track_id, created_at) VALUES (?1, unixepoch()) ON CONFLICT(track_id) DO NOTHING", [id])?;
        } else {
            tx.execute("DELETE FROM favorites WHERE track_id = ?1", [id])?;
        }
        tx.commit()
    }
    pub fn track_for_playback(&self, id: i64) -> rusqlite::Result<Option<ScannedTrack>> {
        self.connection
            .query_row(
                "SELECT id, uri, title, artist, album, genre, track_number, disc_number, year, duration_ms
                 FROM tracks WHERE id = ?1 AND available = 1",
                [id],
                |row| Ok(row_to_scanned_track(row)?.1),
            )
            .optional()
    }

    pub fn playback_queue_for_ids(
        &self,
        ids: &[i64],
    ) -> rusqlite::Result<Option<Vec<ScannedTrack>>> {
        let mut statement = self.connection.prepare(
            "SELECT id, uri, title, artist, album, genre, track_number, disc_number, year, duration_ms
             FROM tracks WHERE id = ?1 AND available = 1",
        )?;
        let mut tracks = Vec::with_capacity(ids.len());
        for id in ids {
            let track = statement
                .query_row([id], |row| Ok(row_to_scanned_track(row)?.1))
                .optional()?;
            let Some(track) = track else {
                return Ok(None);
            };
            tracks.push(track);
        }
        Ok(Some(tracks))
    }

    /// Resolve a queue of track IDs, skipping unavailable entries while preserving order, duplicates,
    /// and the selected `start_index`. Returns `Ok(None)` if `ids[start_index]` is unavailable or empty.
    pub fn available_playback_queue_for_ids(
        &self,
        ids: &[i64],
        start_index: usize,
    ) -> rusqlite::Result<Option<(Vec<ScannedTrack>, usize)>> {
        if ids.is_empty() || start_index >= ids.len() {
            return Ok(None);
        }
        let mut unique_ids = Vec::with_capacity(ids.len());
        let mut seen = std::collections::HashSet::with_capacity(ids.len());
        for &id in ids {
            if seen.insert(id) {
                unique_ids.push(id);
            }
        }
        let mut by_id = std::collections::HashMap::with_capacity(unique_ids.len());
        for chunk in unique_ids.chunks(500) {
            let placeholders = vec!["?"; chunk.len()].join(", ");
            let sql = format!(
                "SELECT id, uri, title, artist, album, genre, track_number, disc_number, year, duration_ms
                 FROM tracks WHERE available = 1 AND id IN ({placeholders})"
            );
            let mut statement = self.connection.prepare(&sql)?;
            let mut rows = statement.query(rusqlite::params_from_iter(chunk.iter().copied()))?;
            while let Some(row) = rows.next()? {
                let (id, track) = row_to_scanned_track(row)?;
                by_id.insert(id, track);
            }
        }
        if !by_id.contains_key(&ids[start_index]) {
            return Ok(None);
        }
        let mut queue = Vec::with_capacity(ids.len());
        let mut resolved_start = None;
        for (orig_idx, &id) in ids.iter().enumerate() {
            let Some(track) = by_id.get(&id) else {
                continue;
            };
            if orig_idx == start_index {
                resolved_start = Some(queue.len());
            }
            queue.push(track.clone());
        }
        Ok(resolved_start.filter(|_| !queue.is_empty()).map(|idx| (queue, idx)))
    }

    pub fn shuffled_playback_queue(&self) -> rusqlite::Result<Vec<ScannedTrack>> {
        let mut statement = self.connection.prepare(
            "SELECT id, uri, title, artist, album, genre, track_number, disc_number, year, duration_ms
             FROM tracks WHERE available = 1 ORDER BY random()",
        )?;
        let rows = statement.query_map([], |row| Ok(row_to_scanned_track(row)?.1))?;
        rows.collect()
    }
    pub fn track_details(&self, id: i64) -> rusqlite::Result<Option<TrackDetails>> {
        use rusqlite::OptionalExtension;
        self.connection
            .query_row(
                "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, t.available,
                        (SELECT s.display_name FROM sources s JOIN track_sources st ON st.source_id = s.id WHERE st.track_id = t.id AND s.active = 1 ORDER BY s.id LIMIT 1)
                 FROM tracks t
                 WHERE t.id = ?1",
                [id],
                |row| {
                    Ok(TrackDetails {
                        id: row.get(0)?,
                        uri: row.get(1)?,
                        title: row.get(2)?,
                        artist: row.get(3)?,
                        album: row.get(4)?,
                        genre: row.get(5)?,
                        track_number: row.get(6)?,
                        disc_number: row.get(7)?,
                        year: row.get(8)?,
                        duration_ms: row.get(9)?,
                        available: row.get(10)?,
                        source_name: row.get(11)?,
                    })
                },
            )
            .optional()
    }
    pub fn track_details_by_uri(&self, uri: &str) -> rusqlite::Result<Option<TrackDetails>> {
        use rusqlite::OptionalExtension;
        self.connection
            .query_row(
                "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, t.available,
                        (SELECT s.display_name FROM sources s JOIN track_sources st ON st.source_id = s.id WHERE st.track_id = t.id AND s.active = 1 ORDER BY s.id LIMIT 1)
                 FROM tracks t
                 WHERE t.uri = ?1",
                [uri],
                |row| {
                    Ok(TrackDetails {
                        id: row.get(0)?,
                        uri: row.get(1)?,
                        title: row.get(2)?,
                        artist: row.get(3)?,
                        album: row.get(4)?,
                        genre: row.get(5)?,
                        track_number: row.get(6)?,
                        disc_number: row.get(7)?,
                        year: row.get(8)?,
                        duration_ms: row.get(9)?,
                        available: row.get(10)?,
                        source_name: row.get(11)?,
                    })
                },
            )
            .optional()
    }

    /// Record only media events that resolve to a currently available library item.
    /// Event IDs make retries safe when the native journal is acknowledged after commit.
    pub fn record_playback_events(&mut self, events: &[PlaybackEvent]) -> rusqlite::Result<u32> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut inserted = 0u32;
        let mut find_track = tx.prepare_cached(
            "SELECT id FROM tracks WHERE uri = ?1 AND available = 1 ORDER BY id LIMIT 1",
        )?;
        let mut add_event = tx.prepare_cached(
            "INSERT OR IGNORE INTO play_history(event_id, track_id, played_at) VALUES (?1, ?2, ?3)",
        )?;
        for event in events {
            if event.id.is_empty()
                || event.id.len() > 64
                || event.uri.len() > 4096
                || !event.uri.starts_with("content://")
                || event.played_at < 0
            {
                continue;
            }
            let track_id: Option<i64> = find_track
                .query_row([&event.uri], |row| row.get(0))
                .optional()?;
            let Some(track_id) = track_id else { continue };
            add_event.execute(params![event.id, track_id, event.played_at])?;
            inserted += tx.changes() as u32;
        }
        drop(find_track);
        drop(add_event);
        tx.commit()?;
        Ok(inserted)
    }

    pub fn recently_played_tracks(
        &self,
        limit: u32,
        offset: u32,
    ) -> rusqlite::Result<Vec<LibraryTrack>> {
        let mut statement = self.connection.prepare(
            "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
             FROM tracks t
             LEFT JOIN favorites f ON f.track_id = t.id
             JOIN play_history latest ON latest.id = (
                 SELECT h.id FROM play_history h WHERE h.track_id = t.id
                 ORDER BY h.played_at DESC, h.id DESC LIMIT 1
             )
             WHERE t.available = 1
             ORDER BY latest.played_at DESC, latest.id DESC
             LIMIT ?1 OFFSET ?2",
        )?;
        let rows = statement.query_map(params![limit.min(100), offset], |row| {
            Ok(LibraryTrack {
                id: row.get(0)?,
                title: row.get(1)?,
                artist: row.get(2)?,
                album: row.get(3)?,
                genre: row.get(4)?,
                track_number: row.get(5)?,
                disc_number: row.get(6)?,
                year: row.get(7)?,
                duration_ms: row.get(8)?,
                favorite: row.get(9)?,
            })
        })?;
        rows.collect()
    }

    pub fn library_stats(&self) -> rusqlite::Result<LibraryStats> {
        let (track_count, total_duration_ms): (u32, i64) = self.connection.query_row(
            "SELECT COUNT(*), COALESCE(SUM(duration_ms), 0) FROM tracks WHERE available = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let album_count: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM (
                 SELECT album, artist FROM tracks
                 WHERE available = 1 AND album IS NOT NULL AND trim(album) != ''
                 GROUP BY album COLLATE NOCASE, artist COLLATE NOCASE
             )",
            [],
            |row| row.get(0),
        )?;
        let artist_count: u32 = self.connection.query_row(
            "SELECT COUNT(DISTINCT artist COLLATE NOCASE) FROM tracks WHERE available = 1 AND artist IS NOT NULL AND trim(artist) != ''",
            [],
            |row| row.get(0),
        )?;
        let playlist_count: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM playlists",
            [],
            |row| row.get(0),
        )?;
        let favorite_count: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM favorites f JOIN tracks t ON t.id = f.track_id WHERE t.available = 1",
            [],
            |row| row.get(0),
        )?;
        Ok(LibraryStats {
            track_count,
            album_count,
            artist_count,
            playlist_count,
            favorite_count,
            total_duration_ms: total_duration_ms.max(0) as u64,
        })
    }

    pub fn library_health(&self) -> rusqlite::Result<LibraryHealthReport> {
        let total_tracks: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM tracks WHERE available = 1",
            [],
            |row| row.get(0),
        )?;
        let missing_artist: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM tracks WHERE available = 1 AND (artist IS NULL OR trim(artist) = '')",
            [], |row| row.get(0),
        )?;
        let missing_album: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM tracks WHERE available = 1 AND (album IS NULL OR trim(album) = '')",
            [], |row| row.get(0),
        )?;
        let missing_genre: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM tracks WHERE available = 1 AND (genre IS NULL OR trim(genre) = '')",
            [], |row| row.get(0),
        )?;
        let missing_year: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM tracks WHERE available = 1 AND (year IS NULL OR year <= 0)",
            [], |row| row.get(0),
        )?;
        let missing_track_number: u32 = self.connection.query_row(
            "SELECT COUNT(*) FROM tracks WHERE available = 1 AND (track_number IS NULL OR track_number <= 0)",
            [], |row| row.get(0),
        )?;
        let mut statement = self.connection.prepare(
            "SELECT id, uri, title, artist, album, genre, year, track_number
             FROM tracks WHERE available = 1 AND (
               artist IS NULL OR trim(artist) = '' OR album IS NULL OR trim(album) = '' OR
               genre IS NULL OR trim(genre) = '' OR year IS NULL OR year <= 0 OR
               track_number IS NULL OR track_number <= 0
             ) ORDER BY title COLLATE NOCASE, id LIMIT 40",
        )?;
        let rows = statement.query_map([], |row| {
            let id: i64 = row.get(0)?;
            let uri: String = row.get(1)?;
            let title: String = row.get(2)?;
            let artist: Option<String> = row.get(3)?;
            let album: Option<String> = row.get(4)?;
            let genre: Option<String> = row.get(5)?;
            let year: Option<i64> = row.get(6)?;
            let track_number: Option<i64> = row.get(7)?;
            let mut missing_fields = Vec::new();
            if artist.as_deref().map_or(true, |value| value.trim().is_empty()) { missing_fields.push("Artist".to_owned()); }
            if album.as_deref().map_or(true, |value| value.trim().is_empty()) { missing_fields.push("Album".to_owned()); }
            if genre.as_deref().map_or(true, |value| value.trim().is_empty()) { missing_fields.push("Genre".to_owned()); }
            if year.map_or(true, |value| value <= 0) { missing_fields.push("Year".to_owned()); }
            if track_number.map_or(true, |value| value <= 0) { missing_fields.push("Track number".to_owned()); }
            Ok(MetadataIssueTrack { id, uri, title, artist, album, genre, year, missing_fields })
        })?;
        Ok(LibraryHealthReport {
            total_tracks,
            missing_artist,
            missing_album,
            missing_genre,
            missing_year,
            missing_track_number,
            issue_tracks: rows.collect::<rusqlite::Result<Vec<_>>>()?,
        })
    }

    /// Save reversible MOTE catalog metadata overrides without writing to the audio file.
    pub fn update_track_metadata(
        &mut self,
        track_id: i64,
        update: &TrackMetadataUpdate,
    ) -> rusqlite::Result<TrackDetails> {
        let title = update.title.trim();
        if title.is_empty() || title.chars().count() > 300 {
            return Err(rusqlite::Error::InvalidParameterName("Title must contain 1–300 characters".into()));
        }
        let clean_optional = |value: &Option<String>, field: &str, limit: usize| -> rusqlite::Result<Option<String>> {
            let Some(value) = value.as_ref() else { return Ok(None); };
            let value = value.trim();
            if value.chars().count() > limit {
                return Err(rusqlite::Error::InvalidParameterName(format!("{field} is too long")));
            }
            Ok((!value.is_empty()).then(|| value.to_owned()))
        };
        let artist = clean_optional(&update.artist, "Artist", 300)?;
        let album = clean_optional(&update.album, "Album", 300)?;
        let genre = clean_optional(&update.genre, "Genre", 120)?;
        for (field, value) in [("Track number", update.track_number), ("Disc number", update.disc_number)] {
            if value.is_some_and(|number| !(1..=9999).contains(&number)) {
                return Err(rusqlite::Error::InvalidParameterName(format!("{field} must be from 1 to 9999")));
            }
        }
        if update.year.is_some_and(|year| !(1000..=9999).contains(&year)) {
            return Err(rusqlite::Error::InvalidParameterName("Year must be from 1000 to 9999".into()));
        }
        let title = title.to_owned();
        let search_text = search_key(&title, artist.as_deref(), album.as_deref(), genre.as_deref());
        let tx = self.connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "UPDATE tracks SET title = ?1, artist = ?2, album = ?3, genre = ?4,
               track_number = ?5, disc_number = ?6, year = ?7, search_text = ?8 WHERE id = ?9",
            params![title, artist, album, genre, update.track_number, update.disc_number, update.year, search_text, track_id],
        )?;
        if changed == 0 { return Err(rusqlite::Error::QueryReturnedNoRows); }
        tx.execute("DELETE FROM track_metadata_overrides WHERE track_id = ?1", [track_id])?;
        let mut insert = tx.prepare_cached(
            "INSERT INTO track_metadata_overrides(track_id, field_key, value) VALUES (?1, ?2, ?3)",
        )?;
        let values = [
            ("title", title),
            ("artist", artist.unwrap_or_default()),
            ("album", album.unwrap_or_default()),
            ("genre", genre.unwrap_or_default()),
            ("track_number", update.track_number.map(|value| value.to_string()).unwrap_or_default()),
            ("disc_number", update.disc_number.map(|value| value.to_string()).unwrap_or_default()),
            ("year", update.year.map(|value| value.to_string()).unwrap_or_default()),
        ];
        for (key, value) in values { insert.execute(params![track_id, key, value])?; }
        drop(insert);
        tx.commit()?;
        self.track_details(track_id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
    }

    pub fn list_albums(&self, limit: u32, offset: u32) -> rusqlite::Result<Vec<LibraryAlbum>> {
        let mut statement = self.connection.prepare(
            "SELECT t.album, t.artist,
                    MAX(t.year), COUNT(*), COALESCE(SUM(t.duration_ms), 0), MIN(t.id)
             FROM tracks t
             WHERE t.available = 1 AND t.album IS NOT NULL AND trim(t.album) != ''
             GROUP BY t.album COLLATE NOCASE, t.artist COLLATE NOCASE
             ORDER BY t.album COLLATE NOCASE, t.artist COLLATE NOCASE
             LIMIT ?1 OFFSET ?2",
        )?;
        let rows = statement.query_map(params![limit.min(200), offset], |row| {
            Ok(LibraryAlbum {
                title: row.get(0)?,
                artist: row.get(1)?,
                year: row.get(2)?,
                track_count: row.get(3)?,
                duration_ms: row.get(4)?,
                cover_track_id: row.get(5)?,
            })
        })?;
        rows.collect()
    }

    pub fn list_artists(&self, limit: u32, offset: u32) -> rusqlite::Result<Vec<LibraryArtist>> {
        let mut statement = self.connection.prepare(
            "SELECT t.artist, COUNT(DISTINCT t.album), COUNT(*)
             FROM tracks t
             WHERE t.available = 1 AND t.artist IS NOT NULL AND trim(t.artist) != ''
             GROUP BY t.artist COLLATE NOCASE
             ORDER BY t.artist COLLATE NOCASE
             LIMIT ?1 OFFSET ?2",
        )?;
        let rows = statement.query_map(params![limit.min(200), offset], |row| {
            Ok(LibraryArtist {
                name: row.get(0)?,
                album_count: row.get(1)?,
                track_count: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn album_tracks(
        &self,
        album: &str,
        artist: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> rusqlite::Result<Vec<LibraryTrack>> {
        let mut statement = self.connection.prepare(
            "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
             FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
             WHERE t.available = 1 AND t.album = ?1 COLLATE NOCASE
               AND t.artist IS ?2 COLLATE NOCASE
             ORDER BY t.album COLLATE NOCASE, COALESCE(t.disc_number, 1), t.track_number IS NULL, t.track_number, t.title COLLATE NOCASE, t.id
             LIMIT ?3 OFFSET ?4",
        )?;
        let rows = statement.query_map(params![album, artist, limit.min(200), offset], |row| {
            Ok(LibraryTrack {
                id: row.get(0)?,
                title: row.get(1)?,
                artist: row.get(2)?,
                album: row.get(3)?,
                genre: row.get(4)?,
                track_number: row.get(5)?,
                disc_number: row.get(6)?,
                year: row.get(7)?,
                duration_ms: row.get(8)?,
                favorite: row.get(9)?,
            })
        })?;
        rows.collect()
    }

    pub fn artist_tracks(
        &self,
        artist: &str,
        limit: u32,
        offset: u32,
    ) -> rusqlite::Result<Vec<LibraryTrack>> {
        self.collection_tracks("t.artist", artist, limit, offset)
    }

    fn collection_tracks(
        &self,
        column: &str,
        value: &str,
        limit: u32,
        offset: u32,
    ) -> rusqlite::Result<Vec<LibraryTrack>> {
        // The only callers pass one of these fixed column names.
        let sql = format!(
            "SELECT t.id, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, f.track_id IS NOT NULL
             FROM tracks t LEFT JOIN favorites f ON f.track_id = t.id
             WHERE t.available = 1 AND {column} = ?1 COLLATE NOCASE
             ORDER BY t.album COLLATE NOCASE, COALESCE(t.disc_number, 1), t.track_number IS NULL, t.track_number, t.title COLLATE NOCASE, t.id
             LIMIT ?2 OFFSET ?3"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let rows = statement.query_map(params![value, limit.min(200), offset], |row| {
            Ok(LibraryTrack {
                id: row.get(0)?,
                title: row.get(1)?,
                artist: row.get(2)?,
                album: row.get(3)?,
                genre: row.get(4)?,
                track_number: row.get(5)?,
                disc_number: row.get(6)?,
                year: row.get(7)?,
                duration_ms: row.get(8)?,
                favorite: row.get(9)?,
            })
        })?;
        rows.collect()
    }

    pub fn album_queue(
        &self,
        album: &str,
        artist: Option<&str>,
        start_track_id: i64,
    ) -> rusqlite::Result<Option<(Vec<ScannedTrack>, usize)>> {
        let mut statement = self.connection.prepare(
            "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms
             FROM tracks t WHERE t.available = 1 AND t.album = ?1 COLLATE NOCASE
               AND t.artist IS ?2 COLLATE NOCASE
             ORDER BY t.album COLLATE NOCASE, COALESCE(t.disc_number, 1), t.track_number IS NULL, t.track_number, t.title COLLATE NOCASE, t.id LIMIT 10000",
        )?;
        let mut rows = statement.query(params![album, artist])?;
        let mut tracks = Vec::new();
        let mut start_index = None;
        while let Some(row) = rows.next()? {
            let (id, track) = row_to_scanned_track(row)?;
            if id == start_track_id {
                start_index = Some(tracks.len());
            }
            tracks.push(track);
        }
        Ok(start_index.map(|index| (tracks, index)))
    }

    pub fn artist_queue(
        &self,
        artist: &str,
        start_track_id: i64,
    ) -> rusqlite::Result<Option<(Vec<ScannedTrack>, usize)>> {
        self.collection_queue("t.artist", artist, start_track_id)
    }

    fn collection_queue(
        &self,
        column: &str,
        value: &str,
        start_track_id: i64,
    ) -> rusqlite::Result<Option<(Vec<ScannedTrack>, usize)>> {
        let sql = format!(
            "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms
             FROM tracks t WHERE t.available = 1 AND {column} = ?1 COLLATE NOCASE
             ORDER BY t.album COLLATE NOCASE, COALESCE(t.disc_number, 1), t.track_number IS NULL, t.track_number, t.title COLLATE NOCASE, t.id LIMIT 10000"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let mut rows = statement.query([value])?;
        let mut tracks = Vec::new();
        let mut start_index = None;
        while let Some(row) = rows.next()? {
            let (id, track) = row_to_scanned_track(row)?;
            if id == start_track_id {
                start_index = Some(tracks.len());
            }
            tracks.push(track);
        }
        Ok(start_index.map(|index| (tracks, index)))
    }

    pub fn create_playlist(&self, name: &str) -> rusqlite::Result<i64> {
        self.connection.execute("INSERT INTO playlists(name, created_at, updated_at) VALUES (?1, unixepoch(), unixepoch())", [name.trim()])?;
        Ok(self.connection.last_insert_rowid())
    }
    pub fn rename_playlist(&self, id: i64, name: &str) -> rusqlite::Result<()> {
        if self.connection.execute(
            "UPDATE playlists SET name = ?1, updated_at = unixepoch() WHERE id = ?2",
            params![name.trim(), id],
        )? == 0
        {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }
    pub fn delete_playlist(&self, id: i64) -> rusqlite::Result<()> {
        if self
            .connection
            .execute("DELETE FROM playlists WHERE id = ?1", [id])?
            == 0
        {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }
    pub fn list_playlists(&self) -> rusqlite::Result<Vec<Playlist>> {
        let mut stmt = self.connection.prepare("SELECT p.id, p.name, COUNT(i.id) FROM playlists p LEFT JOIN playlist_items i ON i.playlist_id = p.id GROUP BY p.id ORDER BY p.name COLLATE NOCASE, p.id")?;
        let rows = stmt.query_map([], |row| {
            Ok(Playlist {
                id: row.get(0)?,
                name: row.get(1)?,
                track_count: row.get(2)?,
            })
        })?;
        rows.collect()
    }
    pub fn list_playlist_items(
        &self,
        playlist_id: i64,
        limit: u32,
        offset: u32,
    ) -> rusqlite::Result<Vec<PlaylistItem>> {
        let mut stmt = self.connection.prepare("SELECT i.id, t.id, t.title, t.available FROM playlist_items i JOIN tracks t ON t.id = i.track_id WHERE i.playlist_id = ?1 ORDER BY i.position LIMIT ?2 OFFSET ?3")?;
        let rows = stmt.query_map(params![playlist_id, limit.min(100), offset], |row| {
            Ok(PlaylistItem {
                id: row.get(0)?,
                track_id: row.get(1)?,
                title: row.get(2)?,
                available: row.get(3)?,
            })
        })?;
        rows.collect()
    }
    pub fn random_available_playlist_item(&self, playlist_id: i64) -> rusqlite::Result<Option<i64>> {
        self.connection
            .query_row(
                "SELECT i.id FROM playlist_items i
                 JOIN tracks t ON t.id = i.track_id
                 WHERE i.playlist_id = ?1 AND t.available = 1
                 ORDER BY RANDOM() LIMIT 1",
                [playlist_id],
                |row| row.get(0),
            )
            .optional()
    }
    /// Resolve the selected playlist item by item ID, preserving duplicate tracks.
    pub fn playlist_queue(
        &self,
        playlist_id: i64,
        start_item_id: Option<i64>,
    ) -> rusqlite::Result<(Vec<ScannedTrack>, usize, Option<usize>)> {
        let exists: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM playlists WHERE id = ?1)",
            [playlist_id],
            |r| r.get(0),
        )?;
        if !exists {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        let mut statement = self.connection.prepare(
            "SELECT t.id, t.uri, t.title, t.artist, t.album, t.genre, t.track_number, t.disc_number, t.year, t.duration_ms, t.available, i.id
             FROM playlist_items i JOIN tracks t ON t.id = i.track_id WHERE i.playlist_id = ?1 ORDER BY i.position",
        )?;
        let mut rows = statement.query([playlist_id])?;
        let mut tracks = Vec::new();
        let mut unavailable = 0usize;
        let mut start_index = if start_item_id.is_none() {
            Some(0)
        } else {
            None
        };
        while let Some(row) = rows.next()? {
            if tracks.len() + unavailable >= 10000 {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Playlist exceeds the 10,000-song queue limit".into(),
                ));
            }
            if !row.get::<_, bool>(10)? {
                unavailable += 1;
                continue;
            }
            if start_item_id == Some(row.get::<_, i64>(11)?) {
                start_index = Some(tracks.len());
            }
            tracks.push(row_to_scanned_track(row)?.1);
        }
        Ok((tracks, unavailable, start_index))
    }
    pub fn append_playlist_track(
        &mut self,
        playlist_id: i64,
        track_id: i64,
    ) -> rusqlite::Result<i64> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("INSERT INTO playlist_items(playlist_id, track_id, position) SELECT ?1, ?2, COALESCE(MAX(position) + 1, 0) FROM playlist_items WHERE playlist_id = ?1", params![playlist_id, track_id])?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "UPDATE playlists SET updated_at = unixepoch() WHERE id = ?1",
            [playlist_id],
        )?;
        tx.commit()?;
        Ok(id)
    }

    pub fn append_playlist_tracks(
        &mut self,
        playlist_id: i64,
        track_ids: &[i64],
    ) -> rusqlite::Result<usize> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM playlists WHERE id = ?1)",
            [playlist_id],
            |r| r.get(0),
        )?;
        if !exists {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        if track_ids.is_empty() {
            tx.commit()?;
            return Ok(0);
        }
        let mut next_pos: i64 = tx.query_row(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM playlist_items WHERE playlist_id = ?1",
            [playlist_id],
            |r| r.get(0),
        )?;
        let mut insert = tx.prepare_cached(
            "INSERT INTO playlist_items(playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
        )?;
        for &track_id in track_ids {
            insert.execute(params![playlist_id, track_id, next_pos])?;
            next_pos += 1;
        }
        drop(insert);
        tx.execute(
            "UPDATE playlists SET updated_at = unixepoch() WHERE id = ?1",
            [playlist_id],
        )?;
        tx.commit()?;
        Ok(track_ids.len())
    }

    /// Delete a track and cascade cleanly across playlists (re-compacting positions) and child tables.
    pub fn delete_track(&mut self, track_id: i64) -> rusqlite::Result<Option<String>> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let uri: Option<String> = tx
            .query_row("SELECT uri FROM tracks WHERE id = ?1", [track_id], |row| {
                row.get(0)
            })
            .optional()?;
        let Some(uri) = uri else {
            return Ok(None);
        };
        let affected_playlists = {
            let mut stmt = tx.prepare_cached(
                "SELECT DISTINCT playlist_id FROM playlist_items WHERE track_id = ?1",
            )?;
            let rows = stmt
                .query_map([track_id], |row| row.get::<_, i64>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows
        };
        if !affected_playlists.is_empty() {
            tx.execute("DELETE FROM playlist_items WHERE track_id = ?1", [track_id])?;
            let mut list_items = tx.prepare_cached(
                "SELECT id, position FROM playlist_items WHERE playlist_id = ?1 ORDER BY position ASC, id ASC",
            )?;
            let mut update_pos = tx.prepare_cached(
                "UPDATE playlist_items SET position = ?1 WHERE id = ?2",
            )?;
            let mut touch_pl = tx.prepare_cached(
                "UPDATE playlists SET updated_at = unixepoch() WHERE id = ?1",
            )?;
            for playlist_id in affected_playlists {
                let items = list_items
                    .query_map([playlist_id], |row| {
                        Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                for (new_pos, (item_id, old_pos)) in items.into_iter().enumerate() {
                    let new_pos = new_pos as i64;
                    if old_pos != new_pos {
                        update_pos.execute(params![new_pos, item_id])?;
                    }
                }
                touch_pl.execute([playlist_id])?;
            }
        }
        tx.execute("DELETE FROM tracks WHERE id = ?1", [track_id])?;
        tx.commit()?;
        Ok(Some(uri))
    }
    /// Swap an item with its adjacent neighbor. Returns false when already at an edge.
    pub fn move_playlist_item(
        &mut self,
        playlist_id: i64,
        item_id: i64,
        down: bool,
    ) -> rusqlite::Result<bool> {
        use rusqlite::OptionalExtension;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let position: i64 = tx.query_row(
            "SELECT position FROM playlist_items WHERE playlist_id = ?1 AND id = ?2",
            params![playlist_id, item_id],
            |r| r.get(0),
        )?;
        let neighbor_sql = if down {
            "SELECT id, position FROM playlist_items WHERE playlist_id = ?1 AND position > ?2 ORDER BY position ASC LIMIT 1"
        } else {
            "SELECT id, position FROM playlist_items WHERE playlist_id = ?1 AND position < ?2 ORDER BY position DESC LIMIT 1"
        };
        let neighbor: Option<(i64, i64)> = tx
            .query_row(neighbor_sql, params![playlist_id, position], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let Some((neighbor_id, neighbor_position)) = neighbor else {
            tx.commit()?;
            return Ok(false);
        };
        let max_position: i64 = tx.query_row(
            "SELECT MAX(position) FROM playlist_items WHERE playlist_id = ?1",
            [playlist_id],
            |r| r.get(0),
        )?;
        let temporary = max_position
            .checked_add(1)
            .ok_or(rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "UPDATE playlist_items SET position = ?1 WHERE id = ?2 AND playlist_id = ?3",
            params![temporary, item_id, playlist_id],
        )?;
        tx.execute(
            "UPDATE playlist_items SET position = ?1 WHERE id = ?2 AND playlist_id = ?3",
            params![position, neighbor_id, playlist_id],
        )?;
        tx.execute(
            "UPDATE playlist_items SET position = ?1 WHERE id = ?2 AND playlist_id = ?3",
            params![neighbor_position, item_id, playlist_id],
        )?;
        tx.execute(
            "UPDATE playlists SET updated_at = unixepoch() WHERE id = ?1",
            [playlist_id],
        )?;
        tx.commit()?;
        Ok(true)
    }
    pub fn remove_playlist_item(&self, playlist_id: i64, item_id: i64) -> rusqlite::Result<()> {
        if self.connection.execute(
            "DELETE FROM playlist_items WHERE id = ?1 AND playlist_id = ?2",
            params![item_id, playlist_id],
        )? == 0
        {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }
    pub fn available_count(&self) -> rusqlite::Result<i64> {
        self.connection.query_row(
            "SELECT COUNT(*) FROM tracks WHERE available = 1",
            [],
            |row| row.get(0),
        )
    }

    pub fn export_user_data(&self) -> rusqlite::Result<UserDataBackup> {
        let mut fav_stmt = self.connection.prepare(
            "SELECT t.title, t.artist, t.album, t.uri
             FROM favorites f
             JOIN tracks t ON t.id = f.track_id
             ORDER BY f.created_at ASC, f.track_id ASC",
        )?;
        let fav_rows = fav_stmt.query_map([], |row| {
            Ok(BackupTrackRef {
                title: row.get(0)?,
                artist: row.get(1)?,
                album: row.get(2)?,
                uri: row.get(3)?,
            })
        })?;
        let favorites = fav_rows.collect::<rusqlite::Result<Vec<_>>>()?;

        let mut pl_stmt = self.connection.prepare(
            "SELECT id, name FROM playlists ORDER BY id ASC",
        )?;
        let mut item_stmt = self.connection.prepare(
            "SELECT t.title, t.artist, t.album, t.uri
             FROM playlist_items pi
             JOIN tracks t ON t.id = pi.track_id
             WHERE pi.playlist_id = ?1
             ORDER BY pi.position ASC, pi.id ASC",
        )?;
        let mut playlists = Vec::new();
        let pl_rows = pl_stmt.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        for pl in pl_rows {
            let (pl_id, pl_name) = pl?;
            let track_rows = item_stmt.query_map([pl_id], |row| {
                Ok(BackupTrackRef {
                    title: row.get(0)?,
                    artist: row.get(1)?,
                    album: row.get(2)?,
                    uri: row.get(3)?,
                })
            })?;
            let tracks = track_rows.collect::<rusqlite::Result<Vec<_>>>()?;
            playlists.push(BackupPlaylist {
                name: pl_name,
                tracks,
            });
        }

        let mut ovr_stmt = self.connection.prepare(
            "SELECT t.title, t.artist, t.album, t.uri, m.field_key, m.value
             FROM track_metadata_overrides m
             JOIN tracks t ON t.id = m.track_id
             ORDER BY m.track_id ASC, m.field_key ASC",
        )?;
        let metadata_overrides = ovr_stmt
            .query_map([], |row| {
                Ok(BackupMetadataOverride {
                    track: BackupTrackRef {
                        title: row.get(0)?,
                        artist: row.get(1)?,
                        album: row.get(2)?,
                        uri: row.get(3)?,
                    },
                    field_key: row.get(4)?,
                    value: row.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;

        Ok(UserDataBackup {
            version: 2,
            exported_at: now,
            favorites,
            playlists,
            metadata_overrides,
        })
    }

    pub fn import_user_data(&mut self, backup: &UserDataBackup) -> rusqlite::Result<ImportSummary> {
        if backup.version != 1 && backup.version != 2 {
            return Err(rusqlite::Error::InvalidParameterName(
                "Unsupported backup version".into(),
            ));
        }
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;

        let mut find_track = tx.prepare_cached(
            "SELECT id FROM tracks
             WHERE available = 1 AND (
                 uri = ?1 OR (
                     title = ?2 COLLATE NOCASE
                     AND (artist IS ?3 OR artist = ?3 COLLATE NOCASE)
                     AND (album IS ?4 OR album = ?4 COLLATE NOCASE)
                 )
             )
             ORDER BY CASE WHEN uri = ?1 THEN 0 ELSE 1 END, id
             LIMIT 1",
        )?;

        let mut favorites_restored = 0u32;
        let mut add_fav = tx.prepare_cached(
            "INSERT INTO favorites(track_id, created_at) VALUES (?1, unixepoch()) ON CONFLICT(track_id) DO NOTHING",
        )?;
        for fav in &backup.favorites {
            let track_id: Option<i64> = find_track
                .query_row(params![fav.uri, fav.title, fav.artist, fav.album], |r| r.get(0))
                .optional()?;
            if let Some(id) = track_id {
                favorites_restored += add_fav.execute([id])? as u32;
            }
        }

        let mut playlists_restored = 0u32;
        let mut playlist_tracks_restored = 0u32;

        let mut find_pl = tx.prepare_cached("SELECT id FROM playlists WHERE name = ?1 ORDER BY id LIMIT 1")?;
        let mut create_pl = tx.prepare_cached("INSERT INTO playlists(name, created_at, updated_at) VALUES (?1, unixepoch(), unixepoch())")?;
        let mut existing_item_count = tx.prepare_cached(
            "SELECT COUNT(*) FROM playlist_items WHERE playlist_id = ?1 AND track_id = ?2",
        )?;
        let mut add_item = tx.prepare_cached(
            "INSERT INTO playlist_items(playlist_id, track_id, position)
             SELECT ?1, ?2, COALESCE(MAX(position) + 1, 0) FROM playlist_items WHERE playlist_id = ?1",
        )?;

        for pl in &backup.playlists {
            let trimmed = pl.name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let pl_id: i64 = match find_pl.query_row([trimmed], |r| r.get(0)).optional()? {
                Some(id) => id,
                None => {
                    create_pl.execute([trimmed])?;
                    playlists_restored += 1;
                    tx.last_insert_rowid()
                }
            };
            let mut desired_counts = std::collections::HashMap::<i64, u32>::new();
            for track_ref in &pl.tracks {
                let track_id: Option<i64> = find_track
                    .query_row(params![track_ref.uri, track_ref.title, track_ref.artist, track_ref.album], |r| r.get(0))
                    .optional()?;
                if let Some(id) = track_id {
                    let desired = desired_counts.entry(id).or_default();
                    *desired += 1;
                    let existing: i64 = existing_item_count.query_row(params![pl_id, id], |r| r.get(0))?;
                    if existing < i64::from(*desired) {
                        add_item.execute(params![pl_id, id])?;
                        playlist_tracks_restored += 1;
                    }
                }
            }
        }

        let mut overridden_track_ids = std::collections::BTreeSet::new();
        {
            let mut upsert_override = tx.prepare_cached(
                "INSERT INTO track_metadata_overrides(track_id, field_key, value) VALUES (?1, ?2, ?3)
                 ON CONFLICT(track_id, field_key) DO UPDATE SET value = excluded.value",
            )?;
            for item in &backup.metadata_overrides {
                if !is_valid_override(&item.field_key, &item.value) {
                    continue;
                }
                let track_id: Option<i64> = find_track
                    .query_row(
                        params![item.track.uri, item.track.title, item.track.artist, item.track.album],
                        |r| r.get(0),
                    )
                    .optional()?;
                if let Some(id) = track_id {
                    upsert_override.execute(params![id, item.field_key, item.value.trim()])?;
                    overridden_track_ids.insert(id);
                }
            }
        }

        if !overridden_track_ids.is_empty() {
            let mut read_track = tx.prepare_cached(
                "SELECT title, artist, album, genre, track_number, disc_number, year FROM tracks WHERE id = ?1",
            )?;
            let mut update_track = tx.prepare_cached(
                "UPDATE tracks SET title = ?1, artist = ?2, album = ?3, genre = ?4,
                 track_number = ?5, disc_number = ?6, year = ?7, search_text = ?8 WHERE id = ?9",
            )?;
            for id in overridden_track_ids {
                let (mut title, mut artist, mut album, mut genre, mut track_number, mut disc_number, mut year): (
                    String,
                    Option<String>,
                    Option<String>,
                    Option<String>,
                    Option<i64>,
                    Option<i64>,
                    Option<i64>,
                ) = read_track.query_row([id], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ))
                })?;
                apply_track_overrides(
                    &tx,
                    id,
                    &mut title,
                    &mut artist,
                    &mut album,
                    &mut genre,
                    &mut track_number,
                    &mut disc_number,
                    &mut year,
                )?;
                let normalized = search_key(
                    &title,
                    artist.as_deref(),
                    album.as_deref(),
                    genre.as_deref(),
                );
                update_track.execute(params![
                    title,
                    artist,
                    album,
                    genre,
                    track_number,
                    disc_number,
                    year,
                    normalized,
                    id
                ])?;
            }
        }

        drop(find_track);
        drop(add_fav);
        drop(find_pl);
        drop(create_pl);
        drop(existing_item_count);
        drop(add_item);
        tx.commit()?;

        Ok(ImportSummary {
            favorites_restored,
            playlists_restored,
            playlist_tracks_restored,
        })
    }

    pub fn clear_playback_history(&mut self) -> rusqlite::Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM listening_sessions", [])?;
        tx.execute("DELETE FROM play_history", [])?;
        tx.commit()?;
        Ok(())
    }

    pub fn rebuild_library_index(&mut self) -> rusqlite::Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM mediastore_scan_state", [])?;
        tx.execute("UPDATE tracks SET available = 0", [])?;
        tx.commit()?;
        Ok(())
    }

    pub fn record_listening_session(
        &mut self,
        session_id: &str,
        track_id: i64,
        started_at: i64,
        duration_ms: i64,
        completed: bool,
        skipped: bool,
        local_hour: i64,
        source_context: Option<&str>,
    ) -> rusqlite::Result<()> {
        if session_id.trim().is_empty()
            || session_id.len() > 96
            || track_id <= 0
            || started_at < 0
            || duration_ms < 0
            || !(0..=23).contains(&local_hour)
        {
            return Err(rusqlite::Error::InvalidParameterName(
                "Invalid listening session values".into(),
            ));
        }
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        upsert_listening_session(
            &tx,
            session_id,
            track_id,
            started_at,
            duration_ms,
            completed,
            skipped,
            local_hour,
            source_context,
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn record_native_listening_sessions(
        &mut self,
        events: &[NativePlaybackSessionEvent],
    ) -> rusqlite::Result<u32> {
        if events.is_empty() {
            return Ok(0);
        }
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut processed = 0u32;
        let mut find_by_id = tx.prepare_cached(
            "SELECT id FROM tracks WHERE id = ?1 AND available = 1",
        )?;
        let mut find_by_uri = tx.prepare_cached(
            "SELECT id FROM tracks WHERE uri = ?1 AND available = 1 ORDER BY id LIMIT 1",
        )?;
        for event in events {
            if event.id.trim().is_empty()
                || event.id.len() > 96
                || event.uri.len() > 4096
                || !event.uri.starts_with("content://")
                || event.started_at < 0
                || event.duration_ms < 0
                || !(0..=23).contains(&event.local_hour)
            {
                continue;
            }
            let resolved_id = match event.track_id.filter(|&tid| tid > 0) {
                Some(tid) => find_by_id.query_row([tid], |r| r.get::<_, i64>(0)).optional()?,
                None => None,
            };
            let track_id = match resolved_id {
                Some(id) => Some(id),
                None => find_by_uri
                    .query_row([&event.uri], |r| r.get::<_, i64>(0))
                    .optional()?,
            };
            let Some(track_id) = track_id else {
                continue;
            };
            processed += upsert_listening_session(
                &tx,
                &event.id,
                track_id,
                event.started_at,
                event.duration_ms,
                event.completed,
                event.skipped,
                event.local_hour,
                None,
            )?;
        }
        drop(find_by_id);
        drop(find_by_uri);
        tx.commit()?;
        Ok(processed)
    }

    pub fn user_preference(&self, key: &str) -> rusqlite::Result<Option<String>> {
        self.connection.query_row(
            "SELECT value FROM user_preferences WHERE key = ?1",
            [key],
            |row| row.get(0),
        ).optional()
    }

    pub fn set_user_preference(&self, key: &str, value: &str) -> rusqlite::Result<()> {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
        self.connection.execute(
            "INSERT OR REPLACE INTO user_preferences(key, value, updated_at) VALUES (?1, ?2, ?3)",
            params![key, value, now],
        )?;
        Ok(())
    }

    #[cfg(test)]
    fn track_id(&self, source: &str, uri: &str) -> rusqlite::Result<Option<i64>> {
        self.connection
            .query_row(
                "SELECT tracks.id FROM tracks
             JOIN track_sources ON track_sources.track_id = tracks.id
             JOIN sources ON sources.id = track_sources.source_id
             WHERE sources.uri = ?1 AND tracks.uri = ?2",
                params![source, uri],
                |row| row.get(0),
            )
            .optional()
    }
    #[cfg(test)]
    fn track_uri_id(&self, uri: &str) -> rusqlite::Result<Option<i64>> {
        self.connection
            .query_row("SELECT id FROM tracks WHERE uri = ?1", [uri], |row| {
                row.get(0)
            })
            .optional()
    }
}

fn row_to_scanned_track(row: &rusqlite::Row<'_>) -> rusqlite::Result<(i64, ScannedTrack)> {
    let id: i64 = row.get(0)?;
    Ok((
        id,
        ScannedTrack {
            id: Some(id),
            uri: row.get(1)?,
            title: row.get(2)?,
            artist: row.get(3)?,
            album: row.get(4)?,
            genre: row.get(5)?,
            track_number: row.get(6)?,
            disc_number: row.get(7)?,
            year: row.get(8)?,
            duration_ms: row.get(9)?,
        },
    ))
}

#[allow(clippy::too_many_arguments)]
fn upsert_listening_session(
    tx: &rusqlite::Transaction<'_>,
    session_id: &str,
    track_id: i64,
    started_at: i64,
    duration_ms: i64,
    completed: bool,
    skipped: bool,
    local_hour: i64,
    source_context: Option<&str>,
) -> rusqlite::Result<u32> {
    let existing_id: Option<i64> = tx
        .prepare_cached(
            "SELECT id FROM listening_sessions WHERE session_id = ?1 ORDER BY id DESC LIMIT 1",
        )?
        .query_row([session_id], |row| row.get(0))
        .optional()?;
    if let Some(id) = existing_id {
        tx.prepare_cached(
            "UPDATE listening_sessions SET track_id = ?1, started_at = ?2, duration_ms = MAX(duration_ms, ?3),
               completed = MAX(completed, ?4), skipped = MAX(skipped, ?5), local_hour = ?6,
               source_context = COALESCE(?7, source_context) WHERE id = ?8",
        )?
        .execute(params![
            track_id,
            started_at,
            duration_ms,
            completed as i64,
            skipped as i64,
            local_hour,
            source_context,
            id
        ])?;
    } else {
        tx.prepare_cached(
            "INSERT INTO listening_sessions(session_id, track_id, started_at, duration_ms, completed, skipped, local_hour, source_context)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?
        .execute(params![
            session_id,
            track_id,
            started_at,
            duration_ms,
            completed as i64,
            skipped as i64,
            local_hour,
            source_context
        ])?;
    }
    Ok(tx.changes() as u32)
}

fn is_valid_override(field_key: &str, value: &str) -> bool {
    let trimmed = value.trim();
    match field_key {
        "title" => !trimmed.is_empty() && trimmed.chars().count() <= 300,
        "artist" | "album" => trimmed.chars().count() <= 300,
        "genre" => trimmed.chars().count() <= 120,
        "track_number" | "disc_number" => {
            trimmed.is_empty() || trimmed.parse::<i64>().is_ok_and(|n| (1..=9999).contains(&n))
        }
        "year" => {
            trimmed.is_empty() || trimmed.parse::<i64>().is_ok_and(|y| (1000..=9999).contains(&y))
        }
        _ => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_track_overrides(
    tx: &rusqlite::Transaction<'_>,
    track_id: i64,
    title: &mut String,
    artist: &mut Option<String>,
    album: &mut Option<String>,
    genre: &mut Option<String>,
    track_number: &mut Option<i64>,
    disc_number: &mut Option<i64>,
    year: &mut Option<i64>,
) -> rusqlite::Result<()> {
    let overrides = {
        let mut statement = tx.prepare_cached(
            "SELECT field_key, value FROM track_metadata_overrides WHERE track_id = ?1",
        )?;
        let rows = statement
            .query_map([track_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows
    };
    for (field, value) in overrides {
        match field.as_str() {
            "title" if !value.trim().is_empty() => *title = value,
            "artist" => *artist = (!value.trim().is_empty()).then_some(value),
            "album" => *album = (!value.trim().is_empty()).then_some(value),
            "genre" => *genre = (!value.trim().is_empty()).then_some(value),
            "track_number" => *track_number = value.parse::<i64>().ok(),
            "disc_number" => *disc_number = value.parse::<i64>().ok(),
            "year" => *year = value.parse::<i64>().ok(),
            _ => {}
        }
    }
    Ok(())
}

fn upsert_track_for_source(
    tx: &rusqlite::Transaction<'_>,
    source_id: i64,
    track: &ScannedTrack,
) -> rusqlite::Result<()> {
    let normalized = search_key(
        &track.title,
        track.artist.as_deref(),
        track.album.as_deref(),
        track.genre.as_deref(),
    );
    let existing_id: Option<i64> = tx
        .query_row(
            "SELECT id FROM tracks WHERE uri = ?1 ORDER BY id LIMIT 1",
            [&track.uri],
            |row| row.get(0),
        )
        .optional()?;
    let track_id = if let Some(id) = existing_id {
        let mut effective = track.clone();
        apply_track_overrides(
            tx,
            id,
            &mut effective.title,
            &mut effective.artist,
            &mut effective.album,
            &mut effective.genre,
            &mut effective.track_number,
            &mut effective.disc_number,
            &mut effective.year,
        )?;
        let normalized = search_key(&effective.title, effective.artist.as_deref(), effective.album.as_deref(), effective.genre.as_deref());
        tx.execute(
            "UPDATE tracks SET title = ?1, artist = ?2, album = ?3, genre = ?4, track_number = ?5, disc_number = ?6, year = ?7, duration_ms = ?8,
             available = 1, search_text = ?9 WHERE id = ?10",
            params![
                effective.title,
                effective.artist,
                effective.album,
                effective.genre,
                effective.track_number,
                effective.disc_number,
                effective.year,
                track.duration_ms,
                normalized,
                id
            ],
        )?;
        id
    } else {
        tx.execute(
            "INSERT INTO tracks(source_id, uri, title, artist, album, genre, track_number, disc_number, year, duration_ms, available, search_text)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, ?11)",
            params![
                source_id,
                track.uri,
                track.title,
                track.artist,
                track.album,
                track.genre,
                track.track_number,
                track.disc_number,
                track.year,
                track.duration_ms,
                normalized
            ],
        )?;
        tx.last_insert_rowid()
    };
    // MediaStore's incremental scan only returns changed/new tracks. Drop the old PCM envelope
    // whenever a provider refreshes this item so a replaced file cannot keep stale waveform data.
    tx.execute("DELETE FROM waveform_cache WHERE track_id = ?1", [track_id])?;
    tx.execute(
        "INSERT OR IGNORE INTO track_sources(track_id, source_id) VALUES (?1, ?2)",
        params![track_id, source_id],
    )?;
    Ok(())
}

fn reconcile_source(
    tx: &rusqlite::Transaction<'_>,
    source_id: i64,
    present_uris: &std::collections::HashSet<&str>,
) -> rusqlite::Result<()> {
    let associations = {
        let mut statement = tx.prepare(
            "SELECT ts.track_id, t.uri FROM track_sources ts
             JOIN tracks t ON t.id = ts.track_id WHERE ts.source_id = ?1",
        )?;
        let rows = statement
            .query_map([source_id], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows
    };
    for (track_id, uri) in associations {
        if !present_uris.contains(uri.as_str()) {
            tx.execute(
                "DELETE FROM track_sources WHERE track_id = ?1 AND source_id = ?2",
                params![track_id, source_id],
            )?;
            let has_source: bool = tx.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM track_sources ts
                    JOIN sources s ON s.id = ts.source_id
                    WHERE ts.track_id = ?1 AND s.active = 1
                )",
                [track_id],
                |row| row.get(0),
            )?;
            tx.execute(
                "UPDATE tracks SET available = ?1 WHERE id = ?2",
                params![has_source, track_id],
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn db() -> LibraryDb {
        LibraryDb::from_connection(Connection::open_in_memory().unwrap()).unwrap()
    }
    fn track(uri: &str, title: &str) -> ScannedTrack {
        ScannedTrack {
            id: None,
            uri: uri.into(),
            title: title.into(),
            artist: None,
            album: None,
            genre: None,
            track_number: None,
            disc_number: None,
            year: None,
            duration_ms: Some(1000),
        }
    }
    #[test]
    fn rescan_preserves_identity_favorites_and_missing_tracks() {
        let mut db = db();
        db.replace_scan(
            "source:a",
            "A",
            &[track("content:a", "Same"), track("content:b", "Same")],
        )
        .unwrap();
        let a = db.track_id("source:a", "content:a").unwrap().unwrap();
        let b = db.track_id("source:a", "content:b").unwrap().unwrap();
        assert_ne!(a, b);
        db.connection
            .execute("INSERT INTO favorites VALUES (?1, 123)", [a])
            .unwrap();
        db.replace_scan("source:a", "A", &[track("content:b", "Renamed")])
            .unwrap();
        assert_eq!(db.available_count().unwrap(), 1);
        assert_eq!(db.track_id("source:a", "content:a").unwrap(), None);
        assert_eq!(db.track_uri_id("content:a").unwrap(), Some(a));
        assert_eq!(
            db.connection
                .query_row(
                    "SELECT COUNT(*) FROM favorites WHERE track_id = ?1",
                    [a],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            1
        );
        db.replace_scan("source:a", "A", &[track("content:a", "Returned")])
            .unwrap();
        assert_eq!(db.track_id("source:a", "content:a").unwrap(), Some(a));
    }
    #[test]
    fn identical_provider_uri_is_coalesced_across_sources() {
        let mut db = db();
        db.merge_scan(
            "device",
            "Device music",
            &[track("content:song", "Original")],
        )
        .unwrap();
        let id = db.track_id("device", "content:song").unwrap().unwrap();
        db.set_favorite(id, true).unwrap();

        db.merge_scan(
            "folder:music",
            "Music folder",
            &[track("content:song", "Updated")],
        )
        .unwrap();

        assert_eq!(db.available_count().unwrap(), 1);
        assert_eq!(db.track_id("device", "content:song").unwrap(), Some(id));
        assert_eq!(
            db.track_id("folder:music", "content:song").unwrap(),
            Some(id)
        );
        assert_eq!(
            db.connection
                .query_row(
                    "SELECT COUNT(*) FROM track_sources WHERE track_id = ?1",
                    [id],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            2
        );
        let song = db.list_tracks(10, 0, false).unwrap().remove(0);
        assert_eq!(song.id, id);
        assert_eq!(song.title, "Updated");
        assert!(song.favorite);
    }
    #[test]
    fn failed_scan_rolls_back_without_marking_tracks_missing() {
        let mut db = db();
        db.replace_scan("source:a", "A", &[track("content:a", "Original")])
            .unwrap();
        let mut invalid = track("content:b", "Invalid");
        invalid.duration_ms = Some(-1);
        assert!(db
            .replace_scan(
                "source:a",
                "Changed",
                &[track("content:c", "Valid"), invalid]
            )
            .is_err());
        assert_eq!(db.available_count().unwrap(), 1);
        assert_eq!(db.track_id("source:a", "content:c").unwrap(), None);
        assert_eq!(
            db.connection
                .query_row(
                    "SELECT display_name FROM sources WHERE uri = 'source:a'",
                    [],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
            "A"
        );
    }
    #[test]
    fn source_reconciliation_only_changes_tracks_owned_by_that_source() {
        let mut db = db();
        db.replace_scan("source:a", "A", &[track("same-uri", "A")])
            .unwrap();
        db.replace_scan("source:b", "B", &[track("other-uri", "B")])
            .unwrap();
        db.replace_scan("source:a", "A", &[]).unwrap();
        assert_eq!(db.available_count().unwrap(), 1);
        assert!(db.track_id("source:a", "same-uri").unwrap().is_none());
        assert!(db.track_uri_id("same-uri").unwrap().is_some());
        assert!(db.track_id("source:b", "other-uri").unwrap().is_some());
        assert!(db
            .track_for_playback(db.track_uri_id("same-uri").unwrap().unwrap())
            .unwrap()
            .is_none());
    }

    #[test]
    fn removing_folder_source_preserves_data_and_shared_track_availability() {
        let mut db = db();
        let shared = track("content://provider/shared", "Shared");
        let only_in_a = track("content://provider/only-a", "Only in A");
        let folder_a = "content://provider/tree/root-a";
        let folder_b = "content://provider/tree/root-b";
        db.merge_scan(folder_a, "Folder A", &[shared.clone(), only_in_a.clone()])
            .unwrap();
        db.merge_scan(folder_b, "Folder B", &[shared]).unwrap();

        let shared_id = db
            .track_uri_id("content://provider/shared")
            .unwrap()
            .unwrap();
        let only_id = db
            .track_uri_id("content://provider/only-a")
            .unwrap()
            .unwrap();
        let source_a_id: i64 = db
            .connection
            .query_row("SELECT id FROM sources WHERE uri = ?1", [folder_a], |row| row.get(0))
            .unwrap();
        db.set_favorite(only_id, true).unwrap();
        db.record_playback_events(&[PlaybackEvent {
            id: "removed-folder-play".into(),
            uri: "content://provider/only-a".into(),
            played_at: 100,
        }])
        .unwrap();
        db.record_listening_session("removed-folder-session", only_id, 100, 10_000, false, true, 12, Some("library"))
            .unwrap();
        let playlist_id = db.create_playlist("Saved mix").unwrap();
        db.append_playlist_track(playlist_id, only_id).unwrap();

        assert_eq!(db.remove_folder_source(source_a_id).unwrap().as_deref(), Some(folder_a));
        assert_eq!(db.remove_folder_source(source_a_id).unwrap(), None);

        assert_eq!(db.folder_sources().unwrap().len(), 1);
        assert_eq!(db.folder_sources().unwrap()[0].display_name, "Folder B");
        assert_eq!(db.folder_sources().unwrap()[0].track_count, 1);
        assert_eq!(
            db.active_folder_source_uris().unwrap(),
            vec![folder_b.to_owned()]
        );
        let inactive_sources = db.inactive_folder_source_tracks().unwrap();
        assert_eq!(inactive_sources.len(), 1);
        assert_eq!(inactive_sources[0].source_uri, folder_a);
        assert!(inactive_sources[0].mapping_complete);
        assert_eq!(inactive_sources[0].track_uris.len(), 2);
        let only_details = db.track_details(only_id).unwrap().unwrap();
        assert!(!only_details.available);
        assert_eq!(only_details.source_name, None);
        let shared_details = db.track_details(shared_id).unwrap().unwrap();
        assert!(shared_details.available);
        assert_eq!(shared_details.source_name.as_deref(), Some("Folder B"));
        assert!(db.track_for_playback(only_id).unwrap().is_none());
        assert_eq!(db.track_uri_id("content://provider/only-a").unwrap(), Some(only_id));
        assert_eq!(db.track_id(folder_b, "content://provider/shared").unwrap(), Some(shared_id));

        let favorites: i64 = db.connection.query_row("SELECT COUNT(*) FROM favorites", [], |row| row.get(0)).unwrap();
        let history: i64 = db.connection.query_row("SELECT COUNT(*) FROM play_history", [], |row| row.get(0)).unwrap();
        let sessions: i64 = db.connection.query_row("SELECT COUNT(*) FROM listening_sessions", [], |row| row.get(0)).unwrap();
        let playlist_items: i64 = db.connection.query_row("SELECT COUNT(*) FROM playlist_items WHERE playlist_id = ?1", [playlist_id], |row| row.get(0)).unwrap();
        assert_eq!((favorites, history, sessions, playlist_items), (1, 1, 1, 1));

        db.merge_scan(folder_a, "Folder A", &[only_in_a]).unwrap();
        assert_eq!(db.folder_sources().unwrap().len(), 2);
        assert!(db.track_details(only_id).unwrap().unwrap().available);
    }

    #[test]
    fn inactive_folder_track_map_marks_truncated_sources_incomplete() {
        let mut db = db();
        let source_uri = "content://provider/tree/large-folder";
        let tracks = (0..10_001)
            .map(|index| track(&format!("content://provider/audio/{index}"), "Track"))
            .collect::<Vec<_>>();
        db.merge_scan(source_uri, "Large folder", &tracks).unwrap();
        let source_id: i64 = db
            .connection
            .query_row(
                "SELECT id FROM sources WHERE uri = ?1",
                [source_uri],
                |row| row.get(0),
            )
            .unwrap();
        db.remove_folder_source(source_id).unwrap();

        let inactive = db.inactive_folder_source_tracks().unwrap();
        assert_eq!(inactive.len(), 1);
        assert!(!inactive[0].mapping_complete);
        assert!(inactive[0].track_uris.is_empty());
    }
    #[test]
    fn merge_keeps_missing_entries_and_lists_pages_in_stable_order() {
        let mut db = db();
        db.merge_scan(
            "mediastore:external",
            "Music",
            &[track("content:b", "Beta"), track("content:a", "Alpha")],
        )
        .unwrap();
        let id = db
            .track_id("mediastore:external", "content:b")
            .unwrap()
            .unwrap();
        db.merge_scan(
            "mediastore:external",
            "Music",
            &[track("content:a", "Alpha")],
        )
        .unwrap();
        assert_eq!(db.available_count().unwrap(), 2);
        assert_eq!(db.list_tracks(1, 0, false).unwrap()[0].title, "Alpha");
        assert_eq!(db.list_tracks(1, 1, false).unwrap()[0].id, id);
        assert_eq!(db.track_for_playback(id).unwrap().unwrap().uri, "content:b");
        assert!(db.track_for_playback(-1).unwrap().is_none());
    }

    #[test]
    fn playback_queue_preserves_source_order_and_duplicate_tracks() {
        let mut db = db();
        db.merge_scan(
            "source",
            "Music",
            &[
                track("content:a", "Alpha"),
                track("content:b", "Beta"),
                track("content:c", "Gamma"),
            ],
        )
        .unwrap();
        let a = db.track_id("source", "content:a").unwrap().unwrap();
        let b = db.track_id("source", "content:b").unwrap().unwrap();

        let queue = db.playback_queue_for_ids(&[b, a, b]).unwrap().unwrap();
        assert_eq!(
            queue
                .iter()
                .map(|item| item.title.as_str())
                .collect::<Vec<_>>(),
            ["Beta", "Alpha", "Beta"]
        );
        assert!(db.playback_queue_for_ids(&[a, i64::MAX]).unwrap().is_none());
    }

    #[test]
    fn search_playback_queue_includes_all_matches_and_selected_track_position() {
        let mut db = db();
        let mut first = track("content:first", "First");
        first.artist = Some("The Artist".into());
        let mut second = track("content:second", "Second");
        second.artist = Some("The Artist".into());
        let other = track("content:other", "Other");
        db.merge_scan("source", "Music", &[first, second, other])
            .unwrap();
        let second_id = db.track_id("source", "content:second").unwrap().unwrap();

        let (queue, start_index) = db
            .search_playback_queue("The Artist", second_id)
            .unwrap()
            .unwrap();
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0].title, "First");
        assert_eq!(queue[1].title, "Second");
        assert_eq!(start_index, 1);
    }

    #[test]
    fn mediastore_scans_reconcile_each_volume_and_keep_other_source_access() {
        let mut db = db();
        let folder_track = track("content:b", "B");
        let first = MediaStoreVolumeScan {
            volume_name: "external_primary".into(),
            display_name: "Device music".into(),
            version: "v1".into(),
            generation: 10,
            tracks: vec![
                track("content:a", "A"),
                folder_track.clone(),
                track("content:c", "C"),
            ],
            present_uris: vec!["content:a".into(), "content:b".into(), "content:c".into()],
        };
        assert_eq!(db.apply_media_store_scans(&[first]).unwrap(), 3);
        let a_id = db
            .track_id("mediastore:external_primary", "content:a")
            .unwrap()
            .unwrap();
        let b_id = db
            .track_id("mediastore:external_primary", "content:b")
            .unwrap()
            .unwrap();
        let c_id = db
            .track_id("mediastore:external_primary", "content:c")
            .unwrap()
            .unwrap();
        db.merge_scan("folder:music", "Music folder", &[folder_track.clone()])
            .unwrap();

        let incremental = MediaStoreVolumeScan {
            volume_name: "external_primary".into(),
            display_name: "Device music".into(),
            version: "v1".into(),
            generation: 14,
            tracks: vec![track("content:a", "A renamed")],
            present_uris: vec!["content:a".into(), "content:b".into(), "content:c".into()],
        };
        assert_eq!(db.apply_media_store_scans(&[incremental]).unwrap(), 3);
        assert_eq!(
            db.track_id("mediastore:external_primary", "content:a")
                .unwrap(),
            Some(a_id)
        );
        assert_eq!(
            db.track_id("mediastore:external_primary", "content:b")
                .unwrap(),
            Some(b_id)
        );
        assert_eq!(
            db.track_id("mediastore:external_primary", "content:c")
                .unwrap(),
            Some(c_id)
        );
        assert_eq!(
            db.list_tracks(10, 0, false)
                .unwrap()
                .iter()
                .find(|song| song.id == a_id)
                .unwrap()
                .title,
            "A renamed"
        );

        let reconciled = MediaStoreVolumeScan {
            volume_name: "external_primary".into(),
            display_name: "Device music".into(),
            version: "v1".into(),
            generation: 18,
            tracks: vec![],
            present_uris: vec!["content:a".into()],
        };
        assert_eq!(db.apply_media_store_scans(&[reconciled]).unwrap(), 1);
        assert_eq!(db.available_count().unwrap(), 2);
        assert!(db.track_for_playback(c_id).unwrap().is_none());
        assert!(db.track_for_playback(b_id).unwrap().is_some());
        let states = db.media_store_scan_states().unwrap();
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].generation, 18);
    }
    #[test]
    fn failed_multi_volume_scan_rolls_back_rows_and_all_cursors() {
        let mut db = db();
        db.apply_media_store_scans(&[MediaStoreVolumeScan {
            volume_name: "external_primary".into(),
            display_name: "Device music".into(),
            version: "v1".into(),
            generation: 10,
            tracks: vec![track("content:a", "Original")],
            present_uris: vec!["content:a".into()],
        }])
        .unwrap();
        let a_id = db
            .track_id("mediastore:external_primary", "content:a")
            .unwrap()
            .unwrap();
        let mut invalid = track("content:bad", "Bad metadata");
        invalid.duration_ms = Some(-1);
        assert!(db
            .apply_media_store_scans(&[
                MediaStoreVolumeScan {
                    volume_name: "external_primary".into(),
                    display_name: "Device music".into(),
                    version: "v1".into(),
                    generation: 20,
                    tracks: vec![track("content:a", "Changed")],
                    present_uris: vec!["content:a".into()],
                },
                MediaStoreVolumeScan {
                    volume_name: "ABCD-1234".into(),
                    display_name: "External storage".into(),
                    version: "v2".into(),
                    generation: 5,
                    tracks: vec![invalid],
                    present_uris: vec!["content:bad".into()],
                },
            ])
            .is_err());
        let song = db.list_tracks(10, 0, false).unwrap().remove(0);
        assert_eq!(song.id, a_id);
        assert_eq!(song.title, "Original");
        let states = db.media_store_scan_states().unwrap();
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].generation, 10);
        assert_eq!(db.available_count().unwrap(), 1);
    }
    #[test]
    fn favorites_are_idempotent_and_survive_rescan() {
        let mut db = db();
        db.replace_scan(
            "source",
            "Music",
            &[track("content:a", "A"), track("content:b", "B")],
        )
        .unwrap();
        let id = db.track_id("source", "content:a").unwrap().unwrap();
        db.set_favorite(id, true).unwrap();
        db.set_favorite(id, true).unwrap();
        assert!(db.list_tracks(10, 0, false).unwrap()[0].favorite);
        assert_eq!(db.list_tracks(10, 0, true).unwrap().len(), 1);
        db.replace_scan("source", "Music", &[track("content:b", "B")])
            .unwrap();
        assert!(db.list_tracks(10, 0, true).unwrap().is_empty());
        db.replace_scan("source", "Music", &[track("content:a", "A")])
            .unwrap();
        assert_eq!(db.list_tracks(10, 0, true).unwrap()[0].id, id);
        db.set_favorite(id, false).unwrap();
        db.set_favorite(id, false).unwrap();
        assert!(db.list_tracks(10, 0, true).unwrap().is_empty());
        assert!(db.set_favorite(-1, true).is_err());
    }
    #[test]
    fn search_handles_unicode_accents_persian_variants_and_literal_punctuation() {
        let mut db = db();
        let mut cafe = track("content:1", "Café 100%_live");
        cafe.artist = Some("Björk".into());
        let mut persian = track("content:2", "مي‌روم");
        persian.artist = Some("كيوان".into());
        db.merge_scan("source", "Music", &[cafe, persian]).unwrap();
        assert_eq!(
            db.search_tracks("CAFE bjork", 50, 0).unwrap()[0].title,
            "Café 100%_live"
        );
        assert_eq!(
            db.search_tracks("میروم کیوان", 50, 0).unwrap()[0].title,
            "مي‌روم"
        );
        assert_eq!(db.search_tracks("%_", 50, 0).unwrap().len(), 1);
        assert!(db.search_tracks("unrelated", 50, 0).unwrap().is_empty());
        assert!(db.search_tracks("   ", 50, 0).unwrap().is_empty());
        assert!(db.search_tracks("cafe", 50, 1).unwrap().is_empty());
        assert!(db.search_tracks(&"x".repeat(257), 50, 0).is_err());
        assert!(db.search_tracks("cafe", 0, 0).unwrap().is_empty());
        assert!(db.search_tracks("' OR 1=1 --", 50, 0).unwrap().is_empty());
        let id = db.track_id("source", "content:1").unwrap().unwrap();
        db.set_favorite(id, true).unwrap();
        assert!(db.search_tracks("cafe", 50, 0).unwrap()[0].favorite);
        db.replace_scan("source", "Music", &[track("content:2", "Other")])
            .unwrap();
        assert!(db.search_tracks("cafe", 50, 0).unwrap().is_empty());
    }
    #[test]
    fn combined_library_search_matches_existing_sections_and_skips_them_for_song_pages() {
        let mut db = db();
        let mut first = track("content:combined-1", "First song");
        first.artist = Some("Common Artist".into());
        first.album = Some("Common Album".into());
        first.genre = Some("Common Genre".into());
        let mut second = track("content:combined-2", "Second song");
        second.artist = Some("Common Artist".into());
        second.album = Some("Common Album".into());
        second.genre = Some("Common Genre".into());
        db.merge_scan("source", "Music", &[first, second]).unwrap();
        let first_id = db.track_id("source", "content:combined-1").unwrap().unwrap();
        let playlist_id = db.create_playlist("Common mix").unwrap();
        db.append_playlist_track(playlist_id, first_id).unwrap();

        let combined = db.search_library("Common", 0, true).unwrap();
        assert_eq!(combined.tracks.len(), 2);
        assert_eq!(combined.albums.len(), 1);
        assert_eq!(combined.artists.len(), 1);
        assert_eq!(combined.playlists.len(), 1);

        let song_page = db.search_library("Common", 1, false).unwrap();
        assert_eq!(song_page.tracks.len(), 1);
        assert!(song_page.albums.is_empty());
        assert!(song_page.artists.is_empty());
        assert!(song_page.playlists.is_empty());
    }
    #[test]
    fn data_survives_reopening_and_migration_is_idempotent() {
        let path = std::env::temp_dir().join(format!(
            "mote-library-test-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let mut db = LibraryDb::open(&path).unwrap();
            db.replace_scan("content:source", "Music", &[track("content:track", "Song")])
                .unwrap();
            let id = db
                .track_id("content:source", "content:track")
                .unwrap()
                .unwrap();
            db.set_favorite(id, true).unwrap();
        }
        {
            let db = LibraryDb::open(&path).unwrap();
            assert_eq!(db.available_count().unwrap(), 1);
            assert!(db.list_tracks(10, 0, true).unwrap()[0].favorite);
            assert!(db
                .track_id("content:source", "content:track")
                .unwrap()
                .is_some());
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn reopening_current_schema_does_not_require_a_write_lock() {
        let path = std::env::temp_dir().join(format!(
            "mote-lock-test-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut writer = LibraryDb::open(&path).unwrap();
        let tx = writer
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let reader = LibraryDb::open(&path).unwrap();
        assert_eq!(reader.available_count().unwrap(), 0);
        drop(reader);
        tx.rollback().unwrap();
        drop(writer);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn upgrades_existing_library_without_losing_favorites() {
        let mut db = db();
        db.merge_scan("source", "Music", &[track("content:a", "Café")])
            .unwrap();
        let id = db.track_id("source", "content:a").unwrap().unwrap();
        db.set_favorite(id, true).unwrap();
        db.connection
            .execute_batch("DROP INDEX tracks_available_genre; ALTER TABLE tracks DROP COLUMN year; ALTER TABLE tracks DROP COLUMN disc_number; ALTER TABLE tracks DROP COLUMN track_number; ALTER TABLE tracks DROP COLUMN genre; DROP TABLE play_history; DROP INDEX tracks_uri_lookup; DROP INDEX tracks_available_album; DROP INDEX tracks_available_artist; DROP INDEX track_sources_source; DROP TABLE track_sources; DROP TABLE mediastore_scan_state; DROP TABLE playlist_items; DROP TABLE playlists; ALTER TABLE tracks DROP COLUMN search_text; PRAGMA user_version = 1;")
            .unwrap();
        let upgraded = LibraryDb::from_connection(db.connection).unwrap();
        let results = upgraded.search_tracks("cafe", 50, 0).unwrap();
        assert_eq!(results[0].id, id);
        assert!(results[0].favorite);
    }
    #[test]
    fn sort_is_stable_and_missing_metadata_is_last() {
        let mut db = db();
        let mut b = track("b", "B");
        b.artist = Some("Zed".into());
        b.duration_ms = Some(10);
        let mut a = track("a", "A");
        a.artist = Some("Amy".into());
        a.duration_ms = Some(20);
        let mut missing = track("c", "C");
        missing.duration_ms = None;
        db.merge_scan("source", "Music", &[b, missing, a]).unwrap();
        let artists = db
            .list_tracks_sorted(10, 0, false, TrackSort::Artist)
            .unwrap();
        assert_eq!(
            artists.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(),
            ["A", "B", "C"]
        );
        let duration = db
            .list_tracks_sorted(1, 1, false, TrackSort::Duration)
            .unwrap();
        assert_eq!(duration[0].title, "A");
    }
    #[test]
    fn playlist_operations_preserve_tracks_and_allow_duplicate_items() {
        let mut db = db();
        db.merge_scan("source", "Music", &[track("content:a", "A")])
            .unwrap();
        let track_id = db.track_id("source", "content:a").unwrap().unwrap();
        let playlist_id = db.create_playlist("  My music  ").unwrap();
        assert!(db.create_playlist("   ").is_err());
        let first = db.append_playlist_track(playlist_id, track_id).unwrap();
        let second = db.append_playlist_track(playlist_id, track_id).unwrap();
        assert_ne!(first, second);
        assert!([first, second].contains(
            &db.random_available_playlist_item(playlist_id)
                .unwrap()
                .unwrap()
        ));
        assert_eq!(db.list_playlists().unwrap()[0].track_count, 2);
        assert_eq!(
            db.list_playlist_items(playlist_id, 1, 1).unwrap()[0].id,
            second
        );
        assert!(db
            .list_playlist_items(playlist_id, 100, 0)
            .unwrap()
            .len()
            <= 100);
        assert_eq!(
            db.list_playlist_items(playlist_id, 100, 0)
                .unwrap()
                .iter()
                .map(|item| item.id)
                .collect::<Vec<_>>(),
            [first, second]
        );
        db.remove_playlist_item(playlist_id, first).unwrap();
        db.rename_playlist(playlist_id, "New name").unwrap();
        assert_eq!(db.list_playlists().unwrap()[0].name, "New name");
        assert_eq!(db.list_playlists().unwrap()[0].track_count, 1);
        db.delete_playlist(playlist_id).unwrap();
        assert_eq!(db.available_count().unwrap(), 1);
        assert!(db.list_playlists().unwrap().is_empty());
        assert!(db.append_playlist_track(playlist_id, track_id).is_err());
        db.replace_scan("source", "Music", &[]).unwrap();
        assert!(db
            .random_available_playlist_item(playlist_id)
            .unwrap()
            .is_none());
    }
    #[test]
    fn playlist_item_pages_are_bounded_and_keep_position_order() {
        let mut db = db();
        db.merge_scan("source", "Music", &[track("content:a", "A")])
            .unwrap();
        let track_id = db.track_id("source", "content:a").unwrap().unwrap();
        let playlist_id = db.create_playlist("Paged").unwrap();
        let expected_ids = (0..205)
            .map(|_| db.append_playlist_track(playlist_id, track_id).unwrap())
            .collect::<Vec<_>>();

        let first = db.list_playlist_items(playlist_id, 1000, 0).unwrap();
        let second = db.list_playlist_items(playlist_id, 100, 100).unwrap();
        let last = db.list_playlist_items(playlist_id, 100, 200).unwrap();

        assert_eq!(first.len(), 100);
        assert_eq!(second.len(), 100);
        assert_eq!(last.len(), 5);
        assert_eq!(
            first.iter().map(|item| item.id).collect::<Vec<_>>(),
            expected_ids[..100]
        );
        assert_eq!(
            second.iter().map(|item| item.id).collect::<Vec<_>>(),
            expected_ids[100..200]
        );
        assert_eq!(
            last.iter().map(|item| item.id).collect::<Vec<_>>(),
            expected_ids[200..]
        );
    }
    #[test]
    fn playlist_reordering_handles_duplicates_edges_and_gaps() {
        let mut db = db();
        db.merge_scan(
            "source",
            "Music",
            &[track("content:a", "A"), track("content:b", "B")],
        )
        .unwrap();
        let a = db.track_id("source", "content:a").unwrap().unwrap();
        let b = db.track_id("source", "content:b").unwrap().unwrap();
        let list = db.create_playlist("List").unwrap();
        let first = db.append_playlist_track(list, a).unwrap();
        let middle = db.append_playlist_track(list, b).unwrap();
        let last = db.append_playlist_track(list, a).unwrap();
        db.remove_playlist_item(list, middle).unwrap();
        assert!(db.move_playlist_item(list, last, false).unwrap());
        assert_eq!(
            db.list_playlist_items(list, 100, 0)
                .unwrap()
                .iter()
                .map(|i| i.id)
                .collect::<Vec<_>>(),
            [last, first]
        );
        assert!(!db.move_playlist_item(list, last, false).unwrap());
        let (queue, unavailable, start) = db.playlist_queue(list, Some(first)).unwrap();
        assert_eq!(
            queue.iter().map(|t| t.uri.as_str()).collect::<Vec<_>>(),
            ["content:a", "content:a"]
        );
        assert_eq!(unavailable, 0);
        assert_eq!(start, Some(1));
        assert_eq!(db.playlist_queue(list, Some(last)).unwrap().2, Some(0));
        assert_eq!(db.playlist_queue(list, Some(middle)).unwrap().2, None);
        assert!(db.move_playlist_item(list, last, true).unwrap());
        assert_eq!(
            db.list_playlist_items(list, 100, 0)
                .unwrap()
                .iter()
                .map(|i| i.id)
                .collect::<Vec<_>>(),
            [first, last]
        );
        assert!(db.move_playlist_item(list, middle, true).is_err());
        db.replace_scan("source", "Music", &[track("content:b", "B")])
            .unwrap();
        let (queue, unavailable, start) = db.playlist_queue(list, Some(first)).unwrap();
        assert!(queue.is_empty());
        assert_eq!(unavailable, 2);
        assert_eq!(start, None);
    }
    #[test]
    fn album_and_artist_collections_are_grouped_ordered_and_play_from_selection() {
        let mut db = db();
        let mut first = track("content:first", "01 First");
        first.artist = Some("Artist".into());
        first.album = Some("Album A".into());
        let mut second = track("content:second", "02 Second");
        second.artist = Some("Artist".into());
        second.album = Some("Album A".into());
        let mut other_album = track("content:third", "01 Third");
        other_album.artist = Some("Artist".into());
        other_album.album = Some("Album B".into());
        let mut same_title_other_artist = track("content:fourth", "01 Different Artist");
        same_title_other_artist.artist = Some("Other Artist".into());
        same_title_other_artist.album = Some("Album A".into());
        let mut missing = track("content:missing", "Unknown metadata");
        db.merge_scan(
            "source",
            "Music",
            &[first, second, other_album, same_title_other_artist, missing.clone()],
        )
        .unwrap();

        let albums = db.list_albums(20, 0).unwrap();
        assert_eq!(albums.len(), 3);
        assert_eq!(albums[0].title, "Album A");
        assert_eq!(albums[0].artist.as_deref(), Some("Artist"));
        assert_eq!(albums[0].track_count, 2);
        assert_eq!(albums[1].title, "Album A");
        assert_eq!(albums[1].artist.as_deref(), Some("Other Artist"));
        assert_eq!(albums[1].track_count, 1);
        assert_eq!(db.list_artists(20, 0).unwrap()[0].album_count, 2);
        assert_eq!(db.list_artists(20, 0).unwrap()[0].track_count, 3);
        let matching_albums = db.search_albums("album a", 12).unwrap();
        let same_title_results = matching_albums
            .iter()
            .filter(|album| album.title == "Album A")
            .collect::<Vec<_>>();
        assert_eq!(same_title_results.len(), 2);
        assert!(same_title_results.iter().any(|album| album.artist.as_deref() == Some("Artist")));
        assert!(same_title_results.iter().any(|album| album.artist.as_deref() == Some("Other Artist")));
        assert_eq!(db.search_artists("second", 12).unwrap()[0].name, "Artist");

        let second_id = db.track_id("source", "content:second").unwrap().unwrap();
        let (queue, start) = db.album_queue("album a", Some("artist"), second_id).unwrap().unwrap();
        assert_eq!(start, 1);
        assert_eq!(queue.len(), 2);
        let other_id = db.track_id("source", "content:fourth").unwrap().unwrap();
        let (other_queue, other_start) = db.album_queue("Album A", Some("Other Artist"), other_id).unwrap().unwrap();
        assert_eq!(other_start, 0);
        assert_eq!(other_queue.len(), 1);
        assert_eq!(other_queue[0].title, "01 Different Artist");
        assert!(db.album_queue("Album A", Some("Artist"), other_id).unwrap().is_none());
        let third_id = db.track_id("source", "content:third").unwrap().unwrap();
        let (queue, start) = db.artist_queue("artist", third_id).unwrap().unwrap();
        assert_eq!(queue.len(), 3);
        assert_eq!(start, 2);
        assert!(db.album_queue("Album A", Some("Artist"), third_id).unwrap().is_none());

        missing.album = Some("Album C".into());
        db.merge_scan("source", "Music", &[missing]).unwrap();
        assert_eq!(db.list_albums(20, 0).unwrap().len(), 4);
        assert_eq!(db.album_tracks("Album C", None, 10, 0).unwrap().len(), 1);
    }
    #[test]
    fn playback_history_is_idempotent_and_orders_recent_and_most_played() {
        let mut db = db();
        db.merge_scan(
            "source",
            "Music",
            &[
                track("content://music/a", "A song"),
                track("content://music/b", "B song"),
            ],
        )
        .unwrap();
        let events = [
            PlaybackEvent {
                id: "event-a1".into(),
                uri: "content://music/a".into(),
                played_at: 10,
            },
            PlaybackEvent {
                id: "event-b1".into(),
                uri: "content://music/b".into(),
                played_at: 20,
            },
            PlaybackEvent {
                id: "event-a2".into(),
                uri: "content://music/a".into(),
                played_at: 30,
            },
        ];
        assert_eq!(db.record_playback_events(&events).unwrap(), 3);
        assert_eq!(db.record_playback_events(&events[..1]).unwrap(), 0);
        assert_eq!(
            db.recently_played_tracks(10, 0)
                .unwrap()
                .iter()
                .map(|song| song.title.as_str())
                .collect::<Vec<_>>(),
            ["A song", "B song"]
        );
    }
    #[test]
    fn upgrades_version_five_with_play_history_and_volume_tables() {
        let db = db();
        db.connection
            .execute_batch(
                "DROP INDEX tracks_available_genre;
                 ALTER TABLE tracks DROP COLUMN year;
                 ALTER TABLE tracks DROP COLUMN disc_number;
                 ALTER TABLE tracks DROP COLUMN track_number;
                 ALTER TABLE tracks DROP COLUMN genre;
                 DROP INDEX play_history_recent;
                 DROP INDEX play_history_track_recent;
                 DROP TABLE play_history;
                 DROP INDEX track_sources_source;
                 DROP TABLE track_sources;
                 DROP TABLE mediastore_scan_state;
                 PRAGMA user_version = 5;",
            )
            .unwrap();
        let upgraded = LibraryDb::from_connection(db.connection).unwrap();
        let version: i64 = upgraded
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        assert!(upgraded.recently_played_tracks(10, 0).unwrap().is_empty());
    }
    #[test]
    fn upgrades_version_six_and_seeds_existing_source_memberships() {
        let mut db = db();
        db.merge_scan("source", "Music", &[track("content:a", "A")])
            .unwrap();
        let id = db.track_id("source", "content:a").unwrap().unwrap();
        db.connection
            .execute_batch(
                "DROP INDEX tracks_available_genre;
             ALTER TABLE tracks DROP COLUMN year;
             ALTER TABLE tracks DROP COLUMN disc_number;
             ALTER TABLE tracks DROP COLUMN track_number;
             ALTER TABLE tracks DROP COLUMN genre;
             DROP INDEX track_sources_source;
             DROP TABLE track_sources;
             DROP TABLE mediastore_scan_state;
             PRAGMA user_version = 6;",
            )
            .unwrap();
        let upgraded = LibraryDb::from_connection(db.connection).unwrap();
        let count: i64 = upgraded
            .connection
            .query_row(
                "SELECT COUNT(*) FROM track_sources WHERE track_id = ?1",
                [id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);
        assert_eq!(upgraded.available_count().unwrap(), 1);
    }
    #[test]
    fn playlists_and_album_disc_track_ordering_work() {
        let mut db = db();
        let mut disc2_track1 = track("content:d2t1", "Later Song");
        disc2_track1.album = Some("Double Album".into());
        disc2_track1.artist = Some("Artist".into());
        disc2_track1.disc_number = Some(2);
        disc2_track1.track_number = Some(1);
        disc2_track1.year = Some(2024);

        let mut disc1_track2 = track("content:d1t2", "Second Song");
        disc1_track2.album = Some("Double Album".into());
        disc1_track2.artist = Some("Artist".into());
        disc1_track2.disc_number = Some(1);
        disc1_track2.track_number = Some(2);
        disc1_track2.year = Some(2024);

        let mut disc1_track1 = track("content:d1t1", "Opening Song");
        disc1_track1.album = Some("Double Album".into());
        disc1_track1.artist = Some("Artist".into());
        disc1_track1.disc_number = Some(1);
        disc1_track1.track_number = Some(1);
        disc1_track1.year = Some(2023);

        db.merge_scan(
            "source",
            "Music",
            &[disc2_track1, disc1_track2, disc1_track1],
        )
        .unwrap();

        let album_tracks = db.album_tracks("double album", Some("artist"), 10, 0).unwrap();
        assert_eq!(
            album_tracks
                .iter()
                .map(|t| t.title.as_str())
                .collect::<Vec<_>>(),
            ["Opening Song", "Second Song", "Later Song"]
        );
        let albums = db.list_albums(10, 0).unwrap();
        assert_eq!(albums[0].year, Some(2024));

        let playlist_id = db.create_playlist("Night Drive").unwrap();
        let d1t1_id = db.track_id("source", "content:d1t1").unwrap().unwrap();
        db.append_playlist_track(playlist_id, d1t1_id).unwrap();
        assert_eq!(db.search_playlists("night", 10).unwrap()[0].name, "Night Drive");
    }
    #[test]
    fn library_stats_and_recent_sort_work() {
        let mut db = db();
        let mut t1 = track("content://t1", "Alpha");
        t1.artist = Some("Artist 1".into());
        t1.album = Some("Album 1".into());
        t1.duration_ms = Some(180_000);

        let mut t2 = track("content://t2", "Beta");
        t2.artist = Some("Artist 2".into());
        t2.album = Some("Album 2".into());
        t2.duration_ms = Some(240_000);

        let mut t3 = track("content://t3", "Gamma");
        t3.artist = Some("Artist 1".into());
        t3.album = Some("Album 1".into());
        t3.duration_ms = Some(200_000);

        db.merge_scan("source", "Music", &[t1, t2, t3]).unwrap();

        let id1 = db.track_id("source", "content://t1").unwrap().unwrap();
        let id2 = db.track_id("source", "content://t2").unwrap().unwrap();
        let id3 = db.track_id("source", "content://t3").unwrap().unwrap();

        db.set_favorite(id2, true).unwrap();
        db.set_favorite(id3, true).unwrap();

        let playlist_id = db.create_playlist("Chill").unwrap();
        db.append_playlist_track(playlist_id, id1).unwrap();

        let stats = db.library_stats().unwrap();
        assert_eq!(stats.track_count, 3);
        assert_eq!(stats.album_count, 2);
        assert_eq!(stats.artist_count, 2);
        assert_eq!(stats.playlist_count, 1);
        assert_eq!(stats.favorite_count, 2);
        assert_eq!(stats.total_duration_ms, 620_000);

        let sorted_recent = db.list_tracks_sorted(10, 0, false, TrackSort::Recent).unwrap();
        assert_eq!(sorted_recent.len(), 3);
        assert_eq!(sorted_recent[0].title, "Gamma");
    }
    #[test]
    fn track_details_and_user_data_backup_work() {
        let mut source_db = db();
        let mut t1 = track("content:song1", "First Track");
        t1.artist = Some("Artist A".into());
        t1.album = Some("Album X".into());
        t1.genre = Some("Rock".into());
        t1.track_number = Some(1);
        t1.disc_number = Some(1);
        t1.year = Some(2022);
        t1.duration_ms = Some(210_000);

        let mut t2 = track("content:song2", "Second Track");
        t2.artist = Some("Artist B".into());
        t2.album = Some("Album Y".into());
        t2.duration_ms = Some(190_000);

        source_db.merge_scan("source_main", "Primary Storage", &[t1, t2]).unwrap();

        let id1 = source_db.track_id("source_main", "content:song1").unwrap().unwrap();
        let id2 = source_db.track_id("source_main", "content:song2").unwrap().unwrap();

        let details = source_db.track_details(id1).unwrap().unwrap();
        assert_eq!(details.title, "First Track");
        assert_eq!(details.artist.as_deref(), Some("Artist A"));
        assert_eq!(details.album.as_deref(), Some("Album X"));
        assert_eq!(details.genre.as_deref(), Some("Rock"));
        assert_eq!(details.track_number, Some(1));
        assert_eq!(details.disc_number, Some(1));
        assert_eq!(details.year, Some(2022));
        assert_eq!(details.duration_ms, Some(210_000));
        assert!(details.available);
        assert_eq!(details.source_name.as_deref(), Some("Primary Storage"));

        let by_uri = source_db.track_details_by_uri("content:song1").unwrap().unwrap();
        assert_eq!(by_uri.id, id1);
        assert_eq!(by_uri.title, "First Track");

        source_db.set_favorite(id1, true).unwrap();

        let pl_id = source_db.create_playlist("Workout").unwrap();
        source_db.append_playlist_track(pl_id, id1).unwrap();
        source_db.append_playlist_track(pl_id, id2).unwrap();

        let backup = source_db.export_user_data().unwrap();
        assert_eq!(backup.favorites.len(), 1);
        assert_eq!(backup.favorites[0].title, "First Track");
        assert_eq!(backup.playlists.len(), 1);
        assert_eq!(backup.playlists[0].name, "Workout");
        assert_eq!(backup.playlists[0].tracks.len(), 2);

        let json = serde_json::to_string(&backup).unwrap();
        let deserialized: UserDataBackup = serde_json::from_str(&json).unwrap();

        let mut fresh_db = db();
        let mut wrong_album_match = track("content:wrong_album/song1", "First Track");
        wrong_album_match.artist = Some("Artist A".into());
        wrong_album_match.album = Some("Album Z".into());
        let mut t1_moved = track("content:new_loc/song1", "First Track");
        t1_moved.artist = Some("Artist A".into());
        t1_moved.album = Some("Album X".into());
        let mut t2_moved = track("content:new_loc/song2", "Second Track");
        t2_moved.artist = Some("Artist B".into());
        t2_moved.album = Some("Album Y".into());
        fresh_db.merge_scan("new_source", "SD Card", &[wrong_album_match, t1_moved, t2_moved]).unwrap();

        let summary = fresh_db.import_user_data(&deserialized).unwrap();
        assert_eq!(summary.favorites_restored, 1);
        assert_eq!(summary.playlists_restored, 1);
        assert_eq!(summary.playlist_tracks_restored, 2);

        let new_id1 = fresh_db.track_id("new_source", "content:new_loc/song1").unwrap().unwrap();
        let wrong_id = fresh_db.track_id("new_source", "content:wrong_album/song1").unwrap().unwrap();
        let fav_tracks = fresh_db.list_tracks_sorted(10, 0, true, TrackSort::Title).unwrap();
        assert_eq!(fav_tracks.len(), 1);
        assert_eq!(fav_tracks[0].id, new_id1);
        assert_ne!(fav_tracks[0].id, wrong_id);

        let playlists = fresh_db.list_playlists().unwrap();
        assert_eq!(playlists.len(), 1);
        assert_eq!(playlists[0].name, "Workout");
        assert_eq!(playlists[0].track_count, 2);

        let repeated_summary = fresh_db.import_user_data(&deserialized).unwrap();
        assert_eq!(repeated_summary.favorites_restored, 0);
        assert_eq!(repeated_summary.playlists_restored, 0);
        assert_eq!(repeated_summary.playlist_tracks_restored, 0);
        assert_eq!(fresh_db.list_playlists().unwrap()[0].track_count, 2);
    }
    #[test]
    fn clear_playback_history_and_rebuild_index_work() {
        let mut db = db();
        let t1 = track("content://history1", "History Track");
        db.merge_scan("source_main", "Storage", &[t1]).unwrap();
        db.record_playback_events(&[PlaybackEvent {
            id: "evt_1".into(),
            uri: "content://history1".into(),
            played_at: 1000,
        }]).unwrap();
        let history_track_id = db.track_id("source_main", "content://history1").unwrap().unwrap();
        db.record_listening_session("session-1", history_track_id, 1000, 45_000, true, false, 12, Some("home")).unwrap();

        assert_eq!(db.recently_played_tracks(10, 0).unwrap().len(), 1);
        let sessions_before: i64 = db.connection.query_row("SELECT COUNT(*) FROM listening_sessions", [], |row| row.get(0)).unwrap();
        assert_eq!(sessions_before, 1);
        db.clear_playback_history().unwrap();
        assert_eq!(db.recently_played_tracks(10, 0).unwrap().len(), 0);
        let sessions_after: i64 = db.connection.query_row("SELECT COUNT(*) FROM listening_sessions", [], |row| row.get(0)).unwrap();
        assert_eq!(sessions_after, 0);

        assert_eq!(db.available_count().unwrap(), 1);
        db.rebuild_library_index().unwrap();
        assert_eq!(db.available_count().unwrap(), 0);
    }

    #[test]
    fn user_preferences_storage_works() {
        let db = db();

        assert_eq!(db.user_preference("mote-playback-profile").unwrap(), None);
        db.set_user_preference("mote-playback-profile", "focus").unwrap();
        assert_eq!(db.user_preference("mote-playback-profile").unwrap(), Some("focus".to_string()));

        db.set_user_preference("mote-default-tab", "last_opened").unwrap();
        assert_eq!(db.user_preference("mote-default-tab").unwrap(), Some("last_opened".to_string()));

        db.set_user_preference("mote-albums-sort", "year").unwrap();
        db.set_user_preference("mote-artists-sort", "tracks").unwrap();
        db.set_user_preference("mote-playlists-sort", "name").unwrap();
        assert_eq!(db.user_preference("mote-albums-sort").unwrap(), Some("year".to_string()));
        assert_eq!(db.user_preference("mote-artists-sort").unwrap(), Some("tracks".to_string()));
        assert_eq!(db.user_preference("mote-playlists-sort").unwrap(), Some("name".to_string()));
    }

    #[test]
    fn refuses_future_schema_version() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        assert!(LibraryDb::from_connection(connection).is_err());
    }

    #[test]
    fn wal_mode_enabled_for_file_db_without_blocking_readers() {
        let path = std::env::temp_dir().join(format!(
            "mote-wal-test-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let db = LibraryDb::open(&path).unwrap();
            let mode: String = db
                .connection
                .pragma_query_value(None, "journal_mode", |r| r.get(0))
                .unwrap();
            assert_eq!(mode.to_ascii_lowercase(), "wal");
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn delete_track_compacts_playlists_and_cascades_children() {
        let mut db = db();
        db.merge_scan(
            "src",
            "Music",
            &[
                track("content://t1", "One"),
                track("content://t2", "Two"),
                track("content://t3", "Three"),
            ],
        )
        .unwrap();
        let id1 = db.track_id("src", "content://t1").unwrap().unwrap();
        let id2 = db.track_id("src", "content://t2").unwrap().unwrap();
        let id3 = db.track_id("src", "content://t3").unwrap().unwrap();

        let pl = db.create_playlist("Mix").unwrap();
        db.append_playlist_tracks(pl, &[id1, id2, id3, id2]).unwrap();
        db.set_favorite(id2, true).unwrap();
        db.record_playback_events(&[PlaybackEvent {
            id: "ev_del".into(),
            uri: "content://t2".into(),
            played_at: 5000,
        }])
        .unwrap();
        db.record_listening_session("sess_del", id2, 5000, 10_000, true, false, 10, None)
            .unwrap();
        db.update_track_metadata(
            id2,
            &TrackMetadataUpdate {
                title: "Two Edited".into(),
                artist: Some("Artist".into()),
                album: None,
                genre: None,
                track_number: None,
                disc_number: None,
                year: None,
            },
        )
        .unwrap();

        assert_eq!(db.delete_track(id2).unwrap().as_deref(), Some("content://t2"));
        assert_eq!(db.delete_track(id2).unwrap(), None);
        assert_eq!(db.available_count().unwrap(), 2);

        let items = db.list_playlist_items(pl, 20, 0).unwrap();
        assert_eq!(
            items.iter().map(|i| i.track_id).collect::<Vec<_>>(),
            vec![id1, id3]
        );
        let positions: Vec<i64> = db
            .connection
            .prepare("SELECT position FROM playlist_items WHERE playlist_id = ?1 ORDER BY position")
            .unwrap()
            .query_map([pl], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(positions, vec![0, 1]);
        assert!(db.list_tracks(10, 0, true).unwrap().is_empty());
    }

    #[test]
    fn append_playlist_tracks_sorted_queue_and_available_queue_work() {
        let mut db = db();
        let mut t1 = track("content://q1", "Beta");
        t1.artist = Some("Zeta".into());
        let mut t2 = track("content://q2", "Alpha");
        t2.artist = Some("Aardvark".into());
        let mut t3 = track("content://q3", "Gamma");
        t3.artist = Some("Middle".into());
        db.merge_scan("src", "Music", &[t1, t2, t3]).unwrap();

        let id1 = db.track_id("src", "content://q1").unwrap().unwrap();
        let id2 = db.track_id("src", "content://q2").unwrap().unwrap();
        let id3 = db.track_id("src", "content://q3").unwrap().unwrap();
        db.set_favorite(id3, true).unwrap();

        let pl = db.create_playlist("Batch").unwrap();
        assert_eq!(db.append_playlist_tracks(pl, &[]).unwrap(), 0);
        assert_eq!(db.append_playlist_tracks(pl, &[id1, id2, id1]).unwrap(), 3);
        assert!(db.append_playlist_tracks(999_999, &[id1]).is_err());
        let items = db.list_playlist_items(pl, 20, 0).unwrap();
        assert_eq!(
            items.iter().map(|i| i.track_id).collect::<Vec<_>>(),
            vec![id1, id2, id1]
        );

        let (queue, idx) = db
            .sorted_playback_queue(TrackSort::Artist, false, Some(id3))
            .unwrap()
            .unwrap();
        assert_eq!(
            queue.iter().map(|t| t.id.unwrap()).collect::<Vec<_>>(),
            vec![id2, id3, id1]
        );
        assert_eq!(idx, 1);

        let (fav_queue, fav_idx) = db
            .sorted_playback_queue(TrackSort::Title, true, None)
            .unwrap()
            .unwrap();
        assert_eq!(fav_queue.len(), 1);
        assert_eq!(fav_queue[0].id, Some(id3));
        assert_eq!(fav_idx, 0);
        assert!(db
            .sorted_playback_queue(TrackSort::Title, true, Some(id1))
            .unwrap()
            .is_none());

        // Mark id2 unavailable and verify available_playback_queue_for_ids skips it & adjusts index.
        db.connection
            .execute("UPDATE tracks SET available = 0 WHERE id = ?1", [id2])
            .unwrap();
        let (resilient, start) = db
            .available_playback_queue_for_ids(&[id1, id2, id3, id1], 2)
            .unwrap()
            .unwrap();
        assert_eq!(
            resilient.iter().map(|t| t.id.unwrap()).collect::<Vec<_>>(),
            vec![id1, id3, id1]
        );
        assert_eq!(start, 1);
        assert!(db
            .available_playback_queue_for_ids(&[id1, id2, id3], 1)
            .unwrap()
            .is_none());
        assert!(db
            .available_playback_queue_for_ids(&[id1], 5)
            .unwrap()
            .is_none());
    }

    #[test]
    fn record_native_listening_sessions_resolves_and_is_idempotent() {
        let mut db = db();
        db.merge_scan(
            "src",
            "Music",
            &[
                track("content://n1", "One"),
                track("content://n2", "Two"),
            ],
        )
        .unwrap();
        let id1 = db.track_id("src", "content://n1").unwrap().unwrap();
        let id2 = db.track_id("src", "content://n2").unwrap().unwrap();

        let count = db
            .record_native_listening_sessions(&[
                NativePlaybackSessionEvent {
                    id: "native_1".into(),
                    uri: "content://n1".into(),
                    track_id: Some(id1),
                    started_at: 1000,
                    duration_ms: 15_000,
                    completed: false,
                    skipped: false,
                    local_hour: 23,
                },
                NativePlaybackSessionEvent {
                    id: "native_2".into(),
                    uri: "content://n2".into(),
                    track_id: Some(999_999),
                    started_at: 2000,
                    duration_ms: 30_000,
                    completed: true,
                    skipped: false,
                    local_hour: 1,
                },
                NativePlaybackSessionEvent {
                    id: "native_bad_uri".into(),
                    uri: "file:///bad".into(),
                    track_id: Some(id1),
                    started_at: 2000,
                    duration_ms: 1000,
                    completed: false,
                    skipped: false,
                    local_hour: 1,
                },
                NativePlaybackSessionEvent {
                    id: "native_missing".into(),
                    uri: "content://missing".into(),
                    track_id: None,
                    started_at: 2000,
                    duration_ms: 1000,
                    completed: false,
                    skipped: false,
                    local_hour: 1,
                },
            ])
            .unwrap();
        assert_eq!(count, 2);

        // Retry native_1 with longer duration and completed=true -> updates idempotently.
        db.record_native_listening_sessions(&[NativePlaybackSessionEvent {
            id: "native_1".into(),
            uri: "content://n1".into(),
            track_id: None,
            started_at: 1000,
            duration_ms: 45_000,
            completed: true,
            skipped: false,
            local_hour: 23,
        }])
        .unwrap();

        let (dur, completed, session_count): (i64, bool, i64) = db
            .connection
            .query_row(
                "SELECT duration_ms, completed, (SELECT COUNT(*) FROM listening_sessions) FROM listening_sessions WHERE track_id = ?1",
                [id1],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(dur, 45_000);
        assert!(completed);
        assert_eq!(session_count, 2);
        let t2_recorded: i64 = db
            .connection
            .query_row(
                "SELECT track_id FROM listening_sessions WHERE session_id = 'native_2'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(t2_recorded, id2);
    }

    #[test]
    fn backup_v1_compat_and_v2_round_trip() {
        let mut source = db();
        let mut t1 = track("content://b1", "Original One");
        t1.artist = Some("Artist One".into());
        t1.genre = Some("Rock".into());
        source.merge_scan("src", "Music", &[t1]).unwrap();
        let id1 = source.track_id("src", "content://b1").unwrap().unwrap();

        source.set_favorite(id1, true).unwrap();
        let pl = source.create_playlist("Road").unwrap();
        source.append_playlist_track(pl, id1).unwrap();
        source
            .update_track_metadata(
                id1,
                &TrackMetadataUpdate {
                    title: "Edited One".into(),
                    artist: Some("Edited Artist".into()),
                    album: None,
                    genre: Some("Indie".into()),
                    track_number: Some(4),
                    disc_number: None,
                    year: Some(2023),
                },
            )
            .unwrap();

        let exported = source.export_user_data().unwrap();
        assert_eq!(exported.version, 2);
        assert!(!exported.metadata_overrides.is_empty());

        let json = serde_json::to_string(&exported).unwrap();
        let parsed_v2: UserDataBackup = serde_json::from_str(&json).unwrap();

        let mut dest = db();
        let mut dest_t1 = track("content://b1", "Original One");
        dest_t1.artist = Some("Artist One".into());
        dest_t1.genre = Some("Rock".into());
        dest.merge_scan("src2", "Card", &[dest_t1]).unwrap();
        let dest_id1 = dest.track_id("src2", "content://b1").unwrap().unwrap();

        dest.import_user_data(&parsed_v2).unwrap();
        let details = dest.track_details(dest_id1).unwrap().unwrap();
        assert_eq!(details.title, "Edited One");
        assert_eq!(details.artist.as_deref(), Some("Edited Artist"));
        assert_eq!(details.genre.as_deref(), Some("Indie"));
        assert_eq!(details.track_number, Some(4));
        assert_eq!(details.year, Some(2023));

        // Repeat import is idempotent.
        let repeat = dest.import_user_data(&parsed_v2).unwrap();
        assert_eq!(repeat.favorites_restored, 0);
        assert_eq!(repeat.playlists_restored, 0);
        assert_eq!(repeat.playlist_tracks_restored, 0);

        // Verify v1 backup payload and legacy v2 extra fields deserialize cleanly without failing.
        let v1_json = r#"{"version":1,"exportedAt":1234,"favorites":[],"playlists":[{"name":"V1 List","tracks":[{"title":"Edited One","artist":"Edited Artist","album":null,"uri":"content://b1"}]}]}"#;
        let v1: UserDataBackup = serde_json::from_str(v1_json).unwrap();
        let v1_summary = dest.import_user_data(&v1).unwrap();
        assert_eq!(v1_summary.playlists_restored, 1);
        assert_eq!(v1_summary.playlist_tracks_restored, 1);

        let legacy_v2_json = r#"{"version":2,"exportedAt":1235,"favorites":[],"playlists":[],"metadataOverrides":[],"moodTags":[{"title":"Edited One","moods":["Dreamy"]}],"smartPlaylists":[{"name":"Indie Mix","rulesJson":"{}"}],"pinnedHotlist":["Top 25"]}"#;
        let legacy_v2: UserDataBackup = serde_json::from_str(legacy_v2_json).unwrap();
        let legacy_summary = dest.import_user_data(&legacy_v2).unwrap();
        assert_eq!(legacy_summary.playlists_restored, 0);
    }

    #[test]
    fn sorted_listing_and_single_pass_collection_search_preserve_results() {
        let mut db = db();
        let mut t1 = track("content://s1", "Alpha");
        t1.artist = Some("Zed".into());
        t1.album = Some("Beta Album".into());
        t1.duration_ms = Some(300_000);
        let mut t2 = track("content://s2", "Gamma");
        t2.artist = Some("Amy".into());
        t2.album = Some("Alpha Album".into());
        t2.duration_ms = Some(120_000);
        let mut t3 = track("content://s3", "Beta");
        t3.duration_ms = None;
        db.merge_scan("src1", "Device", &[t1, t2, t3]).unwrap();

        let id1 = db.track_id("src1", "content://s1").unwrap().unwrap();
        db.set_favorite(id1, true).unwrap();

        let by_title: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Title).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_title, vec!["Alpha", "Beta", "Gamma"]);

        let by_recent: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Recent).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_recent, vec!["Beta", "Gamma", "Alpha"]);

        let by_artist: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Artist).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_artist, vec!["Gamma", "Alpha", "Beta"]);

        let by_album: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Album).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_album, vec!["Gamma", "Alpha", "Beta"]);

        let by_duration: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Duration).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_duration, vec!["Gamma", "Alpha", "Beta"]);

        let fav_recent: Vec<_> = db.list_tracks_sorted(10, 0, true, TrackSort::Recent).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(fav_recent, vec!["Alpha"]);

        let albums = db.search_albums("beta zed", 10).unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].title, "Beta Album");

        let artists = db.search_artists("amy gamma", 10).unwrap();
        assert_eq!(artists.len(), 1);
        assert_eq!(artists[0].name, "Amy");
    }

    #[test]
    fn read_only_connection_reads_wal_snapshot_and_blocks_writes() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mote-ro-test-{nonce}"));
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("library.sqlite");

        {
            let mut writer = LibraryDb::open(&db_path).unwrap();
            let t = track("content://ro1", "Parallel Track");
            writer.merge_scan("src1", "Device", &[t]).unwrap();

            let reader = LibraryDb::open_read_only(&db_path).unwrap();
            let listed = reader.list_tracks(10, 0, false).unwrap();
            assert_eq!(listed.len(), 1);
            assert_eq!(listed[0].title, "Parallel Track");

            let write_attempt = reader
                .connection
                .execute("INSERT INTO favorites(track_id, created_at) VALUES (1, 1)", []);
            assert!(write_attempt.is_err());

            // Committed writer updates are visible to open read-only connections under WAL.
            let t2 = track("content://ro2", "Committed After Reader Open");
            writer.merge_scan("src1", "Device", &[track("content://ro1", "Parallel Track"), t2]).unwrap();
            let updated = reader.list_tracks(10, 0, false).unwrap();
            assert_eq!(updated.len(), 2);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }
}

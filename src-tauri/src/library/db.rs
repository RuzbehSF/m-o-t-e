use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use std::{path::Path, time::Duration};

use super::{search_key, LibraryDb, SCHEMA_VERSION};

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

    pub(super) fn from_connection(mut connection: Connection) -> rusqlite::Result<Self> {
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
    pub(super) fn track_id(&self, source: &str, uri: &str) -> rusqlite::Result<Option<i64>> {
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
    pub(super) fn track_uri_id(&self, uri: &str) -> rusqlite::Result<Option<i64>> {
        self.connection
            .query_row("SELECT id FROM tracks WHERE uri = ?1", [uri], |row| {
                row.get(0)
            })
            .optional()
    }
}

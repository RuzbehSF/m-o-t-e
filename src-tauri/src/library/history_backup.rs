use rusqlite::{params, OptionalExtension, TransactionBehavior};

use super::{
    scanner::{apply_track_overrides, is_valid_override},
    search_key, BackupMetadataOverride, BackupPlaylist, BackupTrackRef, ImportSummary, LibraryDb,
    LibraryTrack, NativePlaybackSessionEvent, PlaybackEvent, UserDataBackup,
};

impl LibraryDb {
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

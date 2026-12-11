use rusqlite::{params, OptionalExtension, TransactionBehavior};

use super::{
    search_key, InactiveFolderSourceTracks, LibraryDb, LibraryFolderSource, MediaStoreScanState,
    MediaStoreVolumeScan, ScannedTrack,
};

impl LibraryDb {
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

}

pub(super) fn row_to_scanned_track(row: &rusqlite::Row<'_>) -> rusqlite::Result<(i64, ScannedTrack)> {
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

pub(super) fn is_valid_override(field_key: &str, value: &str) -> bool {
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
pub(super) fn apply_track_overrides(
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

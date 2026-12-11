use rusqlite::{params, OptionalExtension};

use super::{
    normalize_search, scanner::row_to_scanned_track, LibraryAlbum, LibraryArtist, LibraryDb,
    LibraryHealthReport, LibrarySearchResults, LibraryStats, LibraryTrack, MetadataIssueTrack,
    Playlist, ScannedTrack, TrackDetails, TrackSort,
};

impl LibraryDb {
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


    pub fn available_count(&self) -> rusqlite::Result<i64> {
        self.connection.query_row(
            "SELECT COUNT(*) FROM tracks WHERE available = 1",
            [],
            |row| row.get(0),
        )
    }

}

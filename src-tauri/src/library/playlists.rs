use rusqlite::{params, OptionalExtension, TransactionBehavior};

use super::{
    scanner::row_to_scanned_track, search_key, LibraryDb, Playlist, PlaylistItem, ScannedTrack,
    TrackDetails, TrackMetadataUpdate,
};

impl LibraryDb {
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
}

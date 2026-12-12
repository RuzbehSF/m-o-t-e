use crate::library::{
    ImportSummary, LibraryAlbum, LibraryArtist, LibraryFolderSource, LibrarySearchResults,
    LibraryTrack, MediaStoreVolumeScan, Playlist, ScannedTrack, TrackDetails, TrackMetadataUpdate,
    TrackSort, UserDataBackup,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use super::artwork::invalidate_artwork_cache;
use super::db_pool::{
    folder_grant_sources, request_folder_grant_reconciliation, with_db, with_read_db,
    FolderGrantCleanupResult, FolderScanResult, FolderSourceRemovalResult, ScanRequest, ScanResult,
};
use super::{ArtworkLocationCacheState, Audio, PlaybackHistorySyncLock};

    #[derive(Deserialize)]
    struct AutoScanResult {
        #[serde(default = "default_true")]
        permitted: bool,
        volumes: Vec<MediaStoreVolumeScan>,
    }
    fn default_true() -> bool {
        true
    }
    #[tauri::command]
    pub async fn auto_sync_library(app: AppHandle, audio: State<'_, Audio>) -> Result<Option<u64>, String> {
        let states = with_read_db(&app, move |db| {
            db.media_store_scan_states().map_err(|e| e.to_string())
        })
        .await?;
        let scan: AutoScanResult = audio
            .0
            .run_mobile_plugin_async("scanLibraryIfPermitted", ScanRequest { states })
            .await
            .map_err(|e| e.to_string())?;
        if !scan.permitted {
            return Ok(None);
        }
        let count = with_db(&app, move |db| {
            db.apply_media_store_scans(&scan.volumes)
                .map_err(|e| e.to_string())
        })
        .await?;
        if count > 0 {
            invalidate_artwork_cache(&app);
        }
        Ok(Some(count))
    }

    #[tauri::command]
    pub async fn scan_library(app: AppHandle, audio: State<'_, Audio>) -> Result<u64, String> {
        let states = with_read_db(&app, move |db| {
            db.media_store_scan_states().map_err(|e| e.to_string())
        })
        .await?;
        let scan: ScanResult = audio
            .0
            .run_mobile_plugin_async("scanLibrary", ScanRequest { states })
            .await
            .map_err(|e| e.to_string())?;
        let count = with_db(&app, move |db| {
            db.apply_media_store_scans(&scan.volumes)
                .map_err(|e| e.to_string())
        })
        .await?;
        if count > 0 {
            invalidate_artwork_cache(&app);
        }
        Ok(count)
    }
    #[tauri::command]
    pub async fn scan_folder(
        app: AppHandle,
        audio: State<'_, Audio>,
    ) -> Result<Option<u64>, String> {
        let scan: FolderScanResult = audio
            .0
            .run_mobile_plugin_async("scanFolder", ())
            .await
            .map_err(|e| e.to_string())?;
        if scan.cancelled {
            return Ok(None);
        }
        let source_uri = scan
            .source_uri
            .filter(|uri| !uri.trim().is_empty() && uri.chars().count() <= 4096)
            .ok_or("The folder provider returned an invalid source")?;
        if scan.tracks.len() > 10000 {
            if let Ok((active_uris, inactive_sources)) = folder_grant_sources(&app).await
            {
                let _ = request_folder_grant_reconciliation(
                    &audio,
                    active_uris,
                    inactive_sources,
                    Some(source_uri.clone()),
                )
                .await;
            }
            return Err("This build supports folders with up to 10,000 audio files".into());
        }
        let display_name = scan
            .display_name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| "Music folder".into());
        let count = scan.tracks.len() as u64;
        let scan_source_uri = source_uri.clone();
        let imported = with_db(&app, move |db| {
            // SAF-selected trees retain URI access across launches; merge avoids hiding tracks
            // when a provider temporarily omits a file during enumeration.
            db.merge_scan(&scan_source_uri, &display_name, &scan.tracks)
                .map_err(|e| e.to_string())?;
            let active_uris = db
                .active_folder_source_uris()
                .map_err(|e| e.to_string())?;
            let inactive_sources = db
                .inactive_folder_source_tracks()
                .map_err(|e| e.to_string())?;
            Ok((count, active_uris, inactive_sources))
        })
        .await;
        match imported {
            Ok((imported, active_uris, inactive_sources)) => {
                invalidate_artwork_cache(&app);
                if let Err(error) = request_folder_grant_reconciliation(
                    &audio,
                    active_uris,
                    inactive_sources,
                    Some(source_uri),
                )
                .await
                {
                    eprintln!("Could not reconcile Android folder permissions: {error}");
                }
                Ok(Some(imported))
            }
            Err(error) => {
                if let Ok((active_uris, inactive_sources)) = folder_grant_sources(&app).await {
                    let _ = request_folder_grant_reconciliation(
                        &audio,
                        active_uris,
                        inactive_sources,
                        Some(source_uri),
                    )
                    .await;
                }
                Err(error)
            }
        }
    }

    #[tauri::command]
    pub async fn folder_sources(app: AppHandle) -> Result<Vec<LibraryFolderSource>, String> {
        with_read_db(&app, move |db| {
            db.folder_sources().map_err(|error| error.to_string())
        })
        .await
    }

    #[tauri::command]
    pub async fn sync_folder_grants(
        app: AppHandle,
        audio: State<'_, Audio>,
    ) -> Result<FolderGrantCleanupResult, String> {
        let (active_uris, inactive_sources) = folder_grant_sources(&app).await?;
        request_folder_grant_reconciliation(
            &audio,
            active_uris,
            inactive_sources,
            None,
        )
        .await
    }

    #[tauri::command]
    pub async fn remove_folder_source(
        app: AppHandle,
        audio: State<'_, Audio>,
        source_id: i64,
    ) -> Result<FolderSourceRemovalResult, String> {
        let (removed_uri, active_uris, inactive_sources) = with_db(&app, move |db| {
            let removed_uri = db
                .remove_folder_source(source_id)
                .map_err(|error| error.to_string())?;
            let active_uris = db
                .active_folder_source_uris()
                .map_err(|error| error.to_string())?;
            let inactive_sources = db
                .inactive_folder_source_tracks()
                .map_err(|error| error.to_string())?;
            Ok((removed_uri, active_uris, inactive_sources))
        })
        .await?;
        let Some(removed_uri) = removed_uri else {
            return Err("This folder is no longer registered in the library.".into());
        };
        invalidate_artwork_cache(&app);
        let grant_cleanup = match request_folder_grant_reconciliation(
            &audio,
            active_uris,
            inactive_sources,
            Some(removed_uri),
        )
        .await
        {
            Ok(result) => result,
            Err(error) => {
                eprintln!("Could not reconcile Android folder permissions: {error}");
                FolderGrantCleanupResult {
                    failed_count: 1,
                    ..Default::default()
                }
            }
        };
        Ok(FolderSourceRemovalResult { grant_cleanup })
    }

    #[tauri::command]
    pub async fn library_tracks(
        app: AppHandle,
        offset: u32,
        favorites_only: bool,
        sort: TrackSort,
    ) -> Result<Vec<LibraryTrack>, String> {
        with_read_db(&app, move |db| {
            db.list_tracks_sorted(100, offset, favorites_only, sort)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn library_albums(app: AppHandle, offset: u32) -> Result<Vec<LibraryAlbum>, String> {
        with_read_db(&app, move |db| {
            db.list_albums(100, offset).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn library_artists(
        app: AppHandle,
        offset: u32,
    ) -> Result<Vec<LibraryArtist>, String> {
        with_read_db(&app, move |db| {
            db.list_artists(100, offset).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn album_tracks(
        app: AppHandle,
        album: String,
        artist: Option<String>,
        offset: u32,
    ) -> Result<Vec<LibraryTrack>, String> {
        if album.trim().is_empty() || album.chars().count() > 512 || artist.as_ref().is_some_and(|value| value.chars().count() > 512) {
            return Err("This album identity is invalid.".into());
        }
        with_read_db(&app, move |db| {
            db.album_tracks(&album, artist.as_deref(), 200, offset)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn artist_tracks(
        app: AppHandle,
        artist: String,
        offset: u32,
    ) -> Result<Vec<LibraryTrack>, String> {
        with_read_db(&app, move |db| {
            db.artist_tracks(&artist, 200, offset)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn search_library(
        app: AppHandle,
        query: String,
        offset: u32,
        include_collections: bool,
    ) -> Result<LibrarySearchResults, String> {
        if query.chars().count() > 256 || offset > 1_000_000 {
            return Err("Invalid library search request.".into());
        }
        with_read_db(&app, move |db| {
            db.search_library(&query, offset, include_collections)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn search_tracks(
        app: AppHandle,
        query: String,
        offset: u32,
    ) -> Result<Vec<LibraryTrack>, String> {
        if query.chars().count() > 256 {
            return Err("Search is limited to 256 characters".into());
        }
        with_read_db(&app, move |db| {
            db.search_tracks(&query, 50, offset)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn search_albums(app: AppHandle, query: String) -> Result<Vec<LibraryAlbum>, String> {
        if query.chars().count() > 256 {
            return Err("Search is limited to 256 characters".into());
        }
        with_read_db(&app, move |db| {
            db.search_albums(&query, 12).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn search_artists(
        app: AppHandle,
        query: String,
    ) -> Result<Vec<LibraryArtist>, String> {
        if query.chars().count() > 256 {
            return Err("Search is limited to 256 characters".into());
        }
        with_read_db(&app, move |db| {
            db.search_artists(&query, 12).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn search_playlists(app: AppHandle, query: String) -> Result<Vec<Playlist>, String> {
        if query.chars().count() > 256 {
            return Err("Search is limited to 256 characters".into());
        }
        with_read_db(&app, move |db| {
            db.search_playlists(&query, 12).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn set_favorite(app: AppHandle, id: i64, favorite: bool) -> Result<(), String> {
        with_db(&app, move |db| {
            db.set_favorite(id, favorite).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn play_library_track(
        app: AppHandle,
        audio: State<'_, Audio>,
        id: i64,
    ) -> Result<(), String> {
        let track = with_read_db(&app, move |db| {
            db.track_for_playback(id).map_err(|e| e.to_string())
        })
        .await?
        .ok_or("This song is no longer available")?;
        audio
            .0
            .run_mobile_plugin_async("playTrack", track)
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn play_library_queue(
        app: AppHandle,
        audio: State<'_, Audio>,
        track_ids: Vec<i64>,
        start_index: usize,
    ) -> Result<(), String> {
        if track_ids.is_empty() || track_ids.len() > 10000 || start_index >= track_ids.len() {
            return Err("Invalid playback queue.".into());
        }
        if track_ids.iter().any(|id| *id <= 0) {
            return Err("Invalid song in playback queue.".into());
        }
        let (tracks, start_index) = with_read_db(&app, move |db| {
            db.available_playback_queue_for_ids(&track_ids, start_index)
                .map_err(|e| e.to_string())
        })
        .await?
        .ok_or("The selected song is no longer available")?;
        audio
            .0
            .run_mobile_plugin_async(
                "playQueue",
                QueueArgs {
                    tracks,
                    start_index,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn play_library_sorted(
        app: AppHandle,
        audio: State<'_, Audio>,
        sort: TrackSort,
        favorites_only: bool,
        start_track_id: Option<i64>,
    ) -> Result<(), String> {
        let Some((tracks, start_index)) = with_read_db(&app, move |db| {
            db.sorted_playback_queue(sort, favorites_only, start_track_id)
                .map_err(|e| e.to_string())
        })
        .await?
        else {
            return Err(if start_track_id.is_some() {
                "This song is no longer available."
            } else {
                "No available songs to play."
            }
            .into());
        };
        if tracks.is_empty() || tracks.len() > 10000 {
            return Err("This queue cannot be played because it is empty or too large.".into());
        }
        audio
            .0
            .run_mobile_plugin_async(
                "playQueue",
                QueueArgs {
                    tracks,
                    start_index,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn play_search_results(
        app: AppHandle,
        audio: State<'_, Audio>,
        query: String,
        start_track_id: i64,
    ) -> Result<(), String> {
        let queue = with_read_db(&app, move |db| {
            db.search_playback_queue(&query, start_track_id)
                .map_err(|e| e.to_string())
        })
        .await?
        .ok_or("This search result is no longer available")?;
        let (tracks, start_index) = queue;
        if tracks.is_empty() || tracks.len() > 10000 {
            return Err(
                "This search result cannot be played because its queue is empty or too large."
                    .into(),
            );
        }
        audio
            .0
            .run_mobile_plugin_async(
                "playQueue",
                QueueArgs {
                    tracks,
                    start_index,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn play_library_shuffled(
        app: AppHandle,
        audio: State<'_, Audio>,
    ) -> Result<(), String> {
        let tracks = with_read_db(&app, move |db| {
            db.shuffled_playback_queue().map_err(|e| e.to_string())
        })
        .await?;
        if tracks.is_empty() {
            return Err("Your library has no available songs to shuffle.".into());
        }
        if tracks.len() > 10000 {
            return Err("Your library exceeds the current 10,000-song queue limit.".into());
        }
        audio
            .0
            .run_mobile_plugin_async(
                "playQueue",
                QueueArgs {
                    tracks,
                    start_index: 0,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct BatchQueueArgs {
        tracks: Vec<ScannedTrack>,
        play_next: bool,
    }
    #[tauri::command]
    pub async fn append_library_tracks(
        app: AppHandle,
        audio: State<'_, Audio>,
        track_ids: Vec<i64>,
        play_next: bool,
    ) -> Result<(), String> {
        if track_ids.is_empty() || track_ids.len() > 10000 {
            return Err("Invalid queue tracks.".into());
        }
        if track_ids.iter().any(|&id| id <= 0) {
            return Err("Invalid song in queue tracks.".into());
        }
        let tracks = with_read_db(&app, move |db| {
            if let Some((tracks, _)) = db
                .available_playback_queue_for_ids(&track_ids, 0)
                .map_err(|e| e.to_string())?
            {
                return Ok(tracks);
            }
            let mut first_available = None;
            for (idx, &id) in track_ids.iter().enumerate().skip(1) {
                if db
                    .track_for_playback(id)
                    .map_err(|e| e.to_string())?
                    .is_some()
                {
                    first_available = Some(idx);
                    break;
                }
            }
            match first_available {
                Some(idx) => Ok(db
                    .available_playback_queue_for_ids(&track_ids[idx..], 0)
                    .map_err(|e| e.to_string())?
                    .map(|(tracks, _)| tracks)
                    .unwrap_or_default()),
                None => Ok(Vec::new()),
            }
        })
        .await?;
        if tracks.is_empty() {
            return Err("None of the selected songs are available.".into());
        }
        audio
            .0
            .run_mobile_plugin_async(
                "appendTracks",
                BatchQueueArgs { tracks, play_next },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn append_library_track(
        app: AppHandle,
        audio: State<'_, Audio>,
        id: i64,
        play_next: bool,
    ) -> Result<(), String> {
        let track = with_read_db(&app, move |db| {
            db.track_for_playback(id).map_err(|e| e.to_string())
        })
        .await?
        .ok_or("This song is no longer available")?;
        audio
            .0
            .run_mobile_plugin_async(
                if play_next {
                    "playNextTrack"
                } else {
                    "appendTrack"
                },
                track,
            )
            .await
            .map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn update_track_metadata(
        app: AppHandle,
        audio: State<'_, Audio>,
        id: i64,
        metadata: TrackMetadataUpdate,
    ) -> Result<TrackDetails, String> {
        let details = with_db(&app, move |db| {
            db.update_track_metadata(id, &metadata)
                .map_err(|e| e.to_string())
        })
        .await?;
        let _ = audio
            .0
            .run_mobile_plugin_async::<()>(
                "updateQueueTrackMetadata",
                ScannedTrack {
                    id: Some(details.id),
                    uri: details.uri.clone(),
                    title: details.title.clone(),
                    artist: details.artist.clone(),
                    album: details.album.clone(),
                    genre: details.genre.clone(),
                    track_number: details.track_number,
                    disc_number: details.disc_number,
                    year: details.year,
                    duration_ms: details.duration_ms,
                },
            )
            .await;
        Ok(details)
    }
    #[derive(Serialize)]
    struct ShareTracksRequest {
        uris: Vec<String>,
        title: Option<String>,
    }
    #[tauri::command]
    pub async fn share_tracks(
        app: AppHandle,
        audio: State<'_, Audio>,
        track_ids: Vec<i64>,
    ) -> Result<(), String> {
        if track_ids.is_empty() {
            return Err("No tracks selected to share.".into());
        }
        let requested: Vec<i64> = track_ids.into_iter().take(100).collect();
        let (uris, first_title) = with_read_db(&app, move |db| {
            let mut uris = Vec::with_capacity(requested.len());
            let mut title = None;
            for id in requested {
                if let Some(details) = db.track_details(id).map_err(|e| e.to_string())? {
                    if details.uri.starts_with("content://") {
                        if title.is_none() {
                            title = Some(details.title);
                        }
                        uris.push(details.uri);
                    }
                }
            }
            Ok::<_, String>((uris, title))
        })
        .await?;
        if uris.is_empty() {
            return Err("Only device audio files can be shared.".into());
        }
        let share_title = if uris.len() == 1 {
            first_title
        } else {
            Some(format!("Share {} songs", uris.len()))
        };
        audio
            .0
            .run_mobile_plugin_async::<()>(
                "shareTracks",
                ShareTracksRequest {
                    uris,
                    title: share_title,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[derive(Serialize)]
    struct DeleteTrackRequest {
        uri: String,
    }
    #[derive(Deserialize)]
    struct DeleteTrackResult {
        #[serde(default)]
        deleted: bool,
    }
    #[tauri::command]
    pub async fn delete_track_from_device(
        app: AppHandle,
        audio: State<'_, Audio>,
        artwork_cache: State<'_, ArtworkLocationCacheState>,
        id: i64,
    ) -> Result<(), String> {
        let details = with_read_db(&app, move |db| {
            db.track_details(id).map_err(|e| e.to_string())
        })
        .await?
        .ok_or("This song is no longer in the library.")?;
        if !details.uri.starts_with("content://") {
            return Err("Only device content audio files can be deleted.".into());
        }
        let result: DeleteTrackResult = audio
            .0
            .run_mobile_plugin_async(
                "deleteTrackFile",
                DeleteTrackRequest { uri: details.uri },
            )
            .await
            .map_err(|e| e.to_string())?;
        if !result.deleted {
            return Err("Could not delete audio file from device storage.".into());
        }
        if let Ok(mut cache) = artwork_cache.cache.lock() {
            cache.evict_prefix(&format!("track:{id}:"));
        }
        with_db(&app, move |db| {
            db.delete_track(id).map_err(|e| e.to_string())?;
            Ok(())
        })
        .await
    }
    #[tauri::command]
    pub async fn track_details_by_uri(
        app: AppHandle,
        uri: String,
    ) -> Result<Option<TrackDetails>, String> {
        with_read_db(&app, move |db| {
            db.track_details_by_uri(&uri).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn export_user_data(app: AppHandle) -> Result<UserDataBackup, String> {
        with_read_db(&app, move |db| {
            db.export_user_data().map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn import_user_data(
        app: AppHandle,
        backup: UserDataBackup,
    ) -> Result<ImportSummary, String> {
        with_db(&app, move |db| {
            db.import_user_data(&backup).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn clear_playback_history(
        app: AppHandle,
        audio: State<'_, Audio>,
        history_sync: State<'_, PlaybackHistorySyncLock>,
    ) -> Result<(), String> {
        let _sync_guard = history_sync.0.lock().await;
        audio
            .0
            .run_mobile_plugin_async::<()>("clearPlaybackHistory", ())
            .await
            .map_err(|e| e.to_string())?;
        with_db(&app, move |db| {
            db.clear_playback_history().map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn rebuild_library_index(
        app: AppHandle,
        artwork_cache: State<'_, ArtworkLocationCacheState>,
    ) -> Result<(), String> {
        if let Ok(mut cache) = artwork_cache.cache.lock() {
            cache.clear();
        }
        with_db(&app, move |db| {
            db.rebuild_library_index().map_err(|e| e.to_string())
        })
        .await
    }
    #[derive(Serialize)]
    struct RescanFoldersRequest {
        uris: Vec<String>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct RescanFolderEntry {
        source_uri: String,
        display_name: String,
        #[serde(default)]
        tracks: Vec<ScannedTrack>,
    }
    #[derive(Deserialize)]
    struct RescanFoldersResult {
        folders: Vec<RescanFolderEntry>,
    }
    #[tauri::command]
    pub async fn rescan_registered_folders(
        app: AppHandle,
        audio: State<'_, Audio>,
    ) -> Result<u64, String> {
        let active_uris = with_read_db(&app, move |db| {
            db.active_folder_source_uris().map_err(|e| e.to_string())
        })
        .await?;
        if active_uris.is_empty() {
            return Ok(0);
        }
        let scan: RescanFoldersResult = audio
            .0
            .run_mobile_plugin_async(
                "rescanFolders",
                RescanFoldersRequest { uris: active_uris },
            )
            .await
            .map_err(|e| e.to_string())?;
        let total = with_db(&app, move |db| {
            let mut total = 0u64;
            for folder in scan.folders {
                if folder.source_uri.trim().is_empty() || folder.source_uri.chars().count() > 4096 {
                    continue;
                }
                if folder.tracks.len() > 10000 {
                    return Err("This build supports folders with up to 10,000 audio files".into());
                }
                let display_name = if folder.display_name.trim().is_empty() {
                    "Music folder"
                } else {
                    folder.display_name.as_str()
                };
                db.merge_scan(&folder.source_uri, display_name, &folder.tracks)
                    .map_err(|e| e.to_string())?;
                total += folder.tracks.len() as u64;
            }
            Ok(total)
        })
        .await?;
        invalidate_artwork_cache(&app);
        Ok(total)
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct QueueArgs {
        tracks: Vec<ScannedTrack>,
        start_index: usize,
    }
    #[tauri::command]
    pub async fn play_playlist(
        app: AppHandle,
        audio: State<'_, Audio>,
        playlist_id: i64,
        start_item_id: Option<i64>,
    ) -> Result<(), String> {
        let (tracks, unavailable, start_index) = with_read_db(&app, move |db| {
            db.playlist_queue(playlist_id, start_item_id)
                .map_err(|e| e.to_string())
        })
        .await?;
        if tracks.is_empty() {
            return Err(if unavailable > 0 {
                "This playlist has no available songs."
            } else {
                "This playlist is empty."
            }
            .into());
        }
        if tracks.len() > 10000 {
            return Err("This playlist exceeds the current 10,000-song queue limit.".into());
        }
        let start_index = start_index.ok_or("This playlist item is no longer available.")?;
        audio
            .0
            .run_mobile_plugin_async(
                "playQueue",
                QueueArgs {
                    tracks,
                    start_index,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[derive(Clone, Copy)]
    enum CollectionKind {
        Album,
        Artist,
    }
    async fn play_collection(
        app: AppHandle,
        audio: State<'_, Audio>,
        title: String,
        start_track_id: i64,
        kind: CollectionKind,
        album_artist: Option<String>,
    ) -> Result<(), String> {
        if title.trim().is_empty()
            || title.chars().count() > 512
            || album_artist.as_ref().is_some_and(|value| value.chars().count() > 512)
        {
            return Err("This collection name is invalid.".into());
        }
        let queued = with_read_db(&app, move |db| {
            let result = match kind {
                CollectionKind::Album => db.album_queue(&title, album_artist.as_deref(), start_track_id),
                CollectionKind::Artist => db.artist_queue(&title, start_track_id),
            };
            result.map_err(|e| e.to_string())
        })
        .await?
        .ok_or("This song is no longer available in this collection")?;
        let (tracks, start_index) = queued;
        if tracks.is_empty() || tracks.len() > 10000 {
            return Err(
                "This collection cannot be played because it is empty or too large.".into(),
            );
        }
        audio
            .0
            .run_mobile_plugin_async(
                "playQueue",
                QueueArgs {
                    tracks,
                    start_index,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn play_album(
        app: AppHandle,
        audio: State<'_, Audio>,
        album: String,
        artist: Option<String>,
        start_track_id: i64,
    ) -> Result<(), String> {
        play_collection(app, audio, album, start_track_id, CollectionKind::Album, artist).await
    }
    #[tauri::command]
    pub async fn play_artist(
        app: AppHandle,
        audio: State<'_, Audio>,
        artist: String,
        start_track_id: i64,
    ) -> Result<(), String> {
        play_collection(app, audio, artist, start_track_id, CollectionKind::Artist, None).await
    }

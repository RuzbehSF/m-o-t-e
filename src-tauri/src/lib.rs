pub mod library;

#[cfg(target_os = "android")]
mod audio {
    use crate::library::{
        ImportSummary, InactiveFolderSourceTracks, LibraryAlbum, LibraryArtist, LibraryDb,
        LibraryFolderSource, LibraryHealthReport, LibrarySearchResults, LibraryStats, LibraryTrack,
        MediaStoreScanState, MediaStoreVolumeScan, NativePlaybackSessionEvent, PlaybackEvent,
        Playlist, PlaylistItem, ScannedTrack, TrackDetails, TrackMetadataUpdate, TrackSort,
        UserDataBackup,
    };
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;
    use tauri::{plugin::PluginHandle, AppHandle, Manager, State, Wry};

    pub struct Audio(pub PluginHandle<Wry>);
    pub struct PlaybackHistorySyncLock(tauri::async_runtime::Mutex<()>);
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct SeekArgs {
        position_ms: u64,
    }
    #[derive(Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct PlaybackState {
        has_track: bool,
        #[serde(default)]
        track_id: Option<i64>,
        artwork_key: String,
        queue_revision: u64,
        queue_updating: bool,
        queue_count: u32,
        queue_index: i32,
        title: String,
        artist: String,
        playing: bool,
        repeat_mode: String,
        shuffle_enabled: bool,
        has_next: bool,
        has_previous: bool,
        position_ms: u64,
        duration_ms: u64,
        error: Option<String>,
        #[serde(default)]
        sleep_timer_active: bool,
        #[serde(default)]
        sleep_timer_end_of_track: bool,
        #[serde(default)]
        sleep_timer_remaining_ms: u64,
    }
    #[derive(Deserialize, Serialize)]
    pub struct Selection {
        cancelled: bool,
    }

    #[tauri::command]
    pub async fn choose_audio(audio: State<'_, Audio>) -> Result<Selection, String> {
        audio
            .0
            .run_mobile_plugin_async("chooseAudio", ())
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn minimize_app(audio: State<'_, Audio>) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("minimizeApp", ())
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn playback_state(audio: State<'_, Audio>) -> Result<PlaybackState, String> {
        audio
            .0
            .run_mobile_plugin_async("state", ())
            .await
            .map_err(|e| e.to_string())
    }
    #[derive(Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct QueueItem {
        index: u32,
        title: String,
        artist: String,
    }
    #[derive(Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct QueuePage {
        items: Vec<QueueItem>,
        count: u32,
        current_index: i32,
        revision: u64,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct QueuePageArgs {
        offset: u32,
        expected_revision: Option<u64>,
    }
    #[derive(Serialize)]
    struct QueueSelectionArgs {
        index: u32,
        revision: u64,
    }
    #[derive(Serialize)]
    struct QueueMoveArgs {
        index: u32,
        revision: u64,
        down: bool,
    }
    #[derive(Serialize)]
    struct QueueRevisionArgs {
        revision: u64,
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct EqualizerArgs {
        enabled: bool,
        bands_db: Vec<f64>,
    }

    #[tauri::command]
    pub async fn set_audio_equalizer(
        audio: State<'_, Audio>,
        enabled: bool,
        bands_db: Vec<f64>,
    ) -> Result<(), String> {
        if bands_db.len() != 5 || bands_db.iter().any(|gain| !gain.is_finite() || !(-12.0..=12.0).contains(gain)) {
            return Err("Equalizer requires five finite gains between -12 and +12 dB.".into());
        }
        audio
            .0
            .run_mobile_plugin_async::<()>("setEqualizer", EqualizerArgs { enabled, bands_db })
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn queue_page(
        audio: State<'_, Audio>,
        offset: u32,
        expected_revision: Option<u64>,
    ) -> Result<QueuePage, String> {
        if offset > 10000 {
            return Err("Invalid queue offset.".into());
        }
        audio
            .0
            .run_mobile_plugin_async(
                "queuePage",
                QueuePageArgs {
                    offset,
                    expected_revision,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn select_queue_item(
        audio: State<'_, Audio>,
        index: u32,
        revision: u64,
    ) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("selectQueueItem", QueueSelectionArgs { index, revision })
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn remove_queue_item(
        audio: State<'_, Audio>,
        index: u32,
        revision: u64,
    ) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("removeQueueItem", QueueSelectionArgs { index, revision })
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn move_queue_item(
        audio: State<'_, Audio>,
        index: u32,
        revision: u64,
        down: bool,
    ) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async(
                "moveQueueItem",
                QueueMoveArgs {
                    index,
                    revision,
                    down,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn clear_queue(audio: State<'_, Audio>, revision: u64) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("clearQueue", QueueRevisionArgs { revision })
            .await
            .map_err(|e| e.to_string())
    }
    #[derive(Serialize)]
    struct HistoryAckArgs {
        ids: Vec<String>,
    }
    #[derive(Deserialize)]
    struct HistoryEventsResult {
        events: Vec<PlaybackEvent>,
    }
    #[derive(Deserialize)]
    struct SessionEventsResult {
        events: Vec<NativePlaybackSessionEvent>,
    }
    #[tauri::command]
    pub async fn sync_playback_history(
        app: AppHandle,
        audio: State<'_, Audio>,
        history_sync: State<'_, PlaybackHistorySyncLock>,
    ) -> Result<u32, String> {
        let _sync_guard = history_sync.0.lock().await;
        let path = database_path(&app)?;
        let result: HistoryEventsResult = audio
            .0
            .run_mobile_plugin_async("playbackHistoryEvents", ())
            .await
            .map_err(|e| e.to_string())?;
        let events = result.events;
        let imported_plays = if events.is_empty() {
            0
        } else {
            let ids = events.iter().map(|event| event.id.clone()).collect();
            let db_path = path.clone();
            let imported = tauri::async_runtime::spawn_blocking(move || {
                open_database(&db_path)?
                    .record_playback_events(&events)
                    .map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| e.to_string())??;
            audio
                .0
                .run_mobile_plugin_async::<()>("acknowledgePlaybackHistory", HistoryAckArgs { ids })
                .await
                .map_err(|e| e.to_string())?;
            imported
        };

        let session_result: SessionEventsResult = audio
            .0
            .run_mobile_plugin_async("playbackSessionEvents", ())
            .await
            .map_err(|e| e.to_string())?;
        let session_events = session_result.events;
        let imported_sessions = if session_events.is_empty() {
            0
        } else {
            let session_ids = session_events.iter().map(|event| event.id.clone()).collect();
            let imported = tauri::async_runtime::spawn_blocking(move || {
                open_database(&path)?
                    .record_native_listening_sessions(&session_events)
                    .map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| e.to_string())??;
            audio
                .0
                .run_mobile_plugin_async::<()>(
                    "acknowledgePlaybackSessions",
                    HistoryAckArgs { ids: session_ids },
                )
                .await
                .map_err(|e| e.to_string())?;
            imported
        };

        Ok(imported_plays.saturating_add(imported_sessions))
    }
    #[tauri::command]
    pub async fn recently_played_tracks(
        app: AppHandle,
        offset: u32,
    ) -> Result<Vec<LibraryTrack>, String> {
        if offset > 1_000_000 {
            return Err("Invalid playback history offset.".into());
        }
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .recently_played_tracks(100, offset)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn library_stats(app: AppHandle) -> Result<LibraryStats, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .library_stats()
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }

    #[tauri::command]
    pub async fn library_health(app: AppHandle) -> Result<LibraryHealthReport, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?.library_health().map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }

    #[tauri::command]
    pub async fn user_preference(app: AppHandle, key: String) -> Result<Option<String>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .user_preference(&key)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }

    #[tauri::command]
    pub async fn set_user_preference(
        app: AppHandle,
        key: String,
        value: String,
    ) -> Result<(), String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .set_user_preference(&key, &value)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }

    #[tauri::command]
    pub async fn record_listening_session(
        app: AppHandle,
        session_id: String,
        track_id: i64,
        started_at: i64,
        duration_ms: i64,
        completed: bool,
        skipped: bool,
        local_hour: i64,
        source_context: Option<String>,
    ) -> Result<(), String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .record_listening_session(
                    &session_id,
                    track_id,
                    started_at,
                    duration_ms,
                    completed,
                    skipped,
                    local_hour,
                    source_context.as_deref(),
                )
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[derive(Deserialize)]
    struct ArtworkResult {
        data: Option<String>,
    }
    #[derive(Serialize)]
    struct ArtworkArgs {
        uri: String,
    }
    #[tauri::command]
    pub async fn current_artwork(audio: State<'_, Audio>) -> Result<Option<String>, String> {
        let result: ArtworkResult = audio
            .0
            .run_mobile_plugin_async("currentArtwork", ())
            .await
            .map_err(|e| e.to_string())?;
        Ok(result.data)
    }
    #[tauri::command]
    pub async fn track_artwork(
        app: AppHandle,
        audio: State<'_, Audio>,
        id: i64,
    ) -> Result<Option<String>, String> {
        let path = database_path(&app)?;
        let track = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .track_for_playback(id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
        let Some(track) = track else { return Ok(None) };
        let result: ArtworkResult = audio
            .0
            .run_mobile_plugin_async("artwork", ArtworkArgs { uri: track.uri })
            .await
            .map_err(|e| e.to_string())?;
        Ok(result.data)
    }
    #[tauri::command]
    pub async fn toggle_playback(audio: State<'_, Audio>) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("toggle", ())
            .await
            .map_err(|e| e.to_string())
    }
    #[derive(Serialize)]
    struct RepeatModeArgs {
        mode: String,
    }
    #[derive(Serialize)]
    struct ShuffleArgs {
        enabled: bool,
    }
    #[tauri::command]
    pub async fn set_repeat_mode(audio: State<'_, Audio>, mode: String) -> Result<(), String> {
        if !matches!(mode.as_str(), "off" | "all" | "one") {
            return Err("Invalid repeat mode.".into());
        }
        audio
            .0
            .run_mobile_plugin_async("setRepeatMode", RepeatModeArgs { mode })
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn set_shuffle(audio: State<'_, Audio>, enabled: bool) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("setShuffle", ShuffleArgs { enabled })
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn skip_next(audio: State<'_, Audio>) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("skipNext", ())
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn skip_previous(audio: State<'_, Audio>) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("skipPrevious", ())
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn seek_playback(audio: State<'_, Audio>, position_ms: u64) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("seek", SeekArgs { position_ms })
            .await
            .map_err(|e| e.to_string())
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct SleepTimerArgs {
        minutes: Option<u32>,
        end_of_track: bool,
    }
    #[tauri::command]
    pub async fn set_sleep_timer(
        audio: State<'_, Audio>,
        minutes: Option<u32>,
        end_of_track: Option<bool>,
    ) -> Result<(), String> {
        let is_end_of_track = end_of_track.unwrap_or(false);
        if !is_end_of_track {
            match minutes {
                Some(m) if (1..=720).contains(&m) => {}
                _ => return Err("Sleep timer duration must be between 1 and 720 minutes.".into()),
            }
        }
        audio
            .0
            .run_mobile_plugin_async(
                "setSleepTimer",
                SleepTimerArgs {
                    minutes,
                    end_of_track: is_end_of_track,
                },
            )
            .await
            .map_err(|e| e.to_string())
    }
    #[tauri::command]
    pub async fn cancel_sleep_timer(audio: State<'_, Audio>) -> Result<(), String> {
        audio
            .0
            .run_mobile_plugin_async("cancelSleepTimer", ())
            .await
            .map_err(|e| e.to_string())
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct ScanRequest {
        states: Vec<MediaStoreScanState>,
    }
    #[derive(Deserialize)]
    struct ScanResult {
        volumes: Vec<MediaStoreVolumeScan>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct FolderScanResult {
        cancelled: bool,
        source_uri: Option<String>,
        display_name: Option<String>,
        #[serde(default)]
        tracks: Vec<ScannedTrack>,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct FolderGrantState {
        active_uris: Vec<String>,
        completed_uri: Option<String>,
        inactive_sources: Vec<InactiveFolderSourceTracks>,
    }
    #[derive(Default, Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct FolderGrantCleanupResult {
        released_count: u32,
        deferred_count: u32,
        failed_count: u32,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct FolderSourceRemovalResult {
        grant_cleanup: FolderGrantCleanupResult,
    }

    fn database_path(app: &AppHandle) -> Result<PathBuf, String> {
        let directory = app.path().app_data_dir().map_err(|e| e.to_string())?;
        Ok(directory.join("library.sqlite"))
    }
    fn open_database(path: &std::path::Path) -> Result<LibraryDb, String> {
        let parent = path.parent().ok_or("Invalid library database path")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        LibraryDb::open(path).map_err(|e| e.to_string())
    }

    async fn folder_grant_sources(
        path: PathBuf,
    ) -> Result<(Vec<String>, Vec<InactiveFolderSourceTracks>), String> {
        tauri::async_runtime::spawn_blocking(move || {
            let db = open_database(&path)?;
            let active_uris = db
                .active_folder_source_uris()
                .map_err(|error| error.to_string())?;
            let inactive_sources = db
                .inactive_folder_source_tracks()
                .map_err(|error| error.to_string())?;
            Ok((active_uris, inactive_sources))
        })
        .await
        .map_err(|error| error.to_string())?
    }

    async fn request_folder_grant_reconciliation(
        audio: &Audio,
        active_uris: Vec<String>,
        inactive_sources: Vec<InactiveFolderSourceTracks>,
        completed_uri: Option<String>,
    ) -> Result<FolderGrantCleanupResult, String> {
        audio
            .0
            .run_mobile_plugin_async::<FolderGrantCleanupResult>(
                "reconcileFolderGrants",
                FolderGrantState {
                    active_uris,
                    completed_uri,
                    inactive_sources,
                },
            )
            .await
            .map_err(|error| error.to_string())
    }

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
        let path = database_path(&app)?;
        let state_path = path.clone();
        let states = tauri::async_runtime::spawn_blocking(move || {
            open_database(&state_path)?
                .media_store_scan_states()
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
        let scan: AutoScanResult = audio
            .0
            .run_mobile_plugin_async("scanLibraryIfPermitted", ScanRequest { states })
            .await
            .map_err(|e| e.to_string())?;
        if !scan.permitted {
            return Ok(None);
        }
        let count = tauri::async_runtime::spawn_blocking(move || {
            let mut db = open_database(&path)?;
            db.apply_media_store_scans(&scan.volumes)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
        Ok(Some(count))
    }

    #[tauri::command]
    pub async fn scan_library(app: AppHandle, audio: State<'_, Audio>) -> Result<u64, String> {
        let path = database_path(&app)?;
        let state_path = path.clone();
        let states = tauri::async_runtime::spawn_blocking(move || {
            open_database(&state_path)?
                .media_store_scan_states()
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
        let scan: ScanResult = audio
            .0
            .run_mobile_plugin_async("scanLibrary", ScanRequest { states })
            .await
            .map_err(|e| e.to_string())?;
        tauri::async_runtime::spawn_blocking(move || {
            let mut db = open_database(&path)?;
            db.apply_media_store_scans(&scan.volumes)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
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
            if let Ok((active_uris, inactive_sources)) = folder_grant_sources(database_path(&app)?).await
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
        let path = database_path(&app)?;
        let scan_path = path.clone();
        let scan_source_uri = source_uri.clone();
        let imported = tauri::async_runtime::spawn_blocking(move || -> Result<(u64, Vec<String>, Vec<InactiveFolderSourceTracks>), String> {
            let mut db = open_database(&scan_path)?;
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
            Ok(Ok((imported, active_uris, inactive_sources))) => {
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
            Ok(Err(error)) => {
                if let Ok((active_uris, inactive_sources)) = folder_grant_sources(path).await {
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
            Err(error) => {
                if let Ok((active_uris, inactive_sources)) = folder_grant_sources(path).await {
                    let _ = request_folder_grant_reconciliation(
                        &audio,
                        active_uris,
                        inactive_sources,
                        Some(source_uri),
                    )
                    .await;
                }
                Err(error.to_string())
            }
        }
    }

    #[tauri::command]
    pub async fn folder_sources(app: AppHandle) -> Result<Vec<LibraryFolderSource>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .folder_sources()
                .map_err(|error| error.to_string())
        })
        .await
        .map_err(|error| error.to_string())?
    }

    #[tauri::command]
    pub async fn sync_folder_grants(
        app: AppHandle,
        audio: State<'_, Audio>,
    ) -> Result<FolderGrantCleanupResult, String> {
        let (active_uris, inactive_sources) = folder_grant_sources(database_path(&app)?).await?;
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
        let path = database_path(&app)?;
        let (removed_uri, active_uris, inactive_sources) = tauri::async_runtime::spawn_blocking(move || {
            let mut db = open_database(&path)?;
            let removed_uri = db
                .remove_folder_source(source_id)
                .map_err(|error| error.to_string())?;
            let active_uris = db
                .active_folder_source_uris()
                .map_err(|error| error.to_string())?;
            let inactive_sources = db
                .inactive_folder_source_tracks()
                .map_err(|error| error.to_string())?;
            Ok::<_, String>((removed_uri, active_uris, inactive_sources))
        })
        .await
        .map_err(|error| error.to_string())??;
        let Some(removed_uri) = removed_uri else {
            return Err("This folder is no longer registered in the library.".into());
        };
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
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .list_tracks_sorted(100, offset, favorites_only, sort)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn library_albums(app: AppHandle, offset: u32) -> Result<Vec<LibraryAlbum>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .list_albums(100, offset)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn library_artists(
        app: AppHandle,
        offset: u32,
    ) -> Result<Vec<LibraryArtist>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .list_artists(100, offset)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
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
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .album_tracks(&album, artist.as_deref(), 200, offset)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn artist_tracks(
        app: AppHandle,
        artist: String,
        offset: u32,
    ) -> Result<Vec<LibraryTrack>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .artist_tracks(&artist, 200, offset)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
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
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .search_library(&query, offset, include_collections)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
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
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .search_tracks(&query, 50, offset)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn search_albums(app: AppHandle, query: String) -> Result<Vec<LibraryAlbum>, String> {
        if query.chars().count() > 256 {
            return Err("Search is limited to 256 characters".into());
        }
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .search_albums(&query, 12)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn search_artists(
        app: AppHandle,
        query: String,
    ) -> Result<Vec<LibraryArtist>, String> {
        if query.chars().count() > 256 {
            return Err("Search is limited to 256 characters".into());
        }
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .search_artists(&query, 12)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn search_playlists(app: AppHandle, query: String) -> Result<Vec<Playlist>, String> {
        if query.chars().count() > 256 {
            return Err("Search is limited to 256 characters".into());
        }
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .search_playlists(&query, 12)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn set_favorite(app: AppHandle, id: i64, favorite: bool) -> Result<(), String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .set_favorite(id, favorite)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn play_library_track(
        app: AppHandle,
        audio: State<'_, Audio>,
        id: i64,
    ) -> Result<(), String> {
        let path = database_path(&app)?;
        let track = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .track_for_playback(id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??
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
        let path = database_path(&app)?;
        let (tracks, start_index) = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .available_playback_queue_for_ids(&track_ids, start_index)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??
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
        let path = database_path(&app)?;
        let Some((tracks, start_index)) = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .sorted_playback_queue(sort, favorites_only, start_track_id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??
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
        let path = database_path(&app)?;
        let queue = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .search_playback_queue(&query, start_track_id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??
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
        let path = database_path(&app)?;
        let tracks = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .shuffled_playback_queue()
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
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
        let path = database_path(&app)?;
        let tracks = tauri::async_runtime::spawn_blocking(move || -> Result<Vec<ScannedTrack>, String> {
            let db = open_database(&path)?;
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
        .await
        .map_err(|e| e.to_string())??;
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
        let path = database_path(&app)?;
        let track = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .track_for_playback(id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??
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
    pub async fn playlists(app: AppHandle) -> Result<Vec<Playlist>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .list_playlists()
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn playlist_items(
        app: AppHandle,
        playlist_id: i64,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<PlaylistItem>, String> {
        if offset > 1_000_000 || limit == 0 || limit > 100 {
            return Err("Invalid playlist page.".into());
        }
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .list_playlist_items(playlist_id, limit, offset)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn random_playlist_item(
        app: AppHandle,
        playlist_id: i64,
    ) -> Result<Option<i64>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .random_available_playlist_item(playlist_id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn create_playlist(app: AppHandle, name: String) -> Result<i64, String> {
        if name.trim().is_empty() || name.chars().count() > 120 {
            return Err("Enter a name of up to 120 characters.".into());
        }
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .create_playlist(&name)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn rename_playlist(app: AppHandle, id: i64, name: String) -> Result<(), String> {
        if name.trim().is_empty() || name.chars().count() > 120 {
            return Err("Enter a name of up to 120 characters.".into());
        }
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .rename_playlist(id, &name)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn delete_playlist(app: AppHandle, id: i64) -> Result<(), String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .delete_playlist(id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn add_playlist_track(
        app: AppHandle,
        playlist_id: i64,
        track_id: i64,
    ) -> Result<i64, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .append_playlist_track(playlist_id, track_id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn add_playlist_tracks(
        app: AppHandle,
        playlist_id: i64,
        track_ids: Vec<i64>,
    ) -> Result<usize, String> {
        if track_ids.is_empty() || track_ids.len() > 10000 {
            return Err("Invalid playlist tracks.".into());
        }
        if track_ids.iter().any(|&id| id <= 0) {
            return Err("Invalid song in playlist tracks.".into());
        }
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .append_playlist_tracks(playlist_id, &track_ids)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn move_playlist_item(
        app: AppHandle,
        playlist_id: i64,
        item_id: i64,
        down: bool,
    ) -> Result<bool, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .move_playlist_item(playlist_id, item_id, down)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn remove_playlist_item(
        app: AppHandle,
        playlist_id: i64,
        item_id: i64,
    ) -> Result<(), String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .remove_playlist_item(playlist_id, item_id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn track_details(
        app: AppHandle,
        id: i64,
    ) -> Result<Option<TrackDetails>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .track_details(id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }

    #[tauri::command]
    pub async fn update_track_metadata(
        app: AppHandle,
        audio: State<'_, Audio>,
        id: i64,
        metadata: TrackMetadataUpdate,
    ) -> Result<TrackDetails, String> {
        let path = database_path(&app)?;
        let details = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .update_track_metadata(id, &metadata)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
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
        id: i64,
    ) -> Result<(), String> {
        let path = database_path(&app)?;
        let lookup_path = path.clone();
        let details = tauri::async_runtime::spawn_blocking(move || {
            open_database(&lookup_path)?
                .track_details(id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??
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
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .delete_track(id)
                .map_err(|e| e.to_string())?;
            Ok(())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn track_details_by_uri(
        app: AppHandle,
        uri: String,
    ) -> Result<Option<TrackDetails>, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .track_details_by_uri(&uri)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn export_user_data(app: AppHandle) -> Result<UserDataBackup, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .export_user_data()
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn import_user_data(
        app: AppHandle,
        backup: UserDataBackup,
    ) -> Result<ImportSummary, String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            let mut db = open_database(&path)?;
            db.import_user_data(&backup).map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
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
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            let mut db = open_database(&path)?;
            db.clear_playback_history().map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[tauri::command]
    pub async fn rebuild_library_index(app: AppHandle) -> Result<(), String> {
        let path = database_path(&app)?;
        tauri::async_runtime::spawn_blocking(move || {
            let mut db = open_database(&path)?;
            db.rebuild_library_index().map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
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
        let path = database_path(&app)?;
        let active_path = path.clone();
        let active_uris = tauri::async_runtime::spawn_blocking(move || {
            open_database(&active_path)?
                .active_folder_source_uris()
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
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
        tauri::async_runtime::spawn_blocking(move || {
            let mut db = open_database(&path)?;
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
        .await
        .map_err(|e| e.to_string())?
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
        let path = database_path(&app)?;
        let (tracks, unavailable, start_index) = tauri::async_runtime::spawn_blocking(move || {
            open_database(&path)?
                .playlist_queue(playlist_id, start_item_id)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??;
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
        let path = database_path(&app)?;
        let queued = tauri::async_runtime::spawn_blocking(move || {
            let db = open_database(&path)?;
            let result = match kind {
                CollectionKind::Album => db.album_queue(&title, album_artist.as_deref(), start_track_id),
                CollectionKind::Artist => db.artist_queue(&title, start_track_id),
            };
            result.map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())??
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
    pub fn init() -> tauri::plugin::TauriPlugin<Wry> {
        tauri::plugin::Builder::new("audio")
            .setup(|app, api| {
                app.manage(Audio(
                    api.register_android_plugin("app.mote.player", "AudioPlugin")?,
                ));
                app.manage(PlaybackHistorySyncLock(tauri::async_runtime::Mutex::new(())));
                Ok(())
            })
            .build()
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder
        .plugin(audio::init())
        .invoke_handler(tauri::generate_handler![
            audio::choose_audio,
            audio::minimize_app,
            audio::playback_state,
            audio::queue_page,
            audio::select_queue_item,
            audio::remove_queue_item,
            audio::move_queue_item,
            audio::clear_queue,
            audio::set_audio_equalizer,
            audio::sync_playback_history,
            audio::recently_played_tracks,
            audio::library_stats,
            audio::library_health,
            audio::current_artwork,
            audio::track_artwork,
            audio::track_details,
            audio::update_track_metadata,
            audio::delete_track_from_device,
            audio::track_details_by_uri,
            audio::export_user_data,
            audio::import_user_data,
            audio::clear_playback_history,
            audio::rebuild_library_index,
            audio::rescan_registered_folders,
            audio::toggle_playback,
            audio::seek_playback,
            audio::set_sleep_timer,
            audio::cancel_sleep_timer,
            audio::set_repeat_mode,
            audio::set_shuffle,
            audio::skip_next,
            audio::skip_previous,
            audio::auto_sync_library,
            audio::scan_library,
            audio::scan_folder,
            audio::folder_sources,
            audio::sync_folder_grants,
            audio::remove_folder_source,
            audio::library_tracks,
            audio::library_albums,
            audio::library_artists,
            audio::album_tracks,
            audio::artist_tracks,
            audio::search_tracks,
            audio::search_library,
            audio::search_albums,
            audio::search_artists,
            audio::search_playlists,
            audio::set_favorite,
            audio::playlists,
            audio::playlist_items,
            audio::random_playlist_item,
            audio::create_playlist,
            audio::rename_playlist,
            audio::delete_playlist,
            audio::add_playlist_track,
            audio::add_playlist_tracks,
            audio::remove_playlist_item,
            audio::move_playlist_item,
            audio::play_playlist,
            audio::play_library_track,
            audio::play_library_queue,
            audio::play_library_sorted,
            audio::play_search_results,
            audio::play_library_shuffled,
            audio::append_library_track,
            audio::append_library_tracks,
            audio::play_album,
            audio::play_artist,
            audio::user_preference,
            audio::set_user_preference,
            audio::record_listening_session
        ]);
    builder
        .run(tauri::generate_context!())
        .expect("failed to run MOTE");
}

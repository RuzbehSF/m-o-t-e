pub mod library;

#[cfg(any(target_os = "android", test))]
mod artwork_protocol_support {
    use std::collections::{HashMap, VecDeque};
    use std::path::{Path, PathBuf};

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum ArtworkRoute {
        Track { id: i64, size: u32 },
        Current { key: String, size: u32 },
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum CachedArtworkLocation {
        File(PathBuf),
        Missing,
    }

    pub struct ArtworkLocationCache {
        capacity: usize,
        entries: HashMap<String, CachedArtworkLocation>,
        order: VecDeque<String>,
    }

    impl ArtworkLocationCache {
        pub fn new(capacity: usize) -> Self {
            Self {
                capacity: capacity.max(16),
                entries: HashMap::new(),
                order: VecDeque::new(),
            }
        }

        pub fn get(&mut self, key: &str) -> Option<CachedArtworkLocation> {
            let value = self.entries.get(key).cloned()?;
            if let Some(pos) = self.order.iter().position(|k| k == key) {
                self.order.remove(pos);
            }
            self.order.push_back(key.to_owned());
            Some(value)
        }

        pub fn insert(&mut self, key: String, value: CachedArtworkLocation) {
            if let Some(pos) = self.order.iter().position(|k| k == &key) {
                self.order.remove(pos);
            }
            self.entries.insert(key.clone(), value);
            self.order.push_back(key);
            while self.entries.len() > self.capacity {
                if let Some(oldest) = self.order.pop_front() {
                    self.entries.remove(&oldest);
                } else {
                    break;
                }
            }
        }

        pub fn remove(&mut self, key: &str) {
            self.entries.remove(key);
            if let Some(pos) = self.order.iter().position(|k| k == key) {
                self.order.remove(pos);
            }
        }

        pub fn evict_prefix(&mut self, prefix: &str) {
            self.entries.retain(|k, _| !k.starts_with(prefix));
            self.order.retain(|k| !k.starts_with(prefix));
        }

        pub fn clear(&mut self) {
            self.entries.clear();
            self.order.clear();
        }
    }

    pub fn parse_artwork_route(uri: &tauri::http::Uri) -> Option<ArtworkRoute> {
        let path = uri.path().trim_end_matches('/');
        let query = uri.query().unwrap_or_default();
        let mut id: Option<i64> = None;
        let mut key: Option<&str> = None;
        let mut size: u32 = 512;

        for pair in query.split('&').filter(|segment| !segment.is_empty()) {
            let (name, value) = match pair.split_once('=') {
                Some((n, v)) => (n, v),
                None => continue,
            };
            match name {
                "id" => {
                    id = value.parse::<i64>().ok().filter(|&v| v > 0);
                }
                "s" | "size" => {
                    if let Ok(parsed) = value.parse::<u32>() {
                        size = parsed.clamp(96, 512);
                    }
                }
                "k" | "key" => {
                    if !value.is_empty() && value.len() <= 4096 {
                        key = Some(value);
                    }
                }
                _ => {}
            }
        }

        match path {
            "/track" => Some(ArtworkRoute::Track { id: id?, size }),
            "/current" => Some(ArtworkRoute::Current {
                key: key?.to_owned(),
                size,
            }),
            _ => None,
        }
    }

    pub fn is_valid_artwork_cache_file(cache_dir: &Path, candidate: &Path) -> bool {
        let Ok(canon_dir) = std::fs::canonicalize(cache_dir) else {
            return false;
        };
        let Ok(canon_file) = std::fs::canonicalize(candidate) else {
            return false;
        };
        canon_file.starts_with(&canon_dir) && canon_file.is_file()
    }
}

#[cfg(target_os = "android")]
mod audio {
    use crate::artwork_protocol_support::{
        is_valid_artwork_cache_file, parse_artwork_route, ArtworkLocationCache, ArtworkRoute,
        CachedArtworkLocation,
    };
    use crate::library::{
        ImportSummary, InactiveFolderSourceTracks, LibraryAlbum, LibraryArtist, LibraryDb,
        LibraryFolderSource, LibraryHealthReport, LibrarySearchResults, LibraryStats, LibraryTrack,
        MediaStoreScanState, MediaStoreVolumeScan, NativePlaybackSessionEvent, PlaybackEvent,
        Playlist, PlaylistItem, ScannedTrack, TrackDetails, TrackMetadataUpdate, TrackSort,
        UserDataBackup,
    };
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    };
    use tauri::{plugin::PluginHandle, AppHandle, Manager, State, UriSchemeContext, UriSchemeResponder, Wry};

    pub struct Audio(pub PluginHandle<Wry>);
    pub struct PlaybackHistorySyncLock(tauri::async_runtime::Mutex<()>);
    pub struct LibraryDbState {
        writer: Arc<Mutex<Option<LibraryDb>>>,
        readers: Arc<Mutex<Vec<LibraryDb>>>,
        initialized: Arc<AtomicBool>,
        db_path: OnceLock<PathBuf>,
    }
    pub struct ArtworkLocationCacheState {
        cache: Arc<Mutex<ArtworkLocationCache>>,
        cache_dir: OnceLock<PathBuf>,
    }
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
            let imported = with_db(&app, move |db| {
                db.record_playback_events(&events)
                    .map_err(|e| e.to_string())
            })
            .await?;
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
            let imported = with_db(&app, move |db| {
                db.record_native_listening_sessions(&session_events)
                    .map_err(|e| e.to_string())
            })
            .await?;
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
        with_read_db(&app, move |db| {
            db.recently_played_tracks(100, offset)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn library_stats(app: AppHandle) -> Result<LibraryStats, String> {
        with_read_db(&app, move |db| {
            db.library_stats().map_err(|e| e.to_string())
        })
        .await
    }

    #[tauri::command]
    pub async fn library_health(app: AppHandle) -> Result<LibraryHealthReport, String> {
        with_read_db(&app, move |db| {
            db.library_health().map_err(|e| e.to_string())
        })
        .await
    }

    #[tauri::command]
    pub async fn user_preference(app: AppHandle, key: String) -> Result<Option<String>, String> {
        with_read_db(&app, move |db| {
            db.user_preference(&key).map_err(|e| e.to_string())
        })
        .await
    }

    #[tauri::command]
    pub async fn set_user_preference(
        app: AppHandle,
        key: String,
        value: String,
    ) -> Result<(), String> {
        with_db(&app, move |db| {
            db.set_user_preference(&key, &value).map_err(|e| e.to_string())
        })
        .await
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
        with_db(&app, move |db| {
            db.record_listening_session(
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
    }
    #[derive(Deserialize)]
    struct ArtworkPathResult {
        path: Option<String>,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct ArtworkArgs {
        uri: String,
        max_size: Option<u32>,
    }
    #[tauri::command]
    pub async fn track_artwork(
        app: AppHandle,
        audio: State<'_, Audio>,
        id: i64,
        max_size: Option<u32>,
    ) -> Result<Option<String>, String> {
        let track = with_read_db(&app, move |db| {
            db.track_for_playback(id).map_err(|e| e.to_string())
        })
        .await?;
        let Some(track) = track else { return Ok(None) };
        #[derive(Deserialize)]
        struct LegacyArtworkResult {
            data: Option<String>,
        }
        let result: LegacyArtworkResult = audio
            .0
            .run_mobile_plugin_async("artwork", ArtworkArgs { uri: track.uri, max_size })
            .await
            .map_err(|e| e.to_string())?;
        Ok(result.data)
    }
    #[tauri::command]
    pub async fn current_artwork(audio: State<'_, Audio>) -> Result<Option<String>, String> {
        #[derive(Deserialize)]
        struct LegacyArtworkResult {
            data: Option<String>,
        }
        let result: LegacyArtworkResult = audio
            .0
            .run_mobile_plugin_async("currentArtwork", ())
            .await
            .map_err(|e| e.to_string())?;
        Ok(result.data)
    }

    fn http_cors_response(status: tauri::http::StatusCode, content_type: Option<&str>, body: Vec<u8>) -> tauri::http::Response<Vec<u8>> {
        let mut builder = tauri::http::Response::builder()
            .status(status)
            .header("Access-Control-Allow-Origin", "*")
            .header("Access-Control-Allow-Methods", "GET, OPTIONS")
            .header("Cross-Origin-Resource-Policy", "cross-origin");
        if let Some(ct) = content_type {
            builder = builder.header("Content-Type", ct);
        }
        builder
            .body(body)
            .unwrap_or_else(|_| tauri::http::Response::new(Vec::new()))
    }

    fn read_artwork_bytes_if_valid(cache_dir: &std::path::Path, candidate: &std::path::Path) -> Option<Vec<u8>> {
        if !is_valid_artwork_cache_file(cache_dir, candidate) {
            return None;
        }
        std::fs::read(candidate).ok().filter(|bytes| !bytes.is_empty())
    }

    fn artwork_cache_dir(app: &AppHandle) -> Option<PathBuf> {
        let state = app.state::<ArtworkLocationCacheState>();
        if let Some(dir) = state.cache_dir.get() {
            return Some(dir.clone());
        }
        let dir = app.path().app_cache_dir().ok()?.join("artwork-cache");
        let _ = state.cache_dir.set(dir.clone());
        Some(dir)
    }

    fn invalidate_artwork_cache(app: &AppHandle) {
        if let Ok(mut cache) = app.state::<ArtworkLocationCacheState>().cache.lock() {
            cache.clear();
        }
    }

    async fn resolve_artwork_bytes(app: &AppHandle, route: ArtworkRoute) -> Option<Vec<u8>> {
        let cache_dir = artwork_cache_dir(app)?;
        let (cache_key, size) = match &route {
            ArtworkRoute::Track { id, size } => (format!("track:{id}:{size}"), *size),
            ArtworkRoute::Current { key, size } => (format!("current:{key}:{size}"), *size),
        };
        let cache_state = app.state::<ArtworkLocationCacheState>().cache.clone();

        let cached = {
            cache_state
                .lock()
                .ok()
                .and_then(|mut cache| cache.get(&cache_key))
        };

        if let Some(entry) = cached {
            match entry {
                CachedArtworkLocation::Missing => return None,
                CachedArtworkLocation::File(path) => {
                    let dir = cache_dir.clone();
                    let read_path = path.clone();
                    if let Ok(Some(bytes)) =
                        tauri::async_runtime::spawn_blocking(move || read_artwork_bytes_if_valid(&dir, &read_path))
                            .await
                    {
                        return Some(bytes);
                    }
                    if let Ok(mut cache) = cache_state.lock() {
                        cache.remove(&cache_key);
                    }
                }
            }
        }

        let audio = app.state::<Audio>();
        let resolved_path: Option<String> = match route {
            ArtworkRoute::Track { id, .. } => {
                let track = with_read_db(app, move |db| {
                    db.track_for_playback(id).map_err(|e| e.to_string())
                })
                .await
                .ok()
                .flatten()?;
                audio
                    .0
                    .run_mobile_plugin_async::<ArtworkPathResult>(
                        "artworkPath",
                        ArtworkArgs {
                            uri: track.uri,
                            max_size: Some(size),
                        },
                    )
                    .await
                    .ok()
                    .and_then(|res| res.path)
            }
            ArtworkRoute::Current { .. } => audio
                .0
                .run_mobile_plugin_async::<ArtworkPathResult>("currentArtworkPath", ())
                .await
                .ok()
                .and_then(|res| res.path),
        };

        let Some(path_str) = resolved_path else {
            if let Ok(mut cache) = cache_state.lock() {
                cache.insert(cache_key, CachedArtworkLocation::Missing);
            }
            return None;
        };

        let candidate = PathBuf::from(path_str);
        let dir = cache_dir.clone();
        let read_path = candidate.clone();
        let bytes = tauri::async_runtime::spawn_blocking(move || read_artwork_bytes_if_valid(&dir, &read_path))
            .await
            .ok()
            .flatten();

        if let Some(data) = bytes {
            if let Ok(mut cache) = cache_state.lock() {
                cache.insert(cache_key, CachedArtworkLocation::File(candidate));
            }
            Some(data)
        } else {
            None
        }
    }

    pub fn artwork_protocol(
        ctx: UriSchemeContext<'_, Wry>,
        request: tauri::http::Request<Vec<u8>>,
        responder: UriSchemeResponder,
    ) {
        let method = request.method().clone();
        if method == tauri::http::Method::OPTIONS {
            responder.respond(http_cors_response(tauri::http::StatusCode::NO_CONTENT, None, Vec::new()));
            return;
        }
        if method != tauri::http::Method::GET {
            responder.respond(http_cors_response(tauri::http::StatusCode::METHOD_NOT_ALLOWED, None, Vec::new()));
            return;
        }
        let Some(route) = parse_artwork_route(request.uri()) else {
            responder.respond(http_cors_response(tauri::http::StatusCode::BAD_REQUEST, None, Vec::new()));
            return;
        };
        let app = ctx.app_handle().clone();
        tauri::async_runtime::spawn(async move {
            match resolve_artwork_bytes(&app, route).await {
                Some(bytes) => {
                    responder.respond(http_cors_response(tauri::http::StatusCode::OK, Some("image/jpeg"), bytes));
                }
                None => {
                    responder.respond(http_cors_response(tauri::http::StatusCode::NOT_FOUND, None, Vec::new()));
                }
            }
        });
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
        let state = app.state::<LibraryDbState>();
        if let Some(path) = state.db_path.get() {
            return Ok(path.clone());
        }
        let directory = app.path().app_data_dir().map_err(|e| e.to_string())?;
        let path = directory.join("library.sqlite");
        let _ = state.db_path.set(path.clone());
        Ok(path)
    }
    fn open_database(path: &std::path::Path) -> Result<LibraryDb, String> {
        let parent = path.parent().ok_or("Invalid library database path")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        LibraryDb::open(path).map_err(|e| e.to_string())
    }
    struct ReaderPoolGuard {
        readers: Arc<Mutex<Vec<LibraryDb>>>,
        conn: Option<LibraryDb>,
    }

    impl Drop for ReaderPoolGuard {
        fn drop(&mut self) {
            if let Some(db) = self.conn.take() {
                if let Ok(mut pool) = self.readers.lock() {
                    if pool.len() < 4 {
                        pool.push(db);
                    }
                }
            }
        }
    }

    fn ensure_db_initialized(state: &LibraryDbState, path: &std::path::Path) -> Result<(), String> {
        if state.initialized.load(Ordering::Acquire) {
            return Ok(());
        }
        let mut guard = state
            .writer
            .lock()
            .map_err(|_| "Library database lock poisoned".to_string())?;
        if guard.is_none() {
            *guard = Some(open_database(path)?);
        }
        state.initialized.store(true, Ordering::Release);
        Ok(())
    }

    async fn with_db<T: Send + 'static>(
        app: &AppHandle,
        f: impl FnOnce(&mut LibraryDb) -> Result<T, String> + Send + 'static,
    ) -> Result<T, String> {
        let path = database_path(app)?;
        let state = app.state::<LibraryDbState>();
        let writer = state.writer.clone();
        let initialized = state.initialized.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let mut guard = writer
                .lock()
                .map_err(|_| "Library database lock poisoned".to_string())?;
            if guard.is_none() {
                *guard = Some(open_database(&path)?);
            }
            initialized.store(true, Ordering::Release);
            let db = guard.as_mut().expect("database initialized above");
            f(db)
        })
        .await
        .map_err(|e| e.to_string())?
    }

    async fn with_read_db<T: Send + 'static>(
        app: &AppHandle,
        f: impl FnOnce(&LibraryDb) -> Result<T, String> + Send + 'static,
    ) -> Result<T, String> {
        let path = database_path(app)?;
        let app_clone = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let state = app_clone.state::<LibraryDbState>();
            ensure_db_initialized(&state, &path)?;
            let pooled = state
                .readers
                .lock()
                .map_err(|_| "Library reader pool lock poisoned".to_string())?
                .pop();
            let db = match pooled {
                Some(db) => db,
                None => LibraryDb::open_read_only(&path).map_err(|e| e.to_string())?,
            };
            let guard = ReaderPoolGuard {
                readers: state.readers.clone(),
                conn: Some(db),
            };
            f(guard.conn.as_ref().expect("reader connection present"))
        })
        .await
        .map_err(|e| e.to_string())?
    }

    async fn folder_grant_sources(
        app: &AppHandle,
    ) -> Result<(Vec<String>, Vec<InactiveFolderSourceTracks>), String> {
        with_read_db(app, move |db| {
            let active_uris = db
                .active_folder_source_uris()
                .map_err(|error| error.to_string())?;
            let inactive_sources = db
                .inactive_folder_source_tracks()
                .map_err(|error| error.to_string())?;
            Ok((active_uris, inactive_sources))
        })
        .await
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
    pub async fn playlists(app: AppHandle) -> Result<Vec<Playlist>, String> {
        with_read_db(&app, move |db| {
            db.list_playlists().map_err(|e| e.to_string())
        })
        .await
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
        with_read_db(&app, move |db| {
            db.list_playlist_items(playlist_id, limit, offset)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn random_playlist_item(
        app: AppHandle,
        playlist_id: i64,
    ) -> Result<Option<i64>, String> {
        with_read_db(&app, move |db| {
            db.random_available_playlist_item(playlist_id)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn create_playlist(app: AppHandle, name: String) -> Result<i64, String> {
        if name.trim().is_empty() || name.chars().count() > 120 {
            return Err("Enter a name of up to 120 characters.".into());
        }
        with_db(&app, move |db| {
            db.create_playlist(&name).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn rename_playlist(app: AppHandle, id: i64, name: String) -> Result<(), String> {
        if name.trim().is_empty() || name.chars().count() > 120 {
            return Err("Enter a name of up to 120 characters.".into());
        }
        with_db(&app, move |db| {
            db.rename_playlist(id, &name).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn delete_playlist(app: AppHandle, id: i64) -> Result<(), String> {
        with_db(&app, move |db| {
            db.delete_playlist(id).map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn add_playlist_track(
        app: AppHandle,
        playlist_id: i64,
        track_id: i64,
    ) -> Result<i64, String> {
        with_db(&app, move |db| {
            db.append_playlist_track(playlist_id, track_id)
                .map_err(|e| e.to_string())
        })
        .await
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
        with_db(&app, move |db| {
            db.append_playlist_tracks(playlist_id, &track_ids)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn move_playlist_item(
        app: AppHandle,
        playlist_id: i64,
        item_id: i64,
        down: bool,
    ) -> Result<bool, String> {
        with_db(&app, move |db| {
            db.move_playlist_item(playlist_id, item_id, down)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn remove_playlist_item(
        app: AppHandle,
        playlist_id: i64,
        item_id: i64,
    ) -> Result<(), String> {
        with_db(&app, move |db| {
            db.remove_playlist_item(playlist_id, item_id)
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[tauri::command]
    pub async fn track_details(
        app: AppHandle,
        id: i64,
    ) -> Result<Option<TrackDetails>, String> {
        with_read_db(&app, move |db| {
            db.track_details(id).map_err(|e| e.to_string())
        })
        .await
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
    pub fn init() -> tauri::plugin::TauriPlugin<Wry> {
        tauri::plugin::Builder::new("audio")
            .setup(|app, api| {
                app.manage(Audio(
                    api.register_android_plugin("app.mote.player", "AudioPlugin")?,
                ));
                app.manage(PlaybackHistorySyncLock(tauri::async_runtime::Mutex::new(())));
                app.manage(LibraryDbState {
                    writer: Arc::new(Mutex::new(None)),
                    readers: Arc::new(Mutex::new(Vec::new())),
                    initialized: Arc::new(AtomicBool::new(false)),
                    db_path: OnceLock::new(),
                });
                app.manage(ArtworkLocationCacheState {
                    cache: Arc::new(Mutex::new(ArtworkLocationCache::new(512))),
                    cache_dir: OnceLock::new(),
                });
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
        .register_asynchronous_uri_scheme_protocol("moteart", audio::artwork_protocol)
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

#[cfg(test)]
mod tests {
    use super::artwork_protocol_support::{
        is_valid_artwork_cache_file, parse_artwork_route, ArtworkLocationCache, ArtworkRoute,
        CachedArtworkLocation,
    };
    use std::path::PathBuf;

    #[test]
    fn parses_valid_moteart_routes_and_clamps_sizes() {
        let track_uri: tauri::http::Uri = "moteart://localhost/track?id=42&s=40&v=2".parse().unwrap();
        assert_eq!(
            parse_artwork_route(&track_uri),
            Some(ArtworkRoute::Track { id: 42, size: 96 })
        );

        let high_uri: tauri::http::Uri = "moteart://localhost/track?id=42&size=1200".parse().unwrap();
        assert_eq!(
            parse_artwork_route(&high_uri),
            Some(ArtworkRoute::Track { id: 42, size: 512 })
        );

        let cur_uri: tauri::http::Uri = "moteart://localhost/current?k=content%3A%2F%2Fmedia%2F1&s=200".parse().unwrap();
        assert_eq!(
            parse_artwork_route(&cur_uri),
            Some(ArtworkRoute::Current {
                key: "content%3A%2F%2Fmedia%2F1".into(),
                size: 200
            })
        );

        let invalid_id: tauri::http::Uri = "moteart://localhost/track?id=-5".parse().unwrap();
        assert_eq!(parse_artwork_route(&invalid_id), None);

        let unknown_path: tauri::http::Uri = "moteart://localhost/etc/passwd".parse().unwrap();
        assert_eq!(parse_artwork_route(&unknown_path), None);
    }

    #[test]
    fn artwork_location_cache_evicts_lru_and_prefixes() {
        let mut cache = ArtworkLocationCache::new(16);
        for i in 0..20 {
            cache.insert(
                format!("track:{i}:160"),
                CachedArtworkLocation::File(PathBuf::from(format!("/tmp/{i}.jpg"))),
            );
        }
        assert!(cache.get("track:0:160").is_none());
        assert!(cache.get("track:19:160").is_some());

        cache.insert("track:99:160".into(), CachedArtworkLocation::Missing);
        cache.insert("track:99:512".into(), CachedArtworkLocation::Missing);
        cache.evict_prefix("track:99:");
        assert!(cache.get("track:99:160").is_none());
        assert!(cache.get("track:99:512").is_none());

        cache.remove("track:19:160");
        assert!(cache.get("track:19:160").is_none());
        cache.clear();
        assert!(cache.get("track:18:160").is_none());
    }

    #[test]
    fn path_containment_blocks_directory_traversal() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("mote-art-guard-{nonce}"));
        let cache_dir = base.join("artwork-cache");
        std::fs::create_dir_all(&cache_dir).unwrap();
        let good = cache_dir.join("abc.jpg");
        std::fs::write(&good, b"jpg").unwrap();
        let outside = base.join("secret.txt");
        std::fs::write(&outside, b"no").unwrap();

        assert!(is_valid_artwork_cache_file(&cache_dir, &good));
        assert!(!is_valid_artwork_cache_file(&cache_dir, &outside));
        assert!(!is_valid_artwork_cache_file(
            &cache_dir,
            &cache_dir.join("..").join("secret.txt")
        ));

        let _ = std::fs::remove_dir_all(&base);
    }
}

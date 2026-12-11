use crate::library::{
    LibraryHealthReport, LibraryStats, LibraryTrack, NativePlaybackSessionEvent, PlaybackEvent,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use super::db_pool::{with_db, with_read_db};
use super::{Audio, PlaybackHistorySyncLock};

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

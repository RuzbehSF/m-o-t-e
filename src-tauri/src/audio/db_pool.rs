use crate::library::{InactiveFolderSourceTracks, LibraryDb, ScannedTrack};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{atomic::Ordering, Arc, Mutex};
use tauri::{AppHandle, Manager};

use super::{Audio, LibraryDbState};

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub(super) struct ScanRequest {
        pub(super) states: Vec<crate::library::MediaStoreScanState>,
    }
    #[derive(Deserialize)]
    pub(super) struct ScanResult {
        pub(super) volumes: Vec<crate::library::MediaStoreVolumeScan>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    pub(super) struct FolderScanResult {
        pub(super) cancelled: bool,
        pub(super) source_uri: Option<String>,
        pub(super) display_name: Option<String>,
        #[serde(default)]
        pub(super) tracks: Vec<ScannedTrack>,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub(super) struct FolderGrantState {
        pub(super) active_uris: Vec<String>,
        pub(super) completed_uri: Option<String>,
        pub(super) inactive_sources: Vec<InactiveFolderSourceTracks>,
    }
    #[derive(Default, Deserialize, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct FolderGrantCleanupResult {
        pub(super) released_count: u32,
        pub(super) deferred_count: u32,
        pub(super) failed_count: u32,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct FolderSourceRemovalResult {
        pub(super) grant_cleanup: FolderGrantCleanupResult,
    }

    pub(super) fn database_path(app: &AppHandle) -> Result<PathBuf, String> {
        let state = app.state::<LibraryDbState>();
        if let Some(path) = state.db_path.get() {
            return Ok(path.clone());
        }
        let directory = app.path().app_data_dir().map_err(|e| e.to_string())?;
        let path = directory.join("library.sqlite");
        let _ = state.db_path.set(path.clone());
        Ok(path)
    }
    pub(super) fn open_database(path: &std::path::Path) -> Result<LibraryDb, String> {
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

    pub(super) async fn with_db<T: Send + 'static>(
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

    pub(super) async fn with_read_db<T: Send + 'static>(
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

    pub(super) async fn folder_grant_sources(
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

    pub(super) async fn request_folder_grant_reconciliation(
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

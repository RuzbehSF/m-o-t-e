use crate::library::{Playlist, PlaylistItem, TrackDetails};
use tauri::AppHandle;

use super::db_pool::{with_db, with_read_db};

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


use crate::artwork_protocol_support::{
    is_valid_artwork_cache_file, parse_artwork_route, ArtworkRoute, CachedArtworkLocation,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State, UriSchemeContext, UriSchemeResponder, Wry};

use super::db_pool::with_read_db;
use super::{ArtworkLocationCacheState, Audio};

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

    pub(super) fn invalidate_artwork_cache(app: &AppHandle) {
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

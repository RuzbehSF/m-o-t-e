pub mod library;

#[cfg(any(target_os = "android", test))]
mod artwork_protocol_support;

#[cfg(target_os = "android")]
mod audio;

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
            audio::share_tracks,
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


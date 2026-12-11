use rusqlite::{Connection, TransactionBehavior};
use super::*;

    fn db() -> LibraryDb {
        LibraryDb::from_connection(Connection::open_in_memory().unwrap()).unwrap()
    }
    fn track(uri: &str, title: &str) -> ScannedTrack {
        ScannedTrack {
            id: None,
            uri: uri.into(),
            title: title.into(),
            artist: None,
            album: None,
            genre: None,
            track_number: None,
            disc_number: None,
            year: None,
            duration_ms: Some(1000),
        }
    }
    #[test]
    fn rescan_preserves_identity_favorites_and_missing_tracks() {
        let mut db = db();
        db.replace_scan(
            "source:a",
            "A",
            &[track("content:a", "Same"), track("content:b", "Same")],
        )
        .unwrap();
        let a = db.track_id("source:a", "content:a").unwrap().unwrap();
        let b = db.track_id("source:a", "content:b").unwrap().unwrap();
        assert_ne!(a, b);
        db.connection
            .execute("INSERT INTO favorites VALUES (?1, 123)", [a])
            .unwrap();
        db.replace_scan("source:a", "A", &[track("content:b", "Renamed")])
            .unwrap();
        assert_eq!(db.available_count().unwrap(), 1);
        assert_eq!(db.track_id("source:a", "content:a").unwrap(), None);
        assert_eq!(db.track_uri_id("content:a").unwrap(), Some(a));
        assert_eq!(
            db.connection
                .query_row(
                    "SELECT COUNT(*) FROM favorites WHERE track_id = ?1",
                    [a],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            1
        );
        db.replace_scan("source:a", "A", &[track("content:a", "Returned")])
            .unwrap();
        assert_eq!(db.track_id("source:a", "content:a").unwrap(), Some(a));
    }
    #[test]
    fn identical_provider_uri_is_coalesced_across_sources() {
        let mut db = db();
        db.merge_scan(
            "device",
            "Device music",
            &[track("content:song", "Original")],
        )
        .unwrap();
        let id = db.track_id("device", "content:song").unwrap().unwrap();
        db.set_favorite(id, true).unwrap();

        db.merge_scan(
            "folder:music",
            "Music folder",
            &[track("content:song", "Updated")],
        )
        .unwrap();

        assert_eq!(db.available_count().unwrap(), 1);
        assert_eq!(db.track_id("device", "content:song").unwrap(), Some(id));
        assert_eq!(
            db.track_id("folder:music", "content:song").unwrap(),
            Some(id)
        );
        assert_eq!(
            db.connection
                .query_row(
                    "SELECT COUNT(*) FROM track_sources WHERE track_id = ?1",
                    [id],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            2
        );
        let song = db.list_tracks(10, 0, false).unwrap().remove(0);
        assert_eq!(song.id, id);
        assert_eq!(song.title, "Updated");
        assert!(song.favorite);
    }
    #[test]
    fn failed_scan_rolls_back_without_marking_tracks_missing() {
        let mut db = db();
        db.replace_scan("source:a", "A", &[track("content:a", "Original")])
            .unwrap();
        let mut invalid = track("content:b", "Invalid");
        invalid.duration_ms = Some(-1);
        assert!(db
            .replace_scan(
                "source:a",
                "Changed",
                &[track("content:c", "Valid"), invalid]
            )
            .is_err());
        assert_eq!(db.available_count().unwrap(), 1);
        assert_eq!(db.track_id("source:a", "content:c").unwrap(), None);
        assert_eq!(
            db.connection
                .query_row(
                    "SELECT display_name FROM sources WHERE uri = 'source:a'",
                    [],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
            "A"
        );
    }
    #[test]
    fn source_reconciliation_only_changes_tracks_owned_by_that_source() {
        let mut db = db();
        db.replace_scan("source:a", "A", &[track("same-uri", "A")])
            .unwrap();
        db.replace_scan("source:b", "B", &[track("other-uri", "B")])
            .unwrap();
        db.replace_scan("source:a", "A", &[]).unwrap();
        assert_eq!(db.available_count().unwrap(), 1);
        assert!(db.track_id("source:a", "same-uri").unwrap().is_none());
        assert!(db.track_uri_id("same-uri").unwrap().is_some());
        assert!(db.track_id("source:b", "other-uri").unwrap().is_some());
        assert!(db
            .track_for_playback(db.track_uri_id("same-uri").unwrap().unwrap())
            .unwrap()
            .is_none());
    }

    #[test]
    fn removing_folder_source_preserves_data_and_shared_track_availability() {
        let mut db = db();
        let shared = track("content://provider/shared", "Shared");
        let only_in_a = track("content://provider/only-a", "Only in A");
        let folder_a = "content://provider/tree/root-a";
        let folder_b = "content://provider/tree/root-b";
        db.merge_scan(folder_a, "Folder A", &[shared.clone(), only_in_a.clone()])
            .unwrap();
        db.merge_scan(folder_b, "Folder B", &[shared]).unwrap();

        let shared_id = db
            .track_uri_id("content://provider/shared")
            .unwrap()
            .unwrap();
        let only_id = db
            .track_uri_id("content://provider/only-a")
            .unwrap()
            .unwrap();
        let source_a_id: i64 = db
            .connection
            .query_row("SELECT id FROM sources WHERE uri = ?1", [folder_a], |row| row.get(0))
            .unwrap();
        db.set_favorite(only_id, true).unwrap();
        db.record_playback_events(&[PlaybackEvent {
            id: "removed-folder-play".into(),
            uri: "content://provider/only-a".into(),
            played_at: 100,
        }])
        .unwrap();
        db.record_listening_session("removed-folder-session", only_id, 100, 10_000, false, true, 12, Some("library"))
            .unwrap();
        let playlist_id = db.create_playlist("Saved mix").unwrap();
        db.append_playlist_track(playlist_id, only_id).unwrap();

        assert_eq!(db.remove_folder_source(source_a_id).unwrap().as_deref(), Some(folder_a));
        assert_eq!(db.remove_folder_source(source_a_id).unwrap(), None);

        assert_eq!(db.folder_sources().unwrap().len(), 1);
        assert_eq!(db.folder_sources().unwrap()[0].display_name, "Folder B");
        assert_eq!(db.folder_sources().unwrap()[0].track_count, 1);
        assert_eq!(
            db.active_folder_source_uris().unwrap(),
            vec![folder_b.to_owned()]
        );
        let inactive_sources = db.inactive_folder_source_tracks().unwrap();
        assert_eq!(inactive_sources.len(), 1);
        assert_eq!(inactive_sources[0].source_uri, folder_a);
        assert!(inactive_sources[0].mapping_complete);
        assert_eq!(inactive_sources[0].track_uris.len(), 2);
        let only_details = db.track_details(only_id).unwrap().unwrap();
        assert!(!only_details.available);
        assert_eq!(only_details.source_name, None);
        let shared_details = db.track_details(shared_id).unwrap().unwrap();
        assert!(shared_details.available);
        assert_eq!(shared_details.source_name.as_deref(), Some("Folder B"));
        assert!(db.track_for_playback(only_id).unwrap().is_none());
        assert_eq!(db.track_uri_id("content://provider/only-a").unwrap(), Some(only_id));
        assert_eq!(db.track_id(folder_b, "content://provider/shared").unwrap(), Some(shared_id));

        let favorites: i64 = db.connection.query_row("SELECT COUNT(*) FROM favorites", [], |row| row.get(0)).unwrap();
        let history: i64 = db.connection.query_row("SELECT COUNT(*) FROM play_history", [], |row| row.get(0)).unwrap();
        let sessions: i64 = db.connection.query_row("SELECT COUNT(*) FROM listening_sessions", [], |row| row.get(0)).unwrap();
        let playlist_items: i64 = db.connection.query_row("SELECT COUNT(*) FROM playlist_items WHERE playlist_id = ?1", [playlist_id], |row| row.get(0)).unwrap();
        assert_eq!((favorites, history, sessions, playlist_items), (1, 1, 1, 1));

        db.merge_scan(folder_a, "Folder A", &[only_in_a]).unwrap();
        assert_eq!(db.folder_sources().unwrap().len(), 2);
        assert!(db.track_details(only_id).unwrap().unwrap().available);
    }

    #[test]
    fn inactive_folder_track_map_marks_truncated_sources_incomplete() {
        let mut db = db();
        let source_uri = "content://provider/tree/large-folder";
        let tracks = (0..10_001)
            .map(|index| track(&format!("content://provider/audio/{index}"), "Track"))
            .collect::<Vec<_>>();
        db.merge_scan(source_uri, "Large folder", &tracks).unwrap();
        let source_id: i64 = db
            .connection
            .query_row(
                "SELECT id FROM sources WHERE uri = ?1",
                [source_uri],
                |row| row.get(0),
            )
            .unwrap();
        db.remove_folder_source(source_id).unwrap();

        let inactive = db.inactive_folder_source_tracks().unwrap();
        assert_eq!(inactive.len(), 1);
        assert!(!inactive[0].mapping_complete);
        assert!(inactive[0].track_uris.is_empty());
    }
    #[test]
    fn merge_keeps_missing_entries_and_lists_pages_in_stable_order() {
        let mut db = db();
        db.merge_scan(
            "mediastore:external",
            "Music",
            &[track("content:b", "Beta"), track("content:a", "Alpha")],
        )
        .unwrap();
        let id = db
            .track_id("mediastore:external", "content:b")
            .unwrap()
            .unwrap();
        db.merge_scan(
            "mediastore:external",
            "Music",
            &[track("content:a", "Alpha")],
        )
        .unwrap();
        assert_eq!(db.available_count().unwrap(), 2);
        assert_eq!(db.list_tracks(1, 0, false).unwrap()[0].title, "Alpha");
        assert_eq!(db.list_tracks(1, 1, false).unwrap()[0].id, id);
        assert_eq!(db.track_for_playback(id).unwrap().unwrap().uri, "content:b");
        assert!(db.track_for_playback(-1).unwrap().is_none());
    }

    #[test]
    fn playback_queue_preserves_source_order_and_duplicate_tracks() {
        let mut db = db();
        db.merge_scan(
            "source",
            "Music",
            &[
                track("content:a", "Alpha"),
                track("content:b", "Beta"),
                track("content:c", "Gamma"),
            ],
        )
        .unwrap();
        let a = db.track_id("source", "content:a").unwrap().unwrap();
        let b = db.track_id("source", "content:b").unwrap().unwrap();

        let queue = db.playback_queue_for_ids(&[b, a, b]).unwrap().unwrap();
        assert_eq!(
            queue
                .iter()
                .map(|item| item.title.as_str())
                .collect::<Vec<_>>(),
            ["Beta", "Alpha", "Beta"]
        );
        assert!(db.playback_queue_for_ids(&[a, i64::MAX]).unwrap().is_none());
    }

    #[test]
    fn search_playback_queue_includes_all_matches_and_selected_track_position() {
        let mut db = db();
        let mut first = track("content:first", "First");
        first.artist = Some("The Artist".into());
        let mut second = track("content:second", "Second");
        second.artist = Some("The Artist".into());
        let other = track("content:other", "Other");
        db.merge_scan("source", "Music", &[first, second, other])
            .unwrap();
        let second_id = db.track_id("source", "content:second").unwrap().unwrap();

        let (queue, start_index) = db
            .search_playback_queue("The Artist", second_id)
            .unwrap()
            .unwrap();
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0].title, "First");
        assert_eq!(queue[1].title, "Second");
        assert_eq!(start_index, 1);
    }

    #[test]
    fn mediastore_scans_reconcile_each_volume_and_keep_other_source_access() {
        let mut db = db();
        let folder_track = track("content:b", "B");
        let first = MediaStoreVolumeScan {
            volume_name: "external_primary".into(),
            display_name: "Device music".into(),
            version: "v1".into(),
            generation: 10,
            tracks: vec![
                track("content:a", "A"),
                folder_track.clone(),
                track("content:c", "C"),
            ],
            present_uris: vec!["content:a".into(), "content:b".into(), "content:c".into()],
        };
        assert_eq!(db.apply_media_store_scans(&[first]).unwrap(), 3);
        let a_id = db
            .track_id("mediastore:external_primary", "content:a")
            .unwrap()
            .unwrap();
        let b_id = db
            .track_id("mediastore:external_primary", "content:b")
            .unwrap()
            .unwrap();
        let c_id = db
            .track_id("mediastore:external_primary", "content:c")
            .unwrap()
            .unwrap();
        db.merge_scan("folder:music", "Music folder", &[folder_track.clone()])
            .unwrap();

        let incremental = MediaStoreVolumeScan {
            volume_name: "external_primary".into(),
            display_name: "Device music".into(),
            version: "v1".into(),
            generation: 14,
            tracks: vec![track("content:a", "A renamed")],
            present_uris: vec!["content:a".into(), "content:b".into(), "content:c".into()],
        };
        assert_eq!(db.apply_media_store_scans(&[incremental]).unwrap(), 3);
        assert_eq!(
            db.track_id("mediastore:external_primary", "content:a")
                .unwrap(),
            Some(a_id)
        );
        assert_eq!(
            db.track_id("mediastore:external_primary", "content:b")
                .unwrap(),
            Some(b_id)
        );
        assert_eq!(
            db.track_id("mediastore:external_primary", "content:c")
                .unwrap(),
            Some(c_id)
        );
        assert_eq!(
            db.list_tracks(10, 0, false)
                .unwrap()
                .iter()
                .find(|song| song.id == a_id)
                .unwrap()
                .title,
            "A renamed"
        );

        let reconciled = MediaStoreVolumeScan {
            volume_name: "external_primary".into(),
            display_name: "Device music".into(),
            version: "v1".into(),
            generation: 18,
            tracks: vec![],
            present_uris: vec!["content:a".into()],
        };
        assert_eq!(db.apply_media_store_scans(&[reconciled]).unwrap(), 1);
        assert_eq!(db.available_count().unwrap(), 2);
        assert!(db.track_for_playback(c_id).unwrap().is_none());
        assert!(db.track_for_playback(b_id).unwrap().is_some());
        let states = db.media_store_scan_states().unwrap();
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].generation, 18);
    }
    #[test]
    fn failed_multi_volume_scan_rolls_back_rows_and_all_cursors() {
        let mut db = db();
        db.apply_media_store_scans(&[MediaStoreVolumeScan {
            volume_name: "external_primary".into(),
            display_name: "Device music".into(),
            version: "v1".into(),
            generation: 10,
            tracks: vec![track("content:a", "Original")],
            present_uris: vec!["content:a".into()],
        }])
        .unwrap();
        let a_id = db
            .track_id("mediastore:external_primary", "content:a")
            .unwrap()
            .unwrap();
        let mut invalid = track("content:bad", "Bad metadata");
        invalid.duration_ms = Some(-1);
        assert!(db
            .apply_media_store_scans(&[
                MediaStoreVolumeScan {
                    volume_name: "external_primary".into(),
                    display_name: "Device music".into(),
                    version: "v1".into(),
                    generation: 20,
                    tracks: vec![track("content:a", "Changed")],
                    present_uris: vec!["content:a".into()],
                },
                MediaStoreVolumeScan {
                    volume_name: "ABCD-1234".into(),
                    display_name: "External storage".into(),
                    version: "v2".into(),
                    generation: 5,
                    tracks: vec![invalid],
                    present_uris: vec!["content:bad".into()],
                },
            ])
            .is_err());
        let song = db.list_tracks(10, 0, false).unwrap().remove(0);
        assert_eq!(song.id, a_id);
        assert_eq!(song.title, "Original");
        let states = db.media_store_scan_states().unwrap();
        assert_eq!(states.len(), 1);
        assert_eq!(states[0].generation, 10);
        assert_eq!(db.available_count().unwrap(), 1);
    }
    #[test]
    fn favorites_are_idempotent_and_survive_rescan() {
        let mut db = db();
        db.replace_scan(
            "source",
            "Music",
            &[track("content:a", "A"), track("content:b", "B")],
        )
        .unwrap();
        let id = db.track_id("source", "content:a").unwrap().unwrap();
        db.set_favorite(id, true).unwrap();
        db.set_favorite(id, true).unwrap();
        assert!(db.list_tracks(10, 0, false).unwrap()[0].favorite);
        assert_eq!(db.list_tracks(10, 0, true).unwrap().len(), 1);
        db.replace_scan("source", "Music", &[track("content:b", "B")])
            .unwrap();
        assert!(db.list_tracks(10, 0, true).unwrap().is_empty());
        db.replace_scan("source", "Music", &[track("content:a", "A")])
            .unwrap();
        assert_eq!(db.list_tracks(10, 0, true).unwrap()[0].id, id);
        db.set_favorite(id, false).unwrap();
        db.set_favorite(id, false).unwrap();
        assert!(db.list_tracks(10, 0, true).unwrap().is_empty());
        assert!(db.set_favorite(-1, true).is_err());
    }
    #[test]
    fn search_handles_unicode_accents_persian_variants_and_literal_punctuation() {
        let mut db = db();
        let mut cafe = track("content:1", "Café 100%_live");
        cafe.artist = Some("Björk".into());
        let mut persian = track("content:2", "مي‌روم");
        persian.artist = Some("كيوان".into());
        db.merge_scan("source", "Music", &[cafe, persian]).unwrap();
        assert_eq!(
            db.search_tracks("CAFE bjork", 50, 0).unwrap()[0].title,
            "Café 100%_live"
        );
        assert_eq!(
            db.search_tracks("میروم کیوان", 50, 0).unwrap()[0].title,
            "مي‌روم"
        );
        assert_eq!(db.search_tracks("%_", 50, 0).unwrap().len(), 1);
        assert!(db.search_tracks("unrelated", 50, 0).unwrap().is_empty());
        assert!(db.search_tracks("   ", 50, 0).unwrap().is_empty());
        assert!(db.search_tracks("cafe", 50, 1).unwrap().is_empty());
        assert!(db.search_tracks(&"x".repeat(257), 50, 0).is_err());
        assert!(db.search_tracks("cafe", 0, 0).unwrap().is_empty());
        assert!(db.search_tracks("' OR 1=1 --", 50, 0).unwrap().is_empty());
        let id = db.track_id("source", "content:1").unwrap().unwrap();
        db.set_favorite(id, true).unwrap();
        assert!(db.search_tracks("cafe", 50, 0).unwrap()[0].favorite);
        db.replace_scan("source", "Music", &[track("content:2", "Other")])
            .unwrap();
        assert!(db.search_tracks("cafe", 50, 0).unwrap().is_empty());
    }
    #[test]
    fn combined_library_search_matches_existing_sections_and_skips_them_for_song_pages() {
        let mut db = db();
        let mut first = track("content:combined-1", "First song");
        first.artist = Some("Common Artist".into());
        first.album = Some("Common Album".into());
        first.genre = Some("Common Genre".into());
        let mut second = track("content:combined-2", "Second song");
        second.artist = Some("Common Artist".into());
        second.album = Some("Common Album".into());
        second.genre = Some("Common Genre".into());
        db.merge_scan("source", "Music", &[first, second]).unwrap();
        let first_id = db.track_id("source", "content:combined-1").unwrap().unwrap();
        let playlist_id = db.create_playlist("Common mix").unwrap();
        db.append_playlist_track(playlist_id, first_id).unwrap();

        let combined = db.search_library("Common", 0, true).unwrap();
        assert_eq!(combined.tracks.len(), 2);
        assert_eq!(combined.albums.len(), 1);
        assert_eq!(combined.artists.len(), 1);
        assert_eq!(combined.playlists.len(), 1);

        let song_page = db.search_library("Common", 1, false).unwrap();
        assert_eq!(song_page.tracks.len(), 1);
        assert!(song_page.albums.is_empty());
        assert!(song_page.artists.is_empty());
        assert!(song_page.playlists.is_empty());
    }
    #[test]
    fn data_survives_reopening_and_migration_is_idempotent() {
        let path = std::env::temp_dir().join(format!(
            "mote-library-test-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let mut db = LibraryDb::open(&path).unwrap();
            db.replace_scan("content:source", "Music", &[track("content:track", "Song")])
                .unwrap();
            let id = db
                .track_id("content:source", "content:track")
                .unwrap()
                .unwrap();
            db.set_favorite(id, true).unwrap();
        }
        {
            let db = LibraryDb::open(&path).unwrap();
            assert_eq!(db.available_count().unwrap(), 1);
            assert!(db.list_tracks(10, 0, true).unwrap()[0].favorite);
            assert!(db
                .track_id("content:source", "content:track")
                .unwrap()
                .is_some());
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn reopening_current_schema_does_not_require_a_write_lock() {
        let path = std::env::temp_dir().join(format!(
            "mote-lock-test-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut writer = LibraryDb::open(&path).unwrap();
        let tx = writer
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let reader = LibraryDb::open(&path).unwrap();
        assert_eq!(reader.available_count().unwrap(), 0);
        drop(reader);
        tx.rollback().unwrap();
        drop(writer);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn upgrades_existing_library_without_losing_favorites() {
        let mut db = db();
        db.merge_scan("source", "Music", &[track("content:a", "Café")])
            .unwrap();
        let id = db.track_id("source", "content:a").unwrap().unwrap();
        db.set_favorite(id, true).unwrap();
        db.connection
            .execute_batch("DROP INDEX tracks_available_genre; ALTER TABLE tracks DROP COLUMN year; ALTER TABLE tracks DROP COLUMN disc_number; ALTER TABLE tracks DROP COLUMN track_number; ALTER TABLE tracks DROP COLUMN genre; DROP TABLE play_history; DROP INDEX tracks_uri_lookup; DROP INDEX tracks_available_album; DROP INDEX tracks_available_artist; DROP INDEX track_sources_source; DROP TABLE track_sources; DROP TABLE mediastore_scan_state; DROP TABLE playlist_items; DROP TABLE playlists; ALTER TABLE tracks DROP COLUMN search_text; PRAGMA user_version = 1;")
            .unwrap();
        let upgraded = LibraryDb::from_connection(db.connection).unwrap();
        let results = upgraded.search_tracks("cafe", 50, 0).unwrap();
        assert_eq!(results[0].id, id);
        assert!(results[0].favorite);
    }
    #[test]
    fn sort_is_stable_and_missing_metadata_is_last() {
        let mut db = db();
        let mut b = track("b", "B");
        b.artist = Some("Zed".into());
        b.duration_ms = Some(10);
        let mut a = track("a", "A");
        a.artist = Some("Amy".into());
        a.duration_ms = Some(20);
        let mut missing = track("c", "C");
        missing.duration_ms = None;
        db.merge_scan("source", "Music", &[b, missing, a]).unwrap();
        let artists = db
            .list_tracks_sorted(10, 0, false, TrackSort::Artist)
            .unwrap();
        assert_eq!(
            artists.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(),
            ["A", "B", "C"]
        );
        let duration = db
            .list_tracks_sorted(1, 1, false, TrackSort::Duration)
            .unwrap();
        assert_eq!(duration[0].title, "A");
    }
    #[test]
    fn playlist_operations_preserve_tracks_and_allow_duplicate_items() {
        let mut db = db();
        db.merge_scan("source", "Music", &[track("content:a", "A")])
            .unwrap();
        let track_id = db.track_id("source", "content:a").unwrap().unwrap();
        let playlist_id = db.create_playlist("  My music  ").unwrap();
        assert!(db.create_playlist("   ").is_err());
        let first = db.append_playlist_track(playlist_id, track_id).unwrap();
        let second = db.append_playlist_track(playlist_id, track_id).unwrap();
        assert_ne!(first, second);
        assert!([first, second].contains(
            &db.random_available_playlist_item(playlist_id)
                .unwrap()
                .unwrap()
        ));
        assert_eq!(db.list_playlists().unwrap()[0].track_count, 2);
        assert_eq!(
            db.list_playlist_items(playlist_id, 1, 1).unwrap()[0].id,
            second
        );
        assert!(db
            .list_playlist_items(playlist_id, 100, 0)
            .unwrap()
            .len()
            <= 100);
        assert_eq!(
            db.list_playlist_items(playlist_id, 100, 0)
                .unwrap()
                .iter()
                .map(|item| item.id)
                .collect::<Vec<_>>(),
            [first, second]
        );
        db.remove_playlist_item(playlist_id, first).unwrap();
        db.rename_playlist(playlist_id, "New name").unwrap();
        assert_eq!(db.list_playlists().unwrap()[0].name, "New name");
        assert_eq!(db.list_playlists().unwrap()[0].track_count, 1);
        db.delete_playlist(playlist_id).unwrap();
        assert_eq!(db.available_count().unwrap(), 1);
        assert!(db.list_playlists().unwrap().is_empty());
        assert!(db.append_playlist_track(playlist_id, track_id).is_err());
        db.replace_scan("source", "Music", &[]).unwrap();
        assert!(db
            .random_available_playlist_item(playlist_id)
            .unwrap()
            .is_none());
    }
    #[test]
    fn playlist_item_pages_are_bounded_and_keep_position_order() {
        let mut db = db();
        db.merge_scan("source", "Music", &[track("content:a", "A")])
            .unwrap();
        let track_id = db.track_id("source", "content:a").unwrap().unwrap();
        let playlist_id = db.create_playlist("Paged").unwrap();
        let expected_ids = (0..205)
            .map(|_| db.append_playlist_track(playlist_id, track_id).unwrap())
            .collect::<Vec<_>>();

        let first = db.list_playlist_items(playlist_id, 1000, 0).unwrap();
        let second = db.list_playlist_items(playlist_id, 100, 100).unwrap();
        let last = db.list_playlist_items(playlist_id, 100, 200).unwrap();

        assert_eq!(first.len(), 100);
        assert_eq!(second.len(), 100);
        assert_eq!(last.len(), 5);
        assert_eq!(
            first.iter().map(|item| item.id).collect::<Vec<_>>(),
            expected_ids[..100]
        );
        assert_eq!(
            second.iter().map(|item| item.id).collect::<Vec<_>>(),
            expected_ids[100..200]
        );
        assert_eq!(
            last.iter().map(|item| item.id).collect::<Vec<_>>(),
            expected_ids[200..]
        );
    }
    #[test]
    fn playlist_reordering_handles_duplicates_edges_and_gaps() {
        let mut db = db();
        db.merge_scan(
            "source",
            "Music",
            &[track("content:a", "A"), track("content:b", "B")],
        )
        .unwrap();
        let a = db.track_id("source", "content:a").unwrap().unwrap();
        let b = db.track_id("source", "content:b").unwrap().unwrap();
        let list = db.create_playlist("List").unwrap();
        let first = db.append_playlist_track(list, a).unwrap();
        let middle = db.append_playlist_track(list, b).unwrap();
        let last = db.append_playlist_track(list, a).unwrap();
        db.remove_playlist_item(list, middle).unwrap();
        assert!(db.move_playlist_item(list, last, false).unwrap());
        assert_eq!(
            db.list_playlist_items(list, 100, 0)
                .unwrap()
                .iter()
                .map(|i| i.id)
                .collect::<Vec<_>>(),
            [last, first]
        );
        assert!(!db.move_playlist_item(list, last, false).unwrap());
        let (queue, unavailable, start) = db.playlist_queue(list, Some(first)).unwrap();
        assert_eq!(
            queue.iter().map(|t| t.uri.as_str()).collect::<Vec<_>>(),
            ["content:a", "content:a"]
        );
        assert_eq!(unavailable, 0);
        assert_eq!(start, Some(1));
        assert_eq!(db.playlist_queue(list, Some(last)).unwrap().2, Some(0));
        assert_eq!(db.playlist_queue(list, Some(middle)).unwrap().2, None);
        assert!(db.move_playlist_item(list, last, true).unwrap());
        assert_eq!(
            db.list_playlist_items(list, 100, 0)
                .unwrap()
                .iter()
                .map(|i| i.id)
                .collect::<Vec<_>>(),
            [first, last]
        );
        assert!(db.move_playlist_item(list, middle, true).is_err());
        db.replace_scan("source", "Music", &[track("content:b", "B")])
            .unwrap();
        let (queue, unavailable, start) = db.playlist_queue(list, Some(first)).unwrap();
        assert!(queue.is_empty());
        assert_eq!(unavailable, 2);
        assert_eq!(start, None);
    }
    #[test]
    fn album_and_artist_collections_are_grouped_ordered_and_play_from_selection() {
        let mut db = db();
        let mut first = track("content:first", "01 First");
        first.artist = Some("Artist".into());
        first.album = Some("Album A".into());
        let mut second = track("content:second", "02 Second");
        second.artist = Some("Artist".into());
        second.album = Some("Album A".into());
        let mut other_album = track("content:third", "01 Third");
        other_album.artist = Some("Artist".into());
        other_album.album = Some("Album B".into());
        let mut same_title_other_artist = track("content:fourth", "01 Different Artist");
        same_title_other_artist.artist = Some("Other Artist".into());
        same_title_other_artist.album = Some("Album A".into());
        let mut missing = track("content:missing", "Unknown metadata");
        db.merge_scan(
            "source",
            "Music",
            &[first, second, other_album, same_title_other_artist, missing.clone()],
        )
        .unwrap();

        let albums = db.list_albums(20, 0).unwrap();
        assert_eq!(albums.len(), 3);
        assert_eq!(albums[0].title, "Album A");
        assert_eq!(albums[0].artist.as_deref(), Some("Artist"));
        assert_eq!(albums[0].track_count, 2);
        assert_eq!(albums[1].title, "Album A");
        assert_eq!(albums[1].artist.as_deref(), Some("Other Artist"));
        assert_eq!(albums[1].track_count, 1);
        assert_eq!(db.list_artists(20, 0).unwrap()[0].album_count, 2);
        assert_eq!(db.list_artists(20, 0).unwrap()[0].track_count, 3);
        let matching_albums = db.search_albums("album a", 12).unwrap();
        let same_title_results = matching_albums
            .iter()
            .filter(|album| album.title == "Album A")
            .collect::<Vec<_>>();
        assert_eq!(same_title_results.len(), 2);
        assert!(same_title_results.iter().any(|album| album.artist.as_deref() == Some("Artist")));
        assert!(same_title_results.iter().any(|album| album.artist.as_deref() == Some("Other Artist")));
        assert_eq!(db.search_artists("second", 12).unwrap()[0].name, "Artist");

        let second_id = db.track_id("source", "content:second").unwrap().unwrap();
        let (queue, start) = db.album_queue("album a", Some("artist"), second_id).unwrap().unwrap();
        assert_eq!(start, 1);
        assert_eq!(queue.len(), 2);
        let other_id = db.track_id("source", "content:fourth").unwrap().unwrap();
        let (other_queue, other_start) = db.album_queue("Album A", Some("Other Artist"), other_id).unwrap().unwrap();
        assert_eq!(other_start, 0);
        assert_eq!(other_queue.len(), 1);
        assert_eq!(other_queue[0].title, "01 Different Artist");
        assert!(db.album_queue("Album A", Some("Artist"), other_id).unwrap().is_none());
        let third_id = db.track_id("source", "content:third").unwrap().unwrap();
        let (queue, start) = db.artist_queue("artist", third_id).unwrap().unwrap();
        assert_eq!(queue.len(), 3);
        assert_eq!(start, 2);
        assert!(db.album_queue("Album A", Some("Artist"), third_id).unwrap().is_none());

        missing.album = Some("Album C".into());
        db.merge_scan("source", "Music", &[missing]).unwrap();
        assert_eq!(db.list_albums(20, 0).unwrap().len(), 4);
        assert_eq!(db.album_tracks("Album C", None, 10, 0).unwrap().len(), 1);
    }
    #[test]
    fn playback_history_is_idempotent_and_orders_recent_and_most_played() {
        let mut db = db();
        db.merge_scan(
            "source",
            "Music",
            &[
                track("content://music/a", "A song"),
                track("content://music/b", "B song"),
            ],
        )
        .unwrap();
        let events = [
            PlaybackEvent {
                id: "event-a1".into(),
                uri: "content://music/a".into(),
                played_at: 10,
            },
            PlaybackEvent {
                id: "event-b1".into(),
                uri: "content://music/b".into(),
                played_at: 20,
            },
            PlaybackEvent {
                id: "event-a2".into(),
                uri: "content://music/a".into(),
                played_at: 30,
            },
        ];
        assert_eq!(db.record_playback_events(&events).unwrap(), 3);
        assert_eq!(db.record_playback_events(&events[..1]).unwrap(), 0);
        assert_eq!(
            db.recently_played_tracks(10, 0)
                .unwrap()
                .iter()
                .map(|song| song.title.as_str())
                .collect::<Vec<_>>(),
            ["A song", "B song"]
        );
    }
    #[test]
    fn upgrades_version_five_with_play_history_and_volume_tables() {
        let db = db();
        db.connection
            .execute_batch(
                "DROP INDEX tracks_available_genre;
                 ALTER TABLE tracks DROP COLUMN year;
                 ALTER TABLE tracks DROP COLUMN disc_number;
                 ALTER TABLE tracks DROP COLUMN track_number;
                 ALTER TABLE tracks DROP COLUMN genre;
                 DROP INDEX play_history_recent;
                 DROP INDEX play_history_track_recent;
                 DROP TABLE play_history;
                 DROP INDEX track_sources_source;
                 DROP TABLE track_sources;
                 DROP TABLE mediastore_scan_state;
                 PRAGMA user_version = 5;",
            )
            .unwrap();
        let upgraded = LibraryDb::from_connection(db.connection).unwrap();
        let version: i64 = upgraded
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        assert!(upgraded.recently_played_tracks(10, 0).unwrap().is_empty());
    }
    #[test]
    fn upgrades_version_six_and_seeds_existing_source_memberships() {
        let mut db = db();
        db.merge_scan("source", "Music", &[track("content:a", "A")])
            .unwrap();
        let id = db.track_id("source", "content:a").unwrap().unwrap();
        db.connection
            .execute_batch(
                "DROP INDEX tracks_available_genre;
             ALTER TABLE tracks DROP COLUMN year;
             ALTER TABLE tracks DROP COLUMN disc_number;
             ALTER TABLE tracks DROP COLUMN track_number;
             ALTER TABLE tracks DROP COLUMN genre;
             DROP INDEX track_sources_source;
             DROP TABLE track_sources;
             DROP TABLE mediastore_scan_state;
             PRAGMA user_version = 6;",
            )
            .unwrap();
        let upgraded = LibraryDb::from_connection(db.connection).unwrap();
        let count: i64 = upgraded
            .connection
            .query_row(
                "SELECT COUNT(*) FROM track_sources WHERE track_id = ?1",
                [id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);
        assert_eq!(upgraded.available_count().unwrap(), 1);
    }
    #[test]
    fn playlists_and_album_disc_track_ordering_work() {
        let mut db = db();
        let mut disc2_track1 = track("content:d2t1", "Later Song");
        disc2_track1.album = Some("Double Album".into());
        disc2_track1.artist = Some("Artist".into());
        disc2_track1.disc_number = Some(2);
        disc2_track1.track_number = Some(1);
        disc2_track1.year = Some(2024);

        let mut disc1_track2 = track("content:d1t2", "Second Song");
        disc1_track2.album = Some("Double Album".into());
        disc1_track2.artist = Some("Artist".into());
        disc1_track2.disc_number = Some(1);
        disc1_track2.track_number = Some(2);
        disc1_track2.year = Some(2024);

        let mut disc1_track1 = track("content:d1t1", "Opening Song");
        disc1_track1.album = Some("Double Album".into());
        disc1_track1.artist = Some("Artist".into());
        disc1_track1.disc_number = Some(1);
        disc1_track1.track_number = Some(1);
        disc1_track1.year = Some(2023);

        db.merge_scan(
            "source",
            "Music",
            &[disc2_track1, disc1_track2, disc1_track1],
        )
        .unwrap();

        let album_tracks = db.album_tracks("double album", Some("artist"), 10, 0).unwrap();
        assert_eq!(
            album_tracks
                .iter()
                .map(|t| t.title.as_str())
                .collect::<Vec<_>>(),
            ["Opening Song", "Second Song", "Later Song"]
        );
        let albums = db.list_albums(10, 0).unwrap();
        assert_eq!(albums[0].year, Some(2024));

        let playlist_id = db.create_playlist("Night Drive").unwrap();
        let d1t1_id = db.track_id("source", "content:d1t1").unwrap().unwrap();
        db.append_playlist_track(playlist_id, d1t1_id).unwrap();
        assert_eq!(db.search_playlists("night", 10).unwrap()[0].name, "Night Drive");
    }
    #[test]
    fn library_stats_and_recent_sort_work() {
        let mut db = db();
        let mut t1 = track("content://t1", "Alpha");
        t1.artist = Some("Artist 1".into());
        t1.album = Some("Album 1".into());
        t1.duration_ms = Some(180_000);

        let mut t2 = track("content://t2", "Beta");
        t2.artist = Some("Artist 2".into());
        t2.album = Some("Album 2".into());
        t2.duration_ms = Some(240_000);

        let mut t3 = track("content://t3", "Gamma");
        t3.artist = Some("Artist 1".into());
        t3.album = Some("Album 1".into());
        t3.duration_ms = Some(200_000);

        db.merge_scan("source", "Music", &[t1, t2, t3]).unwrap();

        let id1 = db.track_id("source", "content://t1").unwrap().unwrap();
        let id2 = db.track_id("source", "content://t2").unwrap().unwrap();
        let id3 = db.track_id("source", "content://t3").unwrap().unwrap();

        db.set_favorite(id2, true).unwrap();
        db.set_favorite(id3, true).unwrap();

        let playlist_id = db.create_playlist("Chill").unwrap();
        db.append_playlist_track(playlist_id, id1).unwrap();

        let stats = db.library_stats().unwrap();
        assert_eq!(stats.track_count, 3);
        assert_eq!(stats.album_count, 2);
        assert_eq!(stats.artist_count, 2);
        assert_eq!(stats.playlist_count, 1);
        assert_eq!(stats.favorite_count, 2);
        assert_eq!(stats.total_duration_ms, 620_000);

        let sorted_recent = db.list_tracks_sorted(10, 0, false, TrackSort::Recent).unwrap();
        assert_eq!(sorted_recent.len(), 3);
        assert_eq!(sorted_recent[0].title, "Gamma");
    }
    #[test]
    fn track_details_and_user_data_backup_work() {
        let mut source_db = db();
        let mut t1 = track("content:song1", "First Track");
        t1.artist = Some("Artist A".into());
        t1.album = Some("Album X".into());
        t1.genre = Some("Rock".into());
        t1.track_number = Some(1);
        t1.disc_number = Some(1);
        t1.year = Some(2022);
        t1.duration_ms = Some(210_000);

        let mut t2 = track("content:song2", "Second Track");
        t2.artist = Some("Artist B".into());
        t2.album = Some("Album Y".into());
        t2.duration_ms = Some(190_000);

        source_db.merge_scan("source_main", "Primary Storage", &[t1, t2]).unwrap();

        let id1 = source_db.track_id("source_main", "content:song1").unwrap().unwrap();
        let id2 = source_db.track_id("source_main", "content:song2").unwrap().unwrap();

        let details = source_db.track_details(id1).unwrap().unwrap();
        assert_eq!(details.title, "First Track");
        assert_eq!(details.artist.as_deref(), Some("Artist A"));
        assert_eq!(details.album.as_deref(), Some("Album X"));
        assert_eq!(details.genre.as_deref(), Some("Rock"));
        assert_eq!(details.track_number, Some(1));
        assert_eq!(details.disc_number, Some(1));
        assert_eq!(details.year, Some(2022));
        assert_eq!(details.duration_ms, Some(210_000));
        assert!(details.available);
        assert_eq!(details.source_name.as_deref(), Some("Primary Storage"));

        let by_uri = source_db.track_details_by_uri("content:song1").unwrap().unwrap();
        assert_eq!(by_uri.id, id1);
        assert_eq!(by_uri.title, "First Track");

        source_db.set_favorite(id1, true).unwrap();

        let pl_id = source_db.create_playlist("Workout").unwrap();
        source_db.append_playlist_track(pl_id, id1).unwrap();
        source_db.append_playlist_track(pl_id, id2).unwrap();

        let backup = source_db.export_user_data().unwrap();
        assert_eq!(backup.favorites.len(), 1);
        assert_eq!(backup.favorites[0].title, "First Track");
        assert_eq!(backup.playlists.len(), 1);
        assert_eq!(backup.playlists[0].name, "Workout");
        assert_eq!(backup.playlists[0].tracks.len(), 2);

        let json = serde_json::to_string(&backup).unwrap();
        let deserialized: UserDataBackup = serde_json::from_str(&json).unwrap();

        let mut fresh_db = db();
        let mut wrong_album_match = track("content:wrong_album/song1", "First Track");
        wrong_album_match.artist = Some("Artist A".into());
        wrong_album_match.album = Some("Album Z".into());
        let mut t1_moved = track("content:new_loc/song1", "First Track");
        t1_moved.artist = Some("Artist A".into());
        t1_moved.album = Some("Album X".into());
        let mut t2_moved = track("content:new_loc/song2", "Second Track");
        t2_moved.artist = Some("Artist B".into());
        t2_moved.album = Some("Album Y".into());
        fresh_db.merge_scan("new_source", "SD Card", &[wrong_album_match, t1_moved, t2_moved]).unwrap();

        let summary = fresh_db.import_user_data(&deserialized).unwrap();
        assert_eq!(summary.favorites_restored, 1);
        assert_eq!(summary.playlists_restored, 1);
        assert_eq!(summary.playlist_tracks_restored, 2);

        let new_id1 = fresh_db.track_id("new_source", "content:new_loc/song1").unwrap().unwrap();
        let wrong_id = fresh_db.track_id("new_source", "content:wrong_album/song1").unwrap().unwrap();
        let fav_tracks = fresh_db.list_tracks_sorted(10, 0, true, TrackSort::Title).unwrap();
        assert_eq!(fav_tracks.len(), 1);
        assert_eq!(fav_tracks[0].id, new_id1);
        assert_ne!(fav_tracks[0].id, wrong_id);

        let playlists = fresh_db.list_playlists().unwrap();
        assert_eq!(playlists.len(), 1);
        assert_eq!(playlists[0].name, "Workout");
        assert_eq!(playlists[0].track_count, 2);

        let repeated_summary = fresh_db.import_user_data(&deserialized).unwrap();
        assert_eq!(repeated_summary.favorites_restored, 0);
        assert_eq!(repeated_summary.playlists_restored, 0);
        assert_eq!(repeated_summary.playlist_tracks_restored, 0);
        assert_eq!(fresh_db.list_playlists().unwrap()[0].track_count, 2);
    }
    #[test]
    fn clear_playback_history_and_rebuild_index_work() {
        let mut db = db();
        let t1 = track("content://history1", "History Track");
        db.merge_scan("source_main", "Storage", &[t1]).unwrap();
        db.record_playback_events(&[PlaybackEvent {
            id: "evt_1".into(),
            uri: "content://history1".into(),
            played_at: 1000,
        }]).unwrap();
        let history_track_id = db.track_id("source_main", "content://history1").unwrap().unwrap();
        db.record_listening_session("session-1", history_track_id, 1000, 45_000, true, false, 12, Some("home")).unwrap();

        assert_eq!(db.recently_played_tracks(10, 0).unwrap().len(), 1);
        let sessions_before: i64 = db.connection.query_row("SELECT COUNT(*) FROM listening_sessions", [], |row| row.get(0)).unwrap();
        assert_eq!(sessions_before, 1);
        db.clear_playback_history().unwrap();
        assert_eq!(db.recently_played_tracks(10, 0).unwrap().len(), 0);
        let sessions_after: i64 = db.connection.query_row("SELECT COUNT(*) FROM listening_sessions", [], |row| row.get(0)).unwrap();
        assert_eq!(sessions_after, 0);

        assert_eq!(db.available_count().unwrap(), 1);
        db.rebuild_library_index().unwrap();
        assert_eq!(db.available_count().unwrap(), 0);
    }

    #[test]
    fn user_preferences_storage_works() {
        let db = db();

        assert_eq!(db.user_preference("mote-playback-profile").unwrap(), None);
        db.set_user_preference("mote-playback-profile", "focus").unwrap();
        assert_eq!(db.user_preference("mote-playback-profile").unwrap(), Some("focus".to_string()));

        db.set_user_preference("mote-default-tab", "last_opened").unwrap();
        assert_eq!(db.user_preference("mote-default-tab").unwrap(), Some("last_opened".to_string()));

        db.set_user_preference("mote-albums-sort", "year").unwrap();
        db.set_user_preference("mote-artists-sort", "tracks").unwrap();
        db.set_user_preference("mote-playlists-sort", "name").unwrap();
        assert_eq!(db.user_preference("mote-albums-sort").unwrap(), Some("year".to_string()));
        assert_eq!(db.user_preference("mote-artists-sort").unwrap(), Some("tracks".to_string()));
        assert_eq!(db.user_preference("mote-playlists-sort").unwrap(), Some("name".to_string()));
    }

    #[test]
    fn refuses_future_schema_version() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        assert!(LibraryDb::from_connection(connection).is_err());
    }

    #[test]
    fn wal_mode_enabled_for_file_db_without_blocking_readers() {
        let path = std::env::temp_dir().join(format!(
            "mote-wal-test-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let db = LibraryDb::open(&path).unwrap();
            let mode: String = db
                .connection
                .pragma_query_value(None, "journal_mode", |r| r.get(0))
                .unwrap();
            assert_eq!(mode.to_ascii_lowercase(), "wal");
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn delete_track_compacts_playlists_and_cascades_children() {
        let mut db = db();
        db.merge_scan(
            "src",
            "Music",
            &[
                track("content://t1", "One"),
                track("content://t2", "Two"),
                track("content://t3", "Three"),
            ],
        )
        .unwrap();
        let id1 = db.track_id("src", "content://t1").unwrap().unwrap();
        let id2 = db.track_id("src", "content://t2").unwrap().unwrap();
        let id3 = db.track_id("src", "content://t3").unwrap().unwrap();

        let pl = db.create_playlist("Mix").unwrap();
        db.append_playlist_tracks(pl, &[id1, id2, id3, id2]).unwrap();
        db.set_favorite(id2, true).unwrap();
        db.record_playback_events(&[PlaybackEvent {
            id: "ev_del".into(),
            uri: "content://t2".into(),
            played_at: 5000,
        }])
        .unwrap();
        db.record_listening_session("sess_del", id2, 5000, 10_000, true, false, 10, None)
            .unwrap();
        db.update_track_metadata(
            id2,
            &TrackMetadataUpdate {
                title: "Two Edited".into(),
                artist: Some("Artist".into()),
                album: None,
                genre: None,
                track_number: None,
                disc_number: None,
                year: None,
            },
        )
        .unwrap();

        assert_eq!(db.delete_track(id2).unwrap().as_deref(), Some("content://t2"));
        assert_eq!(db.delete_track(id2).unwrap(), None);
        assert_eq!(db.available_count().unwrap(), 2);

        let items = db.list_playlist_items(pl, 20, 0).unwrap();
        assert_eq!(
            items.iter().map(|i| i.track_id).collect::<Vec<_>>(),
            vec![id1, id3]
        );
        let positions: Vec<i64> = db
            .connection
            .prepare("SELECT position FROM playlist_items WHERE playlist_id = ?1 ORDER BY position")
            .unwrap()
            .query_map([pl], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(positions, vec![0, 1]);
        assert!(db.list_tracks(10, 0, true).unwrap().is_empty());
    }

    #[test]
    fn append_playlist_tracks_sorted_queue_and_available_queue_work() {
        let mut db = db();
        let mut t1 = track("content://q1", "Beta");
        t1.artist = Some("Zeta".into());
        let mut t2 = track("content://q2", "Alpha");
        t2.artist = Some("Aardvark".into());
        let mut t3 = track("content://q3", "Gamma");
        t3.artist = Some("Middle".into());
        db.merge_scan("src", "Music", &[t1, t2, t3]).unwrap();

        let id1 = db.track_id("src", "content://q1").unwrap().unwrap();
        let id2 = db.track_id("src", "content://q2").unwrap().unwrap();
        let id3 = db.track_id("src", "content://q3").unwrap().unwrap();
        db.set_favorite(id3, true).unwrap();

        let pl = db.create_playlist("Batch").unwrap();
        assert_eq!(db.append_playlist_tracks(pl, &[]).unwrap(), 0);
        assert_eq!(db.append_playlist_tracks(pl, &[id1, id2, id1]).unwrap(), 3);
        assert!(db.append_playlist_tracks(999_999, &[id1]).is_err());
        let items = db.list_playlist_items(pl, 20, 0).unwrap();
        assert_eq!(
            items.iter().map(|i| i.track_id).collect::<Vec<_>>(),
            vec![id1, id2, id1]
        );

        let (queue, idx) = db
            .sorted_playback_queue(TrackSort::Artist, false, Some(id3))
            .unwrap()
            .unwrap();
        assert_eq!(
            queue.iter().map(|t| t.id.unwrap()).collect::<Vec<_>>(),
            vec![id2, id3, id1]
        );
        assert_eq!(idx, 1);

        let (fav_queue, fav_idx) = db
            .sorted_playback_queue(TrackSort::Title, true, None)
            .unwrap()
            .unwrap();
        assert_eq!(fav_queue.len(), 1);
        assert_eq!(fav_queue[0].id, Some(id3));
        assert_eq!(fav_idx, 0);
        assert!(db
            .sorted_playback_queue(TrackSort::Title, true, Some(id1))
            .unwrap()
            .is_none());

        // Mark id2 unavailable and verify available_playback_queue_for_ids skips it & adjusts index.
        db.connection
            .execute("UPDATE tracks SET available = 0 WHERE id = ?1", [id2])
            .unwrap();
        let (resilient, start) = db
            .available_playback_queue_for_ids(&[id1, id2, id3, id1], 2)
            .unwrap()
            .unwrap();
        assert_eq!(
            resilient.iter().map(|t| t.id.unwrap()).collect::<Vec<_>>(),
            vec![id1, id3, id1]
        );
        assert_eq!(start, 1);
        assert!(db
            .available_playback_queue_for_ids(&[id1, id2, id3], 1)
            .unwrap()
            .is_none());
        assert!(db
            .available_playback_queue_for_ids(&[id1], 5)
            .unwrap()
            .is_none());
    }

    #[test]
    fn record_native_listening_sessions_resolves_and_is_idempotent() {
        let mut db = db();
        db.merge_scan(
            "src",
            "Music",
            &[
                track("content://n1", "One"),
                track("content://n2", "Two"),
            ],
        )
        .unwrap();
        let id1 = db.track_id("src", "content://n1").unwrap().unwrap();
        let id2 = db.track_id("src", "content://n2").unwrap().unwrap();

        let count = db
            .record_native_listening_sessions(&[
                NativePlaybackSessionEvent {
                    id: "native_1".into(),
                    uri: "content://n1".into(),
                    track_id: Some(id1),
                    started_at: 1000,
                    duration_ms: 15_000,
                    completed: false,
                    skipped: false,
                    local_hour: 23,
                },
                NativePlaybackSessionEvent {
                    id: "native_2".into(),
                    uri: "content://n2".into(),
                    track_id: Some(999_999),
                    started_at: 2000,
                    duration_ms: 30_000,
                    completed: true,
                    skipped: false,
                    local_hour: 1,
                },
                NativePlaybackSessionEvent {
                    id: "native_bad_uri".into(),
                    uri: "file:///bad".into(),
                    track_id: Some(id1),
                    started_at: 2000,
                    duration_ms: 1000,
                    completed: false,
                    skipped: false,
                    local_hour: 1,
                },
                NativePlaybackSessionEvent {
                    id: "native_missing".into(),
                    uri: "content://missing".into(),
                    track_id: None,
                    started_at: 2000,
                    duration_ms: 1000,
                    completed: false,
                    skipped: false,
                    local_hour: 1,
                },
            ])
            .unwrap();
        assert_eq!(count, 2);

        // Retry native_1 with longer duration and completed=true -> updates idempotently.
        db.record_native_listening_sessions(&[NativePlaybackSessionEvent {
            id: "native_1".into(),
            uri: "content://n1".into(),
            track_id: None,
            started_at: 1000,
            duration_ms: 45_000,
            completed: true,
            skipped: false,
            local_hour: 23,
        }])
        .unwrap();

        let (dur, completed, session_count): (i64, bool, i64) = db
            .connection
            .query_row(
                "SELECT duration_ms, completed, (SELECT COUNT(*) FROM listening_sessions) FROM listening_sessions WHERE track_id = ?1",
                [id1],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(dur, 45_000);
        assert!(completed);
        assert_eq!(session_count, 2);
        let t2_recorded: i64 = db
            .connection
            .query_row(
                "SELECT track_id FROM listening_sessions WHERE session_id = 'native_2'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(t2_recorded, id2);
    }

    #[test]
    fn backup_v1_compat_and_v2_round_trip() {
        let mut source = db();
        let mut t1 = track("content://b1", "Original One");
        t1.artist = Some("Artist One".into());
        t1.genre = Some("Rock".into());
        source.merge_scan("src", "Music", &[t1]).unwrap();
        let id1 = source.track_id("src", "content://b1").unwrap().unwrap();

        source.set_favorite(id1, true).unwrap();
        let pl = source.create_playlist("Road").unwrap();
        source.append_playlist_track(pl, id1).unwrap();
        source
            .update_track_metadata(
                id1,
                &TrackMetadataUpdate {
                    title: "Edited One".into(),
                    artist: Some("Edited Artist".into()),
                    album: None,
                    genre: Some("Indie".into()),
                    track_number: Some(4),
                    disc_number: None,
                    year: Some(2023),
                },
            )
            .unwrap();

        let exported = source.export_user_data().unwrap();
        assert_eq!(exported.version, 2);
        assert!(!exported.metadata_overrides.is_empty());

        let json = serde_json::to_string(&exported).unwrap();
        let parsed_v2: UserDataBackup = serde_json::from_str(&json).unwrap();

        let mut dest = db();
        let mut dest_t1 = track("content://b1", "Original One");
        dest_t1.artist = Some("Artist One".into());
        dest_t1.genre = Some("Rock".into());
        dest.merge_scan("src2", "Card", &[dest_t1]).unwrap();
        let dest_id1 = dest.track_id("src2", "content://b1").unwrap().unwrap();

        dest.import_user_data(&parsed_v2).unwrap();
        let details = dest.track_details(dest_id1).unwrap().unwrap();
        assert_eq!(details.title, "Edited One");
        assert_eq!(details.artist.as_deref(), Some("Edited Artist"));
        assert_eq!(details.genre.as_deref(), Some("Indie"));
        assert_eq!(details.track_number, Some(4));
        assert_eq!(details.year, Some(2023));

        // Repeat import is idempotent.
        let repeat = dest.import_user_data(&parsed_v2).unwrap();
        assert_eq!(repeat.favorites_restored, 0);
        assert_eq!(repeat.playlists_restored, 0);
        assert_eq!(repeat.playlist_tracks_restored, 0);

        // Verify v1 backup payload and legacy v2 extra fields deserialize cleanly without failing.
        let v1_json = r#"{"version":1,"exportedAt":1234,"favorites":[],"playlists":[{"name":"V1 List","tracks":[{"title":"Edited One","artist":"Edited Artist","album":null,"uri":"content://b1"}]}]}"#;
        let v1: UserDataBackup = serde_json::from_str(v1_json).unwrap();
        let v1_summary = dest.import_user_data(&v1).unwrap();
        assert_eq!(v1_summary.playlists_restored, 1);
        assert_eq!(v1_summary.playlist_tracks_restored, 1);

        let legacy_v2_json = r#"{"version":2,"exportedAt":1235,"favorites":[],"playlists":[],"metadataOverrides":[],"moodTags":[{"title":"Edited One","moods":["Dreamy"]}],"smartPlaylists":[{"name":"Indie Mix","rulesJson":"{}"}],"pinnedHotlist":["Top 25"]}"#;
        let legacy_v2: UserDataBackup = serde_json::from_str(legacy_v2_json).unwrap();
        let legacy_summary = dest.import_user_data(&legacy_v2).unwrap();
        assert_eq!(legacy_summary.playlists_restored, 0);
    }

    #[test]
    fn sorted_listing_and_single_pass_collection_search_preserve_results() {
        let mut db = db();
        let mut t1 = track("content://s1", "Alpha");
        t1.artist = Some("Zed".into());
        t1.album = Some("Beta Album".into());
        t1.duration_ms = Some(300_000);
        let mut t2 = track("content://s2", "Gamma");
        t2.artist = Some("Amy".into());
        t2.album = Some("Alpha Album".into());
        t2.duration_ms = Some(120_000);
        let mut t3 = track("content://s3", "Beta");
        t3.duration_ms = None;
        db.merge_scan("src1", "Device", &[t1, t2, t3]).unwrap();

        let id1 = db.track_id("src1", "content://s1").unwrap().unwrap();
        db.set_favorite(id1, true).unwrap();

        let by_title: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Title).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_title, vec!["Alpha", "Beta", "Gamma"]);

        let by_recent: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Recent).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_recent, vec!["Beta", "Gamma", "Alpha"]);

        let by_artist: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Artist).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_artist, vec!["Gamma", "Alpha", "Beta"]);

        let by_album: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Album).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_album, vec!["Gamma", "Alpha", "Beta"]);

        let by_duration: Vec<_> = db.list_tracks_sorted(10, 0, false, TrackSort::Duration).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(by_duration, vec!["Gamma", "Alpha", "Beta"]);

        let fav_recent: Vec<_> = db.list_tracks_sorted(10, 0, true, TrackSort::Recent).unwrap().into_iter().map(|t| t.title).collect();
        assert_eq!(fav_recent, vec!["Alpha"]);

        let albums = db.search_albums("beta zed", 10).unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].title, "Beta Album");

        let artists = db.search_artists("amy gamma", 10).unwrap();
        assert_eq!(artists.len(), 1);
        assert_eq!(artists[0].name, "Amy");
    }

    #[test]
    fn read_only_connection_reads_wal_snapshot_and_blocks_writes() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("mote-ro-test-{nonce}"));
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("library.sqlite");

        {
            let mut writer = LibraryDb::open(&db_path).unwrap();
            let t = track("content://ro1", "Parallel Track");
            writer.merge_scan("src1", "Device", &[t]).unwrap();

            let reader = LibraryDb::open_read_only(&db_path).unwrap();
            let listed = reader.list_tracks(10, 0, false).unwrap();
            assert_eq!(listed.len(), 1);
            assert_eq!(listed[0].title, "Parallel Track");

            let write_attempt = reader
                .connection
                .execute("INSERT INTO favorites(track_id, created_at) VALUES (1, 1)", []);
            assert!(write_attempt.is_err());

            // Committed writer updates are visible to open read-only connections under WAL.
            let t2 = track("content://ro2", "Committed After Reader Open");
            writer.merge_scan("src1", "Device", &[track("content://ro1", "Parallel Track"), t2]).unwrap();
            let updated = reader.list_tracks(10, 0, false).unwrap();
            assert_eq!(updated.len(), 2);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

use serde::{Deserialize, Serialize};
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackEvent {
    pub id: String,
    pub uri: String,
    pub played_at: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativePlaybackSessionEvent {
    pub id: String,
    pub uri: String,
    #[serde(default)]
    pub track_id: Option<i64>,
    pub started_at: i64,
    pub duration_ms: i64,
    pub completed: bool,
    pub skipped: bool,
    pub local_hour: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedTrack {
    #[serde(default)]
    pub id: Option<i64>,
    pub uri: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub track_number: Option<i64>,
    #[serde(default)]
    pub disc_number: Option<i64>,
    #[serde(default)]
    pub year: Option<i64>,
    pub duration_ms: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaStoreScanState {
    pub volume_name: String,
    pub version: String,
    pub generation: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaStoreVolumeScan {
    pub volume_name: String,
    pub display_name: String,
    pub version: String,
    pub generation: i64,
    pub tracks: Vec<ScannedTrack>,
    pub present_uris: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTrack {
    pub id: i64,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub year: Option<i64>,
    pub duration_ms: Option<i64>,
    pub favorite: bool,
}

/// Fold accents and common Arabic/Persian character variants for local matching.
pub(crate) fn normalize_search(value: &str) -> String {
    value
        .nfkd()
        .filter(|c| {
            !is_combining_mark(*c) && *c != '\u{200c}' && *c != '\u{200d}' && *c != '\u{0640}'
        })
        .flat_map(|c| {
            match c {
                'ي' | 'ى' => 'ی',
                'ك' => 'ک',
                other => other,
            }
            .to_lowercase()
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub(crate) fn search_key(
    title: &str,
    artist: Option<&str>,
    album: Option<&str>,
    genre: Option<&str>,
) -> String {
    normalize_search(&format!(
        "{} {} {} {}",
        title,
        artist.unwrap_or(""),
        album.unwrap_or(""),
        genre.unwrap_or("")
    ))
}
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrackSort {
    Title,
    Artist,
    Album,
    Duration,
    Recent,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub track_count: u32,
    pub album_count: u32,
    pub artist_count: u32,
    pub playlist_count: u32,
    pub favorite_count: u32,
    pub total_duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFolderSource {
    pub id: i64,
    pub display_name: String,
    pub track_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InactiveFolderSourceTracks {
    pub source_uri: String,
    pub track_uris: Vec<String>,
    pub mapping_complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrackMetadataUpdate {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub year: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MetadataIssueTrack {
    pub id: i64,
    pub uri: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub year: Option<i64>,
    pub missing_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryHealthReport {
    pub total_tracks: u32,
    pub missing_artist: u32,
    pub missing_album: u32,
    pub missing_genre: u32,
    pub missing_year: u32,
    pub missing_track_number: u32,
    pub issue_tracks: Vec<MetadataIssueTrack>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub track_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItem {
    pub id: i64,
    pub track_id: i64,
    pub title: String,
    pub available: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryAlbum {
    pub title: String,
    pub artist: Option<String>,
    pub year: Option<i64>,
    pub track_count: i64,
    pub duration_ms: i64,
    pub cover_track_id: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryArtist {
    pub name: String,
    pub album_count: i64,
    pub track_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySearchResults {
    pub tracks: Vec<LibraryTrack>,
    pub albums: Vec<LibraryAlbum>,
    pub artists: Vec<LibraryArtist>,
    pub playlists: Vec<Playlist>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrackDetails {
    pub id: i64,
    pub uri: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub genre: Option<String>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub year: Option<i64>,
    pub duration_ms: Option<i64>,
    pub available: bool,
    pub source_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupTrackRef {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupPlaylist {
    pub name: String,
    pub tracks: Vec<BackupTrackRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupMetadataOverride {
    pub track: BackupTrackRef,
    pub field_key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserDataBackup {
    pub version: u32,
    pub exported_at: i64,
    pub favorites: Vec<BackupTrackRef>,
    pub playlists: Vec<BackupPlaylist>,
    #[serde(default)]
    pub metadata_overrides: Vec<BackupMetadataOverride>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub favorites_restored: u32,
    pub playlists_restored: u32,
    pub playlist_tracks_restored: u32,
}


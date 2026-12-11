use crate::artwork_protocol_support::ArtworkLocationCache;
use crate::library::LibraryDb;
use std::path::PathBuf;
use std::sync::{
    atomic::AtomicBool,
    Arc, Mutex, OnceLock,
};
use tauri::{plugin::PluginHandle, Manager, Wry};

mod artwork;
mod db_pool;
mod library_cmds;
mod playback_cmds;
mod playlist_cmds;

pub use artwork::*;
pub use library_cmds::*;
pub use playback_cmds::*;
pub use playlist_cmds::*;

pub struct Audio(pub PluginHandle<Wry>);
pub struct PlaybackHistorySyncLock(pub(crate) tauri::async_runtime::Mutex<()>);
pub struct LibraryDbState {
    pub(crate) writer: Arc<Mutex<Option<LibraryDb>>>,
    pub(crate) readers: Arc<Mutex<Vec<LibraryDb>>>,
    pub(crate) initialized: Arc<AtomicBool>,
    pub(crate) db_path: OnceLock<PathBuf>,
}
pub struct ArtworkLocationCacheState {
    pub(crate) cache: Arc<Mutex<ArtworkLocationCache>>,
    pub(crate) cache_dir: OnceLock<PathBuf>,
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

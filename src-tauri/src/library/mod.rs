//! Rust-owned local library storage. A scan must be complete before it is committed.
use rusqlite::Connection;

pub mod models;
pub use models::*;

mod db;
mod history_backup;
mod playlists;
mod queries;
mod scanner;

#[cfg(test)]
mod tests;

pub(crate) const SCHEMA_VERSION: i64 = 14;

pub struct LibraryDb {
    pub(super) connection: Connection,
}

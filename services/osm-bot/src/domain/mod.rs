//! Pure domain models and persistence for the bot's own state.
//!
//! The bot never touches the application database. Everything in this module
//! lives in the bot's SQLite file and can be rebuilt from Overpass plus the
//! app's tag listing.

mod cursor;
mod mapping;
mod mirror;
mod pending;

pub use cursor::require_forward;
pub use cursor::CursorRepository;
pub use cursor::JournalCursor;
pub use mapping::MappingRepository;
pub use mapping::TreeMap;
pub use mirror::build_overpass_query;
pub use mirror::get_osm_genus;
pub use mirror::get_osm_species;
pub use mirror::has_changes;
pub use mirror::osm_round_coord;
pub use mirror::MirrorRepository;
pub use mirror::OsmTreeRecord;
pub use pending::PendingNode;
pub use pending::PendingRepository;

use std::time::SystemTime;
use std::time::UNIX_EPOCH;

/// Unix timestamp in seconds, the unit used by the application API.
pub fn now_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

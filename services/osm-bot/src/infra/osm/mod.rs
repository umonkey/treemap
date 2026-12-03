//! OpenStreetMap API transport and wire formats.

mod client;
mod schemas;

pub use client::OsmClient;
pub use schemas::format_delete_diff;
pub use schemas::format_size;
pub use schemas::OsmElement;
pub use schemas::OSM_API_URL;

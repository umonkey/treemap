//! Orchestration services: bootstrap, pull, and push.

mod bootstrap;
mod pull;
mod push;

pub use bootstrap::BootstrapService;
pub use pull::PullConfig;
pub use pull::PullService;
pub use push::PushConfig;
pub use push::PushService;
pub use push::PushState;

/// The generic tag that links an application tree to its OSM node.
pub const TAG_KEY: &str = "osm:id";

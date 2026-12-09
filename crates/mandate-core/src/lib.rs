//! Mandate core primitives: typed IDs, calendar, money, deterministic math,
//! RNG streams, and stable hashing. No browser or platform dependencies.

pub mod collect;
pub mod hash;
pub mod ids;
pub mod math;
pub mod money;
pub mod rng;
pub mod serde_util;
pub mod sort;
pub mod tagged;
pub mod time;

pub use collect::CollectBTree;
pub use hash::{StableHash, stable_hash_json};
pub use ids::IdAllocator;
pub use money::Money;
pub use rng::{RngStreams, SimRng, Stream};
pub use sort::StableSort;
pub use time::{Cadence, SimDate};

/// Engine version string, recorded in saves and determinism reports.
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

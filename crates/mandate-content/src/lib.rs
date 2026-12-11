//! Mandate content: JSONC loading, schemas, validation, and the embedded base
//! pack (DEC-053, DEC-054, DEC-055).

pub mod act;
pub mod arcs;
pub mod asks;
pub mod bundle;
pub mod calendar;
pub mod condition;
pub mod conversation;
pub mod exchange;
pub mod faults;
pub mod interiors;
pub mod jsonc;
pub mod knowledge;
pub mod layout;
pub mod map_layers;
pub mod media;
pub mod narrative;
pub mod overrides;
pub mod policy_family;
pub mod power_shapes;
pub mod routines;
pub mod secrets;
pub mod sift;
pub mod town_map_layers;
pub mod types;
pub mod validate;
pub mod verb_talks;
pub mod visits;

#[cfg(feature = "embedded")]
pub mod embedded;

pub use bundle::{ContentBundle, Source, load, load_trusted};
pub use condition::{CaseFinding, Condition, HeardSubject, HeatPhase, RecountStage, WaterFeature};
pub use media::*;
pub use narrative::*;
pub use types::*;
pub use validate::{Issue, Severity};

/// JSON Schema for content files, generated from the Rust types.
pub fn content_schema() -> serde_json::Value {
    serde_json::to_value(schemars::schema_for!(types::ContentFile)).unwrap_or_default()
}

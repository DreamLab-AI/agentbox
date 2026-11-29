//! Explainer-video runtime: narration, captions, programme mix, generation cache,
//! the compositor (`explainer-compose`) and the post-render gate (`render-gate`).
pub mod args;
/// Journey camera and callout-card geometry.
pub mod camera;
pub mod cloud;
/// `explainer-compose`: validate and render a plan.
pub mod compose;
/// Encode profiles and the measured size budget.
pub mod encode;
/// `render-gate`: post-render review frames, OCR and budget checks.
pub mod gate;
pub mod http;
pub mod narrate;
/// The explainer plan, timing and capture-event types.
pub mod plan;
pub mod speech;

// Published crates, re-exported under the names these modules had before they were extracted.
pub use cdp_journey::{cdp, journey, record};
pub use generation_cache as generation;
pub use programme_mix::{captions, mix, timing, wav};

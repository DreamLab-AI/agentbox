//! Explainer-video runtime: narration, captions, programme mix, generation cache,
//! the compositor (`explainer-compose`) and the post-render gate (`render-gate`).
pub mod args;
/// Journey camera and callout-card geometry.
pub mod camera;
pub mod captions;
pub mod cdp;
pub mod cloud;
/// `explainer-compose`: validate and render a plan.
pub mod compose;
/// Encode profiles and the measured size budget.
pub mod encode;
/// `render-gate`: post-render review frames, OCR and budget checks.
pub mod gate;
pub mod generation;
pub mod http;
pub mod journey;
pub mod mix;
pub mod narrate;
/// The explainer plan, timing and capture-event types.
pub mod plan;
pub mod record;
pub mod speech;
pub mod timing;
pub mod wav;

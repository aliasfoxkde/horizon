//! Temporal Frame Reprojection (TFR): alternate real and synthetic world frames.
//!
//! Clean-room implementation. See `docs/tfr-design.md`.

/// TFR configuration (spec §2, `TFR_DESCRIPTION.md`).
pub mod config;
/// CPU-only TFR state machine and frame decisions (no GPU types).
pub mod core;
/// CPU-side TFR math: camera cut tests, reprojection matrices and sample validity.
pub mod math;
/// WGSL shader sources, wgpu pipelines/dispatch helpers and GPU resources for TFR.
pub mod passes;

pub use config::TfrConfig;

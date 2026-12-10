//! # Stellar Collapse library
//!
//! Rendering-independent physical models, diagnostics, and figure-export helpers
//! for the interactive Stellar Collapse application. The detailed equations and
//! model limitations are in the repository's `docs/collapse-lab.md` guide.
//!
//! ## Quick start
//!
//! Create a preset, inspect its initial state, and sample another point without
//! opening the graphics application:
//!
//! ```
//! use stellar_collapse::stellar::{Clock, Preset};
//!
//! let parameters = Preset::Sun.parameters();
//! let initial = parameters.sample(0.0, Clock::LogRadius)?;
//! assert_eq!(initial.scale, 1.0);
//! # Ok::<(), &'static str>(())
//! ```
#![warn(missing_docs)]

/// Plot data and scientific figure export helpers.
pub mod figures;
/// Analytic homogeneous-dust collapse model and deterministic CSV reporting.
pub mod stellar;

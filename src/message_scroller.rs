//! Native Message Scroller behavior shared by its caller-owned parts.
//!
//! Geometry consumes measured native boxes. It never lays out content, substitutes fixture
//! dimensions, or executes animations. Temporal scrolling belongs to gfx_ui Motion.
pub mod controller;
pub mod geometry;
mod types;
pub use types::*;

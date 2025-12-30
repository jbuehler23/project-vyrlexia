//! Pacing and AI Director system
//!
//! Controls the difficulty curve and dramatic pacing of generated levels,
//! inspired by Left 4 Dead's AI Director and Dead Cells' design philosophy.

mod curve;
mod director;

pub use curve::{DifficultyCurve, PacingZone, PacingZoneConfig};
pub use director::{PacingDirector, RoomPacing};

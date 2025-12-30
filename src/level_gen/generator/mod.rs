//! Level generation algorithm
//!
//! This module contains the main generation logic that assembles
//! rooms into a complete level based on concept graphs.

mod seed;
mod selector;
mod placer;
mod generator;

pub use seed::{GenerationSeed, GenerationContext};
pub use selector::RoomSelector;
pub use placer::{RoomPlacer, PlacementError};
pub use generator::{GenerateLevelEvent, GenerationCompleteEvent, generate_level_system};

//! Room template system
//!
//! Room templates are hand-crafted level chunks that get assembled
//! during procedural generation. Each template has metadata about
//! its doors, purpose, and constraints.

mod door;
mod template;
mod registry;

pub use door::{DoorDirection, DoorPosition, DoorCode};
pub use template::{RoomTemplateId, RoomTemplateData, RoomLoader, RoomLoadError, RoomTileData, TileInfo, TileType, SpawnData};
pub use registry::RoomTemplateRegistry;

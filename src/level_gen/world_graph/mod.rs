//! World graph system - defines the fixed structure of biome connections
//!
//! The world graph represents the overall map structure that never changes
//! between runs. It defines which biomes exist and how they connect.

mod biome;
mod graph;

pub use biome::{BiomeId, BiomeDefinition};
pub use graph::{WorldGraph, BiomeConnection};

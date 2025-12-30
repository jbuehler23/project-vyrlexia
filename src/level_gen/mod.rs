//! Core level generation module
//!
//! This module contains all the systems and data structures for
//! semi-procedural level generation inspired by Dead Cells.

pub mod world_graph;
pub mod concept_graph;
pub mod room_template;
pub mod generator;
pub mod output;
pub mod pacing;

mod plugin;

pub use plugin::LevelGenerationPlugin;

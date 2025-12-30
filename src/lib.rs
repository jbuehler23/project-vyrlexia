//! Project Vyrlexia - Dead Cells-style semi-procedural level generation
//!
//! A level generation system featuring:
//! - Graph-based level structure (world graph + concept graphs per biome)
//! - Template room selection with constraint matching
//! - Biome system with distinct room pools and parameters
//! - AI Director / pacing system for difficulty curves
//! - Visualization tool for debugging and parameter tuning

pub mod level_gen;
pub mod visualization;
pub mod config;

pub mod prelude {
    //! Common re-exports for convenient usage

    pub use crate::level_gen::{
        LevelGenerationPlugin,
        // World graph
        world_graph::{BiomeId, BiomeDefinition, BiomeConnection, WorldGraph},
        // Concept graph
        concept_graph::{
            ConceptNodeId, ConceptGraph, ConceptNode, ConceptEdge,
            ConceptGraphParams, NodeType, NodeConstraints,
        },
        // Room templates
        room_template::{
            RoomTemplateId, RoomTemplateData, RoomTemplateRegistry,
            DoorDirection, DoorPosition, DoorCode,
        },
        // Generator
        generator::{GenerationSeed, GenerateLevelEvent, GenerationCompleteEvent},
        // Output
        output::{GeneratedLayout, PlacedRoom},
        // Pacing
        pacing::{DifficultyCurve, PacingZone, PacingZoneConfig, PacingDirector},
    };

    pub use crate::visualization::VisualizationPlugin;
}

//! Concept graph system - defines the abstract structure of a level within a biome
//!
//! A concept graph is a template that defines what types of rooms should appear
//! in a level and how they connect. The actual room templates are selected
//! during generation based on constraints.

mod graph;
mod constraints;

pub use graph::{ConceptNodeId, ConceptGraph, ConceptNode, ConceptEdge, ConceptGraphParams, NodeType};
pub use constraints::NodeConstraints;

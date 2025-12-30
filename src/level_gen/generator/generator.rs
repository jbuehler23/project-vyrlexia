//! Main level generation system

use bevy::prelude::*;
use rand::Rng;
use std::collections::{VecDeque, HashSet};

use crate::level_gen::world_graph::{BiomeId, WorldGraph};
use crate::level_gen::concept_graph::{ConceptGraph, ConceptNodeId, NodeType};
use crate::level_gen::room_template::RoomTemplateRegistry;
use crate::level_gen::output::{GeneratedLayout, PlacedRoom, RoomConnection};
use super::seed::{GenerationSeed, GenerationContext};
use super::selector::RoomSelector;
use super::placer::RoomPlacer;

/// Message to request level generation
#[derive(Message)]
pub struct GenerateLevelEvent {
    /// Which biome to generate
    pub biome: BiomeId,
    /// Optional seed (random if not specified)
    pub seed: Option<GenerationSeed>,
}

impl GenerateLevelEvent {
    /// Create a new generation request
    pub fn new(biome: BiomeId) -> Self {
        Self { biome, seed: None }
    }

    /// Create a generation request with a specific seed
    pub fn with_seed(biome: BiomeId, seed: GenerationSeed) -> Self {
        Self { biome, seed: Some(seed) }
    }
}

/// Message fired when level generation completes
#[derive(Message)]
pub struct GenerationCompleteEvent {
    /// The generated layout
    pub layout: GeneratedLayout,
    /// How long generation took in milliseconds
    pub generation_time_ms: f32,
}

/// System that handles level generation requests
pub fn generate_level_system(
    mut generate_events: MessageReader<GenerateLevelEvent>,
    mut complete_events: MessageWriter<GenerationCompleteEvent>,
    world_graph: Option<Res<WorldGraph>>,
    concept_graphs: Res<Assets<ConceptGraph>>,
    registry: Res<RoomTemplateRegistry>,
) {
    let Some(world_graph) = world_graph else {
        return;
    };

    for event in generate_events.read() {
        let start_time = std::time::Instant::now();

        // Get biome definition
        let Some(biome) = world_graph.get_biome(event.biome) else {
            warn!("Biome {:?} not found in world graph", event.biome);
            continue;
        };

        // For now, create a simple test concept graph if none loaded
        // In production, this would load from assets
        let concept_graph = create_test_concept_graph();

        // Initialize generation context
        let seed = event.seed.unwrap_or_else(GenerationSeed::random);
        let mut ctx = GenerationContext::new(seed, event.biome);

        // Generate the level
        match generate_layout(
            &concept_graph,
            &biome.template_groups,
            &registry,
            &mut ctx.rng,
        ) {
            Ok(layout) => {
                let elapsed = start_time.elapsed().as_secs_f32() * 1000.0;
                info!(
                    "Generated level for biome {:?} with seed {} in {:.2}ms ({} rooms)",
                    event.biome, seed, elapsed, layout.rooms.len()
                );

                complete_events.write(GenerationCompleteEvent {
                    layout,
                    generation_time_ms: elapsed,
                });
            }
            Err(e) => {
                error!("Level generation failed: {:?}", e);
            }
        }
    }
}

/// Generate a level layout from a concept graph
fn generate_layout<R: Rng>(
    concept_graph: &ConceptGraph,
    biome_groups: &[String],
    registry: &RoomTemplateRegistry,
    rng: &mut R,
) -> Result<GeneratedLayout, GenerationError> {
    let mut placer = RoomPlacer::new();
    let mut placed_rooms = Vec::new();

    // Find entrance node
    let entrance = concept_graph.entrance()
        .ok_or(GenerationError::NoEntrance)?;

    // BFS traversal order
    let traversal_order = bfs_traversal(concept_graph, entrance.id);

    // Place each room in order
    for (i, node_id) in traversal_order.iter().enumerate() {
        let node = concept_graph.get_node(*node_id)
            .ok_or(GenerationError::NodeNotFound(*node_id))?;

        // Select a template
        let template_id = RoomSelector::select(
            registry,
            biome_groups,
            node.node_type,
            &node.constraints,
            rng,
            10, // max attempts
        ).ok_or(GenerationError::NoMatchingTemplate(*node_id))?;

        let template = registry.get(template_id)
            .ok_or(GenerationError::TemplateNotFound(template_id))?;

        // Place the room
        let position = if i == 0 {
            // First room (entrance) at origin
            placer.place_entrance(template, *node_id, IVec2::ZERO)
                .map_err(|e| GenerationError::PlacementFailed(*node_id, e))?
        } else {
            // Find parent node (first predecessor in edges)
            let parent_id = find_parent(concept_graph, *node_id, &traversal_order[..i]);

            // Determine preferred direction from edge
            let edge = concept_graph.edges.iter()
                .find(|e| e.from == parent_id && e.to == *node_id);
            let preferred_dir = edge.and_then(|e| e.door_direction);

            placer.place_connected(template, *node_id, parent_id, preferred_dir)
                .map_err(|e| GenerationError::PlacementFailed(*node_id, e))?
        };

        // Record placed room
        placed_rooms.push(PlacedRoom {
            template_id,
            concept_node: *node_id,
            position,
            node_type: node.node_type,
            connections: Vec::new(), // Will be filled in later
        });
    }

    // Build connections from placer data
    for (i, record) in placer.placements().iter().enumerate() {
        let connections: Vec<RoomConnection> = record.doors.iter()
            .enumerate()
            .filter_map(|(door_idx, door)| {
                door.connected_to.map(|connected_node| RoomConnection {
                    door_index: door_idx,
                    connected_room: connected_node,
                    connected_door_index: door.connected_door_index.unwrap_or(0),
                })
            })
            .collect();

        placed_rooms[i].connections = connections;
    }

    // Compute critical path
    let critical_path = concept_graph.critical_path();

    Ok(GeneratedLayout {
        seed: GenerationSeed::random(), // TODO: use actual seed
        biome: BiomeId(0), // TODO: use actual biome
        rooms: placed_rooms,
        critical_path,
        bounds: placer.bounds(),
    })
}

/// BFS traversal of the concept graph starting from entrance
fn bfs_traversal(graph: &ConceptGraph, start: ConceptNodeId) -> Vec<ConceptNodeId> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    let mut order = Vec::new();

    queue.push_back(start);
    visited.insert(start);

    while let Some(current) = queue.pop_front() {
        order.push(current);

        // Add unvisited neighbors
        for edge in graph.edges_from(current) {
            if !visited.contains(&edge.to) {
                visited.insert(edge.to);
                queue.push_back(edge.to);
            }
        }
    }

    order
}

/// Find the parent node for a given node in the traversal
fn find_parent(
    graph: &ConceptGraph,
    node: ConceptNodeId,
    visited: &[ConceptNodeId],
) -> ConceptNodeId {
    // Look for an edge leading to this node from a visited node
    for &candidate in visited.iter().rev() {
        for edge in graph.edges_from(candidate) {
            if edge.to == node {
                return candidate;
            }
        }
    }

    // Fallback to last visited (shouldn't happen with valid graphs)
    visited.last().copied().unwrap_or(ConceptNodeId(0))
}

/// Errors that can occur during generation
#[derive(Debug)]
pub enum GenerationError {
    NoEntrance,
    NodeNotFound(ConceptNodeId),
    NoMatchingTemplate(ConceptNodeId),
    TemplateNotFound(crate::level_gen::room_template::RoomTemplateId),
    PlacementFailed(ConceptNodeId, super::placer::PlacementError),
}

/// Create a simple test concept graph for development
fn create_test_concept_graph() -> ConceptGraph {
    use crate::level_gen::concept_graph::{ConceptNode, ConceptEdge, ConceptGraphParams};
    use crate::level_gen::room_template::DoorDirection;

    ConceptGraph {
        name: "Test Level".to_string(),
        nodes: vec![
            ConceptNode::new(0, NodeType::Entrance)
                .at_position(0.0, 0.0),
            ConceptNode::new(1, NodeType::Combat)
                .at_position(100.0, 0.0),
            ConceptNode::new(2, NodeType::Combat)
                .at_position(200.0, 0.0),
            ConceptNode::new(3, NodeType::Treasure)
                .at_position(200.0, 100.0),
            ConceptNode::new(4, NodeType::Combat)
                .at_position(300.0, 0.0),
            ConceptNode::new(5, NodeType::Exit)
                .at_position(400.0, 0.0),
        ],
        edges: vec![
            ConceptEdge::new(ConceptNodeId(0), ConceptNodeId(1))
                .with_direction(DoorDirection::Right),
            ConceptEdge::new(ConceptNodeId(1), ConceptNodeId(2))
                .with_direction(DoorDirection::Right),
            ConceptEdge::new(ConceptNodeId(2), ConceptNodeId(3))
                .with_direction(DoorDirection::Up),
            ConceptEdge::new(ConceptNodeId(2), ConceptNodeId(4))
                .with_direction(DoorDirection::Right),
            ConceptEdge::new(ConceptNodeId(4), ConceptNodeId(5))
                .with_direction(DoorDirection::Right),
        ],
        params: ConceptGraphParams::default(),
    }
}

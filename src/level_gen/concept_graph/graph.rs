//! Concept graph data structures

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use super::constraints::NodeConstraints;
use crate::level_gen::room_template::DoorDirection;

/// Unique identifier for nodes within a concept graph
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect, Default)]
pub struct ConceptNodeId(pub u32);

impl std::fmt::Display for ConceptNodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Node({})", self.0)
    }
}

/// The type/purpose of a room
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect, Default)]
pub enum NodeType {
    /// Level entrance - where the player spawns
    Entrance,
    /// Level exit - leads to next area
    Exit,
    /// Standard combat room
    #[default]
    Combat,
    /// Contains treasure/loot
    Treasure,
    /// Shop/merchant room
    Shop,
    /// Hidden room requiring special access
    Secret,
    /// Connecting corridor/transition space
    Transition,
    /// Elite enemy or mini-boss room
    Challenge,
    /// Safe zone for pacing (no enemies)
    Rest,
}

impl NodeType {
    /// Returns true if this room type typically has enemies
    pub fn has_enemies(&self) -> bool {
        matches!(self, NodeType::Combat | NodeType::Challenge)
    }

    /// Returns true if this is a special room type (not standard combat)
    pub fn is_special(&self) -> bool {
        !matches!(self, NodeType::Combat | NodeType::Transition)
    }
}

/// A concept graph defines the abstract structure of a level
///
/// This is a template that gets filled in during generation with actual
/// room templates. Think of it as a blueprint describing what types of
/// rooms should appear and how they connect.
#[derive(Debug, Clone, Serialize, Deserialize, Reflect, Asset)]
pub struct ConceptGraph {
    /// Human-readable name for this concept graph
    pub name: String,
    /// All nodes (abstract rooms) in the graph
    pub nodes: Vec<ConceptNode>,
    /// Edges (connections) between nodes
    pub edges: Vec<ConceptEdge>,
    /// Generation parameters
    pub params: ConceptGraphParams,
}

impl Default for ConceptGraph {
    fn default() -> Self {
        Self {
            name: "Default".to_string(),
            nodes: Vec::new(),
            edges: Vec::new(),
            params: ConceptGraphParams::default(),
        }
    }
}

impl ConceptGraph {
    /// Create a new empty concept graph
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    /// Get a node by ID
    pub fn get_node(&self, id: ConceptNodeId) -> Option<&ConceptNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Find the entrance node
    pub fn entrance(&self) -> Option<&ConceptNode> {
        self.nodes.iter().find(|n| n.node_type == NodeType::Entrance)
    }

    /// Find all exit nodes
    pub fn exits(&self) -> Vec<&ConceptNode> {
        self.nodes.iter().filter(|n| n.node_type == NodeType::Exit).collect()
    }

    /// Get all edges originating from a node
    pub fn edges_from(&self, node_id: ConceptNodeId) -> Vec<&ConceptEdge> {
        self.edges.iter().filter(|e| e.from == node_id).collect()
    }

    /// Get all edges leading to a node
    pub fn edges_to(&self, node_id: ConceptNodeId) -> Vec<&ConceptEdge> {
        self.edges.iter().filter(|e| e.to == node_id).collect()
    }

    /// Get all neighbor node IDs for a given node
    pub fn neighbors(&self, node_id: ConceptNodeId) -> Vec<ConceptNodeId> {
        let mut neighbors = Vec::new();
        for edge in &self.edges {
            if edge.from == node_id && !edge.one_way {
                neighbors.push(edge.to);
            }
            if edge.to == node_id {
                neighbors.push(edge.from);
            }
        }
        neighbors
    }

    /// Compute the critical path from entrance to nearest exit
    /// Returns node IDs in order from entrance to exit
    pub fn critical_path(&self) -> Vec<ConceptNodeId> {
        let entrance = match self.entrance() {
            Some(e) => e.id,
            None => return Vec::new(),
        };

        // BFS to find shortest path to any exit
        let mut visited = std::collections::HashMap::new();
        let mut queue = std::collections::VecDeque::new();
        queue.push_back(entrance);
        visited.insert(entrance, None);

        let mut exit_found = None;

        while let Some(current) = queue.pop_front() {
            if let Some(node) = self.get_node(current) {
                if node.node_type == NodeType::Exit {
                    exit_found = Some(current);
                    break;
                }
            }

            for edge in self.edges_from(current) {
                if !visited.contains_key(&edge.to) {
                    visited.insert(edge.to, Some(current));
                    queue.push_back(edge.to);
                }
            }
        }

        // Reconstruct path
        let mut path = Vec::new();
        if let Some(exit) = exit_found {
            let mut current = exit;
            while let Some(&prev) = visited.get(&current) {
                path.push(current);
                match prev {
                    Some(p) => current = p,
                    None => break,
                }
            }
            path.reverse();
        }

        path
    }
}

/// A node in the concept graph representing an abstract room
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
pub struct ConceptNode {
    /// Unique identifier within this graph
    pub id: ConceptNodeId,
    /// What type of room this should be
    pub node_type: NodeType,
    /// Constraints for selecting a room template
    pub constraints: NodeConstraints,
    /// Optional position hint for visualization (not used in generation)
    pub visual_position: Option<Vec2>,
}

impl ConceptNode {
    /// Create a new concept node
    pub fn new(id: u32, node_type: NodeType) -> Self {
        Self {
            id: ConceptNodeId(id),
            node_type,
            constraints: NodeConstraints::default(),
            visual_position: None,
        }
    }

    /// Set constraints for this node
    pub fn with_constraints(mut self, constraints: NodeConstraints) -> Self {
        self.constraints = constraints;
        self
    }

    /// Set visual position for debugging
    pub fn at_position(mut self, x: f32, y: f32) -> Self {
        self.visual_position = Some(Vec2::new(x, y));
        self
    }
}

/// An edge connecting two nodes in the concept graph
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
pub struct ConceptEdge {
    /// Source node
    pub from: ConceptNodeId,
    /// Destination node
    pub to: ConceptNodeId,
    /// Preferred door direction for this connection (if any)
    pub door_direction: Option<DoorDirection>,
    /// If true, this connection only goes one way (from -> to)
    pub one_way: bool,
}

impl ConceptEdge {
    /// Create a new bidirectional edge
    pub fn new(from: ConceptNodeId, to: ConceptNodeId) -> Self {
        Self {
            from,
            to,
            door_direction: None,
            one_way: false,
        }
    }

    /// Create a one-way edge
    pub fn one_way(from: ConceptNodeId, to: ConceptNodeId) -> Self {
        Self {
            from,
            to,
            door_direction: None,
            one_way: true,
        }
    }

    /// Specify a preferred door direction
    pub fn with_direction(mut self, direction: DoorDirection) -> Self {
        self.door_direction = Some(direction);
        self
    }
}

/// Parameters controlling level generation for a concept graph
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
pub struct ConceptGraphParams {
    /// Target number of rooms on the critical path (entrance to exit)
    pub target_length: u32,
    /// How much branching/complexity (0.0 = linear, 1.0 = maximum branching)
    pub labyrinthine_factor: f32,
    /// Minimum rooms on critical path
    pub min_critical_path: u32,
    /// Number of treasure rooms to include
    pub treasure_count: u32,
    /// Number of secret rooms to include
    pub secret_count: u32,
    /// Ratio of combat rooms to total rooms (0.0-1.0)
    pub combat_ratio: f32,
    /// Number of shop rooms
    pub shop_count: u32,
    /// Number of rest/safe rooms
    pub rest_count: u32,
}

impl Default for ConceptGraphParams {
    fn default() -> Self {
        Self {
            target_length: 12,
            labyrinthine_factor: 0.3,
            min_critical_path: 8,
            treasure_count: 2,
            secret_count: 1,
            combat_ratio: 0.6,
            shop_count: 1,
            rest_count: 1,
        }
    }
}

impl ConceptGraphParams {
    /// Create params for a short, linear level
    pub fn short_linear() -> Self {
        Self {
            target_length: 6,
            labyrinthine_factor: 0.1,
            min_critical_path: 5,
            treasure_count: 1,
            secret_count: 0,
            combat_ratio: 0.5,
            shop_count: 0,
            rest_count: 0,
        }
    }

    /// Create params for a complex, maze-like level
    pub fn labyrinthine() -> Self {
        Self {
            target_length: 16,
            labyrinthine_factor: 0.7,
            min_critical_path: 10,
            treasure_count: 3,
            secret_count: 2,
            combat_ratio: 0.6,
            shop_count: 1,
            rest_count: 2,
        }
    }
}

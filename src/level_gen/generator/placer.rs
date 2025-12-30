//! Room placement and spatial layout

use bevy::prelude::*;
use std::collections::{HashMap, HashSet};
use crate::level_gen::room_template::{RoomTemplateId, RoomTemplateData, DoorDirection, DoorCode, DoorPosition};
use crate::level_gen::concept_graph::ConceptNodeId;

/// Handles spatial placement of rooms during generation
pub struct RoomPlacer {
    /// Occupied tiles (for collision detection)
    occupied: HashSet<IVec2>,
    /// Placed rooms
    placed: Vec<PlacementRecord>,
    /// Map from concept node ID to placement index
    node_to_placement: HashMap<ConceptNodeId, usize>,
    /// Tile size for spacing calculations
    tile_size: u32,
}

/// Record of a placed room
#[derive(Debug, Clone)]
pub struct PlacementRecord {
    /// Template used
    pub template_id: RoomTemplateId,
    /// Concept node this placement fulfills
    pub node_id: ConceptNodeId,
    /// World position in tiles
    pub position: IVec2,
    /// Size of the room
    pub size: UVec2,
    /// Doors and their connection status
    pub doors: Vec<PlacedDoor>,
}

/// A door in a placed room
#[derive(Debug, Clone)]
pub struct PlacedDoor {
    /// World position of the door
    pub world_position: IVec2,
    /// Direction the door faces
    pub direction: DoorDirection,
    /// Door matching code
    pub code: DoorCode,
    /// Which concept node this door connects to (if any)
    pub connected_to: Option<ConceptNodeId>,
    /// Index of the connecting door on the other room
    pub connected_door_index: Option<usize>,
    /// Is this door optional?
    pub optional: bool,
}

/// Error during room placement
#[derive(Debug, Clone)]
pub enum PlacementError {
    /// No open door available on the source room
    NoDoorAvailable,
    /// No matching door found on the target template
    NoDoorMatch,
    /// Placement would overlap existing rooms
    Overlap,
    /// Concept node not found
    NodeNotFound(ConceptNodeId),
}

impl std::fmt::Display for PlacementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoDoorAvailable => write!(f, "No open door available"),
            Self::NoDoorMatch => write!(f, "No matching door on template"),
            Self::Overlap => write!(f, "Placement would overlap"),
            Self::NodeNotFound(id) => write!(f, "Node not found: {}", id),
        }
    }
}

impl std::error::Error for PlacementError {}

impl RoomPlacer {
    /// Create a new room placer
    pub fn new() -> Self {
        Self {
            occupied: HashSet::new(),
            placed: Vec::new(),
            node_to_placement: HashMap::new(),
            tile_size: 1,
        }
    }

    /// Set the tile size for spacing
    pub fn with_tile_size(mut self, size: u32) -> Self {
        self.tile_size = size;
        self
    }

    /// Get all placement records
    pub fn placements(&self) -> &[PlacementRecord] {
        &self.placed
    }

    /// Get a placement by concept node ID
    pub fn get_placement(&self, node_id: ConceptNodeId) -> Option<&PlacementRecord> {
        self.node_to_placement.get(&node_id).and_then(|&idx| self.placed.get(idx))
    }

    /// Place the first room (entrance) at a specific position
    pub fn place_entrance(
        &mut self,
        template: &RoomTemplateData,
        node_id: ConceptNodeId,
        position: IVec2,
    ) -> Result<IVec2, PlacementError> {
        // Check for overlaps
        if self.check_overlap(position, template.size) {
            return Err(PlacementError::Overlap);
        }

        // Create door records
        let doors: Vec<PlacedDoor> = template.doors.iter().map(|d| PlacedDoor {
            world_position: d.world_position(position, template.size),
            direction: d.direction,
            code: d.code.clone(),
            connected_to: None,
            connected_door_index: None,
            optional: d.optional,
        }).collect();

        // Mark tiles as occupied
        self.mark_occupied(position, template.size);

        // Record placement
        let idx = self.placed.len();
        self.placed.push(PlacementRecord {
            template_id: template.id,
            node_id,
            position,
            size: template.size,
            doors,
        });
        self.node_to_placement.insert(node_id, idx);

        Ok(position)
    }

    /// Place a room connected to an existing room
    pub fn place_connected(
        &mut self,
        template: &RoomTemplateData,
        node_id: ConceptNodeId,
        connect_to: ConceptNodeId,
        preferred_direction: Option<DoorDirection>,
    ) -> Result<IVec2, PlacementError> {
        // Find the source placement
        let source_idx = *self.node_to_placement.get(&connect_to)
            .ok_or(PlacementError::NodeNotFound(connect_to))?;

        // Find an available door on the source room
        let (source_door_idx, source_door) = self.find_open_door(source_idx, preferred_direction)?;

        // Find a matching door on the new template
        let target_door_idx = self.find_matching_door(template, &source_door)?;
        let target_door = &template.doors[target_door_idx];

        // Calculate position that aligns the doors
        let position = self.calculate_aligned_position(
            &self.placed[source_idx],
            source_door_idx,
            template,
            target_door_idx,
        );

        // Check for overlaps
        if self.check_overlap(position, template.size) {
            return Err(PlacementError::Overlap);
        }

        // Create door records
        let mut doors: Vec<PlacedDoor> = template.doors.iter().map(|d| PlacedDoor {
            world_position: d.world_position(position, template.size),
            direction: d.direction,
            code: d.code.clone(),
            connected_to: None,
            connected_door_index: None,
            optional: d.optional,
        }).collect();

        // Connect the doors
        doors[target_door_idx].connected_to = Some(connect_to);
        doors[target_door_idx].connected_door_index = Some(source_door_idx);

        // Mark tiles as occupied
        self.mark_occupied(position, template.size);

        // Record placement
        let new_idx = self.placed.len();
        self.placed.push(PlacementRecord {
            template_id: template.id,
            node_id,
            position,
            size: template.size,
            doors,
        });
        self.node_to_placement.insert(node_id, new_idx);

        // Update the source room's door connection
        self.placed[source_idx].doors[source_door_idx].connected_to = Some(node_id);
        self.placed[source_idx].doors[source_door_idx].connected_door_index = Some(target_door_idx);

        Ok(position)
    }

    /// Find an open (unconnected) door on a placed room
    fn find_open_door(
        &self,
        placement_idx: usize,
        preferred_direction: Option<DoorDirection>,
    ) -> Result<(usize, PlacedDoor), PlacementError> {
        let placement = &self.placed[placement_idx];

        // First try to find one in the preferred direction
        if let Some(dir) = preferred_direction {
            for (i, door) in placement.doors.iter().enumerate() {
                if door.direction == dir && door.connected_to.is_none() {
                    return Ok((i, door.clone()));
                }
            }
        }

        // Fall back to any open door
        for (i, door) in placement.doors.iter().enumerate() {
            if door.connected_to.is_none() && !door.optional {
                return Ok((i, door.clone()));
            }
        }

        // Try optional doors
        for (i, door) in placement.doors.iter().enumerate() {
            if door.connected_to.is_none() {
                return Ok((i, door.clone()));
            }
        }

        Err(PlacementError::NoDoorAvailable)
    }

    /// Find a door on the template that can connect to the source door
    fn find_matching_door(
        &self,
        template: &RoomTemplateData,
        source_door: &PlacedDoor,
    ) -> Result<usize, PlacementError> {
        let needed_direction = source_door.direction.opposite();

        for (i, door) in template.doors.iter().enumerate() {
            if door.direction == needed_direction && door.code.can_connect(&source_door.code) {
                return Ok(i);
            }
        }

        Err(PlacementError::NoDoorMatch)
    }

    /// Calculate the position to place a room so doors align
    fn calculate_aligned_position(
        &self,
        source: &PlacementRecord,
        source_door_idx: usize,
        target_template: &RoomTemplateData,
        target_door_idx: usize,
    ) -> IVec2 {
        let source_door = &source.doors[source_door_idx];
        let target_door = &target_template.doors[target_door_idx];

        // The source door's world position
        let source_pos = source_door.world_position;

        // Gap between rooms (1 tile for the door connection)
        let gap = 1;

        // Calculate where the new room needs to be placed
        match source_door.direction {
            DoorDirection::Right => {
                // New room goes to the right
                // Its left door should align with source's right door
                IVec2::new(
                    source_pos.x + gap,
                    source_pos.y - target_door.offset as i32,
                )
            }
            DoorDirection::Left => {
                // New room goes to the left
                IVec2::new(
                    source_pos.x - gap - target_template.size.x as i32,
                    source_pos.y - target_door.offset as i32,
                )
            }
            DoorDirection::Up => {
                // New room goes above
                IVec2::new(
                    source_pos.x - target_door.offset as i32,
                    source_pos.y + gap,
                )
            }
            DoorDirection::Down => {
                // New room goes below
                IVec2::new(
                    source_pos.x - target_door.offset as i32,
                    source_pos.y - gap - target_template.size.y as i32,
                )
            }
        }
    }

    /// Check if placing a room would overlap existing rooms
    fn check_overlap(&self, position: IVec2, size: UVec2) -> bool {
        for x in 0..size.x as i32 {
            for y in 0..size.y as i32 {
                if self.occupied.contains(&(position + IVec2::new(x, y))) {
                    return true;
                }
            }
        }
        false
    }

    /// Mark tiles as occupied
    fn mark_occupied(&mut self, position: IVec2, size: UVec2) {
        for x in 0..size.x as i32 {
            for y in 0..size.y as i32 {
                self.occupied.insert(position + IVec2::new(x, y));
            }
        }
    }

    /// Get the bounding rectangle of all placed rooms
    pub fn bounds(&self) -> IRect {
        if self.placed.is_empty() {
            return IRect::from_corners(IVec2::ZERO, IVec2::ZERO);
        }

        let mut min = IVec2::new(i32::MAX, i32::MAX);
        let mut max = IVec2::new(i32::MIN, i32::MIN);

        for placement in &self.placed {
            min = min.min(placement.position);
            max = max.max(placement.position + placement.size.as_ivec2());
        }

        IRect::from_corners(min, max)
    }

    /// Clear all placements
    pub fn clear(&mut self) {
        self.occupied.clear();
        self.placed.clear();
        self.node_to_placement.clear();
    }
}

impl Default for RoomPlacer {
    fn default() -> Self {
        Self::new()
    }
}

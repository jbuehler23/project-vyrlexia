//! Door-related types for room connections

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Cardinal direction for doors (side-view perspective)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect, Default)]
pub enum DoorDirection {
    /// Door on the left side of the room
    #[default]
    Left,
    /// Door on the right side of the room
    Right,
    /// Door on the ceiling (ladder up, etc.)
    Up,
    /// Door on the floor (drop down, etc.)
    Down,
}

impl DoorDirection {
    /// Get the opposite direction
    pub fn opposite(&self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }

    /// Get the direction as a unit vector
    pub fn as_vec2(&self) -> Vec2 {
        match self {
            Self::Left => Vec2::NEG_X,
            Self::Right => Vec2::X,
            Self::Up => Vec2::Y,
            Self::Down => Vec2::NEG_Y,
        }
    }

    /// Get the direction as an integer vector
    pub fn as_ivec2(&self) -> IVec2 {
        match self {
            Self::Left => IVec2::NEG_X,
            Self::Right => IVec2::X,
            Self::Up => IVec2::Y,
            Self::Down => IVec2::NEG_Y,
        }
    }

    /// Check if this is a horizontal direction
    pub fn is_horizontal(&self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    /// Check if this is a vertical direction
    pub fn is_vertical(&self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }

    /// Parse from string (for bevy_map integration)
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "left" | "l" => Some(Self::Left),
            "right" | "r" => Some(Self::Right),
            "up" | "u" | "top" => Some(Self::Up),
            "down" | "d" | "bottom" => Some(Self::Down),
            _ => None,
        }
    }
}

impl std::fmt::Display for DoorDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Left => write!(f, "Left"),
            Self::Right => write!(f, "Right"),
            Self::Up => write!(f, "Up"),
            Self::Down => write!(f, "Down"),
        }
    }
}

/// A code used to match doors between rooms
///
/// Doors with matching codes can connect to each other.
/// This allows for different "types" of connections (e.g., normal doors,
/// ladder connections, secret passages).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect)]
pub struct DoorCode(pub String);

impl Default for DoorCode {
    fn default() -> Self {
        Self("default".to_string())
    }
}

impl DoorCode {
    /// Create a new door code
    pub fn new(code: impl Into<String>) -> Self {
        Self(code.into())
    }

    /// The default door code for standard connections
    pub fn standard() -> Self {
        Self::default()
    }

    /// A door code for ladder/vertical connections
    pub fn ladder() -> Self {
        Self::new("ladder")
    }

    /// A door code for secret passages
    pub fn secret() -> Self {
        Self::new("secret")
    }

    /// Check if this door can connect to another
    pub fn can_connect(&self, other: &DoorCode) -> bool {
        self.0 == other.0
    }
}

impl std::fmt::Display for DoorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A door position within a room template
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
pub struct DoorPosition {
    /// Direction the door faces (which side of the room it's on)
    pub direction: DoorDirection,
    /// Position along that edge in tiles (from the room's origin)
    pub offset: u32,
    /// Y position for horizontal doors, X position for vertical doors
    pub secondary_offset: u32,
    /// Door matching code
    pub code: DoorCode,
    /// If true, this door can be walled off during generation
    pub optional: bool,
}

impl DoorPosition {
    /// Create a new required door
    pub fn new(direction: DoorDirection, offset: u32) -> Self {
        Self {
            direction,
            offset,
            secondary_offset: 0,
            code: DoorCode::default(),
            optional: false,
        }
    }

    /// Create a new optional door
    pub fn optional(direction: DoorDirection, offset: u32) -> Self {
        Self {
            direction,
            offset,
            secondary_offset: 0,
            code: DoorCode::default(),
            optional: true,
        }
    }

    /// Set the door code
    pub fn with_code(mut self, code: DoorCode) -> Self {
        self.code = code;
        self
    }

    /// Set the secondary offset
    pub fn with_secondary_offset(mut self, offset: u32) -> Self {
        self.secondary_offset = offset;
        self
    }

    /// Calculate the world position of this door given a room position and size
    pub fn world_position(&self, room_pos: IVec2, room_size: UVec2) -> IVec2 {
        match self.direction {
            DoorDirection::Left => IVec2::new(
                room_pos.x,
                room_pos.y + self.offset as i32,
            ),
            DoorDirection::Right => IVec2::new(
                room_pos.x + room_size.x as i32 - 1,
                room_pos.y + self.offset as i32,
            ),
            DoorDirection::Up => IVec2::new(
                room_pos.x + self.offset as i32,
                room_pos.y + room_size.y as i32 - 1,
            ),
            DoorDirection::Down => IVec2::new(
                room_pos.x + self.offset as i32,
                room_pos.y,
            ),
        }
    }

    /// Check if this door can connect to another door
    pub fn can_connect(&self, other: &DoorPosition) -> bool {
        self.direction == other.direction.opposite() && self.code.can_connect(&other.code)
    }
}

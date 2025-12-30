//! Difficulty curve and pacing zone definitions

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Defines pacing zones for dramatic effect
///
/// Based on Dead Cells' approach of creating peaks and valleys
/// in difficulty to maintain player engagement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect, Default)]
pub enum PacingZone {
    /// High intensity - dense combat, challenging enemies
    Peak,
    /// Medium intensity - building toward a peak
    Rising,
    /// Low intensity - exploration, rest, recovery
    #[default]
    Valley,
    /// Short transition between zones
    Transition,
}

impl PacingZone {
    /// Get the typical difficulty multiplier for this zone
    pub fn default_difficulty_mult(&self) -> f32 {
        match self {
            Self::Peak => 1.3,
            Self::Rising => 1.0,
            Self::Valley => 0.6,
            Self::Transition => 0.8,
        }
    }

    /// Get the typical enemy density multiplier
    pub fn default_density_mult(&self) -> f32 {
        match self {
            Self::Peak => 1.2,
            Self::Rising => 1.0,
            Self::Valley => 0.4,
            Self::Transition => 0.6,
        }
    }

    /// Is this a high-intensity zone?
    pub fn is_intense(&self) -> bool {
        matches!(self, Self::Peak | Self::Rising)
    }
}

impl std::fmt::Display for PacingZone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Peak => write!(f, "Peak"),
            Self::Rising => write!(f, "Rising"),
            Self::Valley => write!(f, "Valley"),
            Self::Transition => write!(f, "Transition"),
        }
    }
}

/// Configuration for a pacing zone in the difficulty curve
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
pub struct PacingZoneConfig {
    /// Type of pacing zone
    pub zone_type: PacingZone,
    /// Number of rooms in this zone
    pub length: u32,
    /// Difficulty multiplier for this zone
    pub difficulty_mult: f32,
    /// Monster density multiplier
    pub density_mult: f32,
}

impl PacingZoneConfig {
    /// Create a new zone config with default multipliers
    pub fn new(zone_type: PacingZone, length: u32) -> Self {
        Self {
            zone_type,
            length,
            difficulty_mult: zone_type.default_difficulty_mult(),
            density_mult: zone_type.default_density_mult(),
        }
    }

    /// Set custom difficulty multiplier
    pub fn with_difficulty(mut self, mult: f32) -> Self {
        self.difficulty_mult = mult;
        self
    }

    /// Set custom density multiplier
    pub fn with_density(mut self, mult: f32) -> Self {
        self.density_mult = mult;
        self
    }
}

impl Default for PacingZoneConfig {
    fn default() -> Self {
        Self::new(PacingZone::Valley, 2)
    }
}

/// Complete difficulty curve definition
///
/// Defines how difficulty should progress through a level,
/// creating peaks and valleys for dramatic effect.
#[derive(Debug, Clone, Serialize, Deserialize, Reflect, Asset)]
pub struct DifficultyCurve {
    /// Sequence of pacing zones
    pub zones: Vec<PacingZoneConfig>,
    /// Base difficulty level (1.0 = standard)
    pub base_difficulty: f32,
    /// How much difficulty increases per room on critical path
    pub progression_rate: f32,
    /// Monster density (monsters per combat tile)
    pub monster_density: f32,
}

impl Default for DifficultyCurve {
    fn default() -> Self {
        Self {
            zones: vec![
                // Gentle start
                PacingZoneConfig::new(PacingZone::Valley, 2),
                // Build up
                PacingZoneConfig::new(PacingZone::Rising, 3),
                // First peak
                PacingZoneConfig::new(PacingZone::Peak, 2),
                // Recovery
                PacingZoneConfig::new(PacingZone::Valley, 2),
                // Build to finale
                PacingZoneConfig::new(PacingZone::Rising, 2),
                // Boss approach
                PacingZoneConfig::new(PacingZone::Peak, 1)
                    .with_difficulty(1.5),
            ],
            base_difficulty: 1.0,
            progression_rate: 0.05,
            monster_density: 0.2,
        }
    }
}

impl DifficultyCurve {
    /// Create a flat difficulty curve (no variation)
    pub fn flat(difficulty: f32) -> Self {
        Self {
            zones: vec![PacingZoneConfig::new(PacingZone::Rising, 100)
                .with_difficulty(difficulty)],
            base_difficulty: difficulty,
            progression_rate: 0.0,
            monster_density: 0.2,
        }
    }

    /// Create a gradually increasing curve
    pub fn ascending() -> Self {
        Self {
            zones: vec![
                PacingZoneConfig::new(PacingZone::Valley, 3),
                PacingZoneConfig::new(PacingZone::Rising, 4),
                PacingZoneConfig::new(PacingZone::Peak, 3),
            ],
            base_difficulty: 0.8,
            progression_rate: 0.08,
            monster_density: 0.2,
        }
    }

    /// Create a highly varied curve with frequent peaks
    pub fn intense() -> Self {
        Self {
            zones: vec![
                PacingZoneConfig::new(PacingZone::Peak, 2),
                PacingZoneConfig::new(PacingZone::Valley, 1),
                PacingZoneConfig::new(PacingZone::Peak, 2),
                PacingZoneConfig::new(PacingZone::Valley, 1),
                PacingZoneConfig::new(PacingZone::Peak, 3),
            ],
            base_difficulty: 1.2,
            progression_rate: 0.03,
            monster_density: 0.25,
        }
    }

    /// Get total length in rooms
    pub fn total_length(&self) -> u32 {
        self.zones.iter().map(|z| z.length).sum()
    }

    /// Get the zone config for a given room index on the critical path
    pub fn zone_at(&self, room_index: u32) -> Option<&PacingZoneConfig> {
        let mut cumulative = 0;
        for zone in &self.zones {
            cumulative += zone.length;
            if room_index < cumulative {
                return Some(zone);
            }
        }
        self.zones.last()
    }

    /// Calculate difficulty for a specific room
    pub fn difficulty_at(&self, room_index: u32) -> f32 {
        let zone = self.zone_at(room_index);
        let zone_mult = zone.map(|z| z.difficulty_mult).unwrap_or(1.0);
        let progression = self.progression_rate * room_index as f32;

        (self.base_difficulty + progression) * zone_mult
    }

    /// Calculate monster density for a specific room
    pub fn density_at(&self, room_index: u32) -> f32 {
        let zone = self.zone_at(room_index);
        let zone_mult = zone.map(|z| z.density_mult).unwrap_or(1.0);

        self.monster_density * zone_mult
    }
}

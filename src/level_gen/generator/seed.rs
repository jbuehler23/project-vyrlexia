//! Generation seed and RNG handling

use bevy::prelude::*;
use rand::{SeedableRng, rngs::StdRng};
use serde::{Deserialize, Serialize};
use crate::level_gen::world_graph::BiomeId;

/// A deterministic seed for level generation
///
/// Using the same seed will always produce the same level layout,
/// enabling features like shared daily challenges or bug reproduction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Reflect, Default)]
pub struct GenerationSeed(pub u64);

impl GenerationSeed {
    /// Create a new seed with a specific value
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    /// Generate a random seed
    pub fn random() -> Self {
        Self(rand::random())
    }

    /// Create a deterministic RNG from this seed
    pub fn to_rng(&self) -> StdRng {
        StdRng::seed_from_u64(self.0)
    }

    /// Derive a sub-seed for a specific purpose
    ///
    /// This allows different systems to have their own RNG streams
    /// while still being deterministic from the main seed.
    pub fn derive(&self, purpose: &str) -> Self {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        self.0.hash(&mut hasher);
        purpose.hash(&mut hasher);
        Self(hasher.finish())
    }
}

impl std::fmt::Display for GenerationSeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<u64> for GenerationSeed {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl std::str::FromStr for GenerationSeed {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}

/// Context for an ongoing level generation
#[derive(Resource)]
pub struct GenerationContext {
    /// The seed being used for this generation
    pub seed: GenerationSeed,
    /// The random number generator
    pub rng: StdRng,
    /// Which biome is being generated
    pub current_biome: BiomeId,
    /// Generation start time (for metrics)
    pub start_time: std::time::Instant,
}

impl GenerationContext {
    /// Create a new generation context
    pub fn new(seed: GenerationSeed, biome: BiomeId) -> Self {
        Self {
            rng: seed.to_rng(),
            seed,
            current_biome: biome,
            start_time: std::time::Instant::now(),
        }
    }

    /// Get elapsed time since generation started
    pub fn elapsed_ms(&self) -> f32 {
        self.start_time.elapsed().as_secs_f32() * 1000.0
    }
}

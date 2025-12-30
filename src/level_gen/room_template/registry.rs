//! Room template registry for storing and querying templates

use bevy::prelude::*;
use std::collections::HashMap;
use super::template::{RoomTemplateId, RoomTemplateData, RoomLoader, RoomLoadError};
use super::door::DoorDirection;
use crate::level_gen::concept_graph::{NodeType, NodeConstraints};

/// Central registry of all loaded room templates
///
/// Provides fast lookups by ID, biome group, and room type.
#[derive(Resource, Default)]
pub struct RoomTemplateRegistry {
    /// Templates indexed by ID
    templates: HashMap<RoomTemplateId, RoomTemplateData>,
    /// Templates grouped by biome group name
    by_group: HashMap<String, Vec<RoomTemplateId>>,
    /// Templates grouped by room type
    by_type: HashMap<NodeType, Vec<RoomTemplateId>>,
    /// The loader implementation (if set)
    loader: Option<Box<dyn RoomLoader>>,
    /// Next ID for auto-generated IDs
    next_id: u64,
}

impl RoomTemplateRegistry {
    /// Create a new empty registry
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the room loader implementation
    pub fn set_loader(&mut self, loader: impl RoomLoader) {
        self.loader = Some(Box::new(loader));
    }

    /// Register a template in the registry
    pub fn register(&mut self, template: RoomTemplateData) {
        let id = template.id;

        // Index by biome group
        for group in &template.biome_groups {
            self.by_group
                .entry(group.clone())
                .or_default()
                .push(id);
        }

        // Index by room type
        self.by_type
            .entry(template.room_type)
            .or_default()
            .push(id);

        // Update next_id if needed
        if id.0 >= self.next_id {
            self.next_id = id.0 + 1;
        }

        self.templates.insert(id, template);
    }

    /// Generate a unique template ID
    pub fn generate_id(&mut self) -> RoomTemplateId {
        let id = RoomTemplateId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Get a template by ID
    pub fn get(&self, id: RoomTemplateId) -> Option<&RoomTemplateData> {
        self.templates.get(&id)
    }

    /// Get all templates
    pub fn all(&self) -> impl Iterator<Item = &RoomTemplateData> {
        self.templates.values()
    }

    /// Get templates by biome group
    pub fn get_by_group(&self, group: &str) -> Vec<&RoomTemplateData> {
        self.by_group
            .get(group)
            .map(|ids| ids.iter().filter_map(|id| self.templates.get(id)).collect())
            .unwrap_or_default()
    }

    /// Get templates by room type
    pub fn get_by_type(&self, room_type: NodeType) -> Vec<&RoomTemplateData> {
        self.by_type
            .get(&room_type)
            .map(|ids| ids.iter().filter_map(|id| self.templates.get(id)).collect())
            .unwrap_or_default()
    }

    /// Get the count of registered templates
    pub fn len(&self) -> usize {
        self.templates.len()
    }

    /// Check if the registry is empty
    pub fn is_empty(&self) -> bool {
        self.templates.is_empty()
    }

    /// Find templates matching constraints
    pub fn find_matching(
        &self,
        biome_groups: &[String],
        room_type: NodeType,
        constraints: &NodeConstraints,
    ) -> Vec<&RoomTemplateData> {
        // Get candidate templates from biome groups
        let mut candidates: Vec<&RoomTemplateData> = Vec::new();

        for group in biome_groups {
            candidates.extend(self.get_by_group(group));
        }

        // Filter by room type
        candidates.retain(|t| t.room_type == room_type);

        // Filter by constraints
        candidates.retain(|t| self.matches_constraints(t, constraints));

        // Remove duplicates (template might be in multiple groups)
        candidates.sort_by_key(|t| t.id.0);
        candidates.dedup_by_key(|t| t.id);

        candidates
    }

    /// Check if a template matches the given constraints
    fn matches_constraints(&self, template: &RoomTemplateData, constraints: &NodeConstraints) -> bool {
        // Check door count
        let door_count = template.doors.len() as u8;
        if let Some(min) = constraints.min_doors {
            if door_count < min {
                return false;
            }
        }
        if let Some(max) = constraints.max_doors {
            if door_count > max {
                return false;
            }
        }

        // Check required door directions
        for required_dir in &constraints.required_doors {
            if !template.has_door(*required_dir) {
                return false;
            }
        }

        // Check forbidden door directions (only check non-optional doors)
        for forbidden_dir in &constraints.forbidden_doors {
            if template.has_required_door(*forbidden_dir) {
                return false;
            }
        }

        // Check size constraints
        if let Some(min_size) = constraints.min_size {
            if template.size.x < min_size.x || template.size.y < min_size.y {
                return false;
            }
        }
        if let Some(max_size) = constraints.max_size {
            if template.size.x > max_size.x || template.size.y > max_size.y {
                return false;
            }
        }

        // Check required tags
        for required_tag in &constraints.required_tags {
            if !template.tags.contains(required_tag) {
                return false;
            }
        }

        // Check forbidden tags
        for forbidden_tag in &constraints.forbidden_tags {
            if template.tags.contains(forbidden_tag) {
                return false;
            }
        }

        true
    }

    /// Load a template from the configured loader
    pub fn load(&mut self, path: &str) -> Result<RoomTemplateId, RoomLoadError> {
        let loader = self.loader.as_ref().ok_or_else(|| {
            RoomLoadError::InvalidFormat("No room loader configured".to_string())
        })?;

        let template = loader.load_metadata(path)?;
        let id = template.id;
        self.register(template);
        Ok(id)
    }

    /// Load all templates from the configured loader
    pub fn load_all(&mut self) -> Result<Vec<RoomTemplateId>, RoomLoadError> {
        let loader = self.loader.as_ref().ok_or_else(|| {
            RoomLoadError::InvalidFormat("No room loader configured".to_string())
        })?;

        // Collect paths first to avoid borrow conflict
        let paths: Vec<String> = loader.list_templates();

        // Collect templates to register (avoiding borrow of self while loader is borrowed)
        let mut templates_to_register = Vec::new();
        for path in &paths {
            match loader.load_metadata(path) {
                Ok(template) => {
                    templates_to_register.push(template);
                }
                Err(e) => {
                    warn!("Failed to load template {}: {}", path, e);
                }
            }
        }

        // Now register all templates
        let mut ids = Vec::new();
        for template in templates_to_register {
            let id = template.id;
            self.register(template);
            ids.push(id);
        }

        Ok(ids)
    }
}

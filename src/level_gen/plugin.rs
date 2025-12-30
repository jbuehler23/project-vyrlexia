//! Level generation plugin

use bevy::prelude::*;
use crate::level_gen::world_graph::{WorldGraph, BiomeId, BiomeDefinition, BiomeConnection};
use crate::level_gen::concept_graph::ConceptGraph;
use crate::level_gen::room_template::{
    RoomTemplateRegistry, RoomTemplateData, RoomTemplateId,
    DoorDirection, DoorPosition, DoorCode,
};
use crate::level_gen::generator::{GenerateLevelEvent, GenerationCompleteEvent, generate_level_system};
use crate::level_gen::output::{GeneratedLayout, CurrentLayout};
use crate::level_gen::pacing::{DifficultyCurve, PacingDirector};
use crate::level_gen::concept_graph::NodeType;

/// Plugin for the level generation system
pub struct LevelGenerationPlugin;

impl Plugin for LevelGenerationPlugin {
    fn build(&self, app: &mut App) {
        app
            // Register asset types
            .init_asset::<ConceptGraph>()
            .init_asset::<BiomeDefinition>()
            .init_asset::<DifficultyCurve>()
            .init_asset::<RoomTemplateData>()

            // Initialize resources
            .init_resource::<RoomTemplateRegistry>()
            .init_resource::<PacingDirector>()
            .init_resource::<CurrentLayout>()

            // Register messages
            .add_message::<GenerateLevelEvent>()
            .add_message::<GenerationCompleteEvent>()

            // Add systems
            .add_systems(Startup, setup_level_generation)
            .add_systems(Update, (
                generate_level_system,
                handle_generation_complete,
            ).chain());
    }
}

/// Setup system that initializes default resources
fn setup_level_generation(
    mut commands: Commands,
    mut registry: ResMut<RoomTemplateRegistry>,
) {
    // Create a default world graph for testing
    let world_graph = create_test_world_graph();
    commands.insert_resource(world_graph);

    // Register some test templates
    register_test_templates(&mut registry);

    info!("Level generation system initialized with {} templates", registry.len());
}

/// Handle generation complete messages
fn handle_generation_complete(
    mut events: MessageReader<GenerationCompleteEvent>,
    mut current_layout: ResMut<CurrentLayout>,
    pacing_director: Res<PacingDirector>,
) {
    for event in events.read() {
        info!(
            "Level generated: {} rooms, seed {}, took {:.2}ms",
            event.layout.rooms.len(),
            event.layout.seed,
            event.generation_time_ms
        );

        // Assign pacing
        let pacing = pacing_director.assign_pacing(&event.layout);
        let summary = pacing_director.summarize(&pacing);

        info!(
            "Pacing: {} critical path rooms, {} peaks, {} valleys, avg difficulty {:.2}",
            summary.critical_path_rooms,
            summary.peak_count,
            summary.valley_count,
            summary.average_difficulty
        );

        // Store the layout
        current_layout.set(event.layout.clone());
    }
}

/// Create a test world graph for development
fn create_test_world_graph() -> WorldGraph {
    WorldGraph {
        biomes: vec![
            BiomeDefinition {
                id: BiomeId(1),
                name: "Prison".to_string(),
                concept_graph: "graphs/prison.ron".to_string(),
                template_groups: vec!["prison".to_string(), "common".to_string()],
                theme: "prison".to_string(),
                difficulty_base: 1.0,
            },
            BiomeDefinition {
                id: BiomeId(2),
                name: "Sewers".to_string(),
                concept_graph: "graphs/sewers.ron".to_string(),
                template_groups: vec!["sewers".to_string(), "common".to_string()],
                theme: "sewers".to_string(),
                difficulty_base: 1.3,
            },
        ],
        connections: vec![
            BiomeConnection::new(BiomeId(1), BiomeId(2)),
        ],
        starting_biome: BiomeId(1),
        ending_biomes: vec![BiomeId(2)],
    }
}

/// Register test room templates for development
fn register_test_templates(registry: &mut RoomTemplateRegistry) {
    // Entrance room
    registry.register(
        RoomTemplateData::new(1, "Prison Entrance", 20, 12)
            .of_type(NodeType::Entrance)
            .with_door(DoorPosition::new(DoorDirection::Right, 4))
            .in_biome("prison")
            .in_biome("common")
            .with_tag("entrance")
    );

    // Exit room
    registry.register(
        RoomTemplateData::new(2, "Prison Exit", 20, 12)
            .of_type(NodeType::Exit)
            .with_door(DoorPosition::new(DoorDirection::Left, 4))
            .in_biome("prison")
            .in_biome("common")
            .with_tag("exit")
    );

    // Combat rooms
    registry.register(
        RoomTemplateData::new(10, "Small Combat Cell", 16, 10)
            .of_type(NodeType::Combat)
            .with_door(DoorPosition::new(DoorDirection::Left, 3))
            .with_door(DoorPosition::new(DoorDirection::Right, 3))
            .in_biome("prison")
            .in_biome("common")
            .with_tag("small")
            .with_combat_tiles(20)
            .with_difficulty(0.8)
    );

    registry.register(
        RoomTemplateData::new(11, "Medium Combat Hall", 24, 14)
            .of_type(NodeType::Combat)
            .with_door(DoorPosition::new(DoorDirection::Left, 5))
            .with_door(DoorPosition::new(DoorDirection::Right, 5))
            .with_door(DoorPosition::optional(DoorDirection::Up, 12))
            .in_biome("prison")
            .in_biome("common")
            .with_tag("medium")
            .with_combat_tiles(40)
            .with_difficulty(1.0)
    );

    registry.register(
        RoomTemplateData::new(12, "Large Combat Arena", 32, 16)
            .of_type(NodeType::Combat)
            .with_door(DoorPosition::new(DoorDirection::Left, 6))
            .with_door(DoorPosition::new(DoorDirection::Right, 6))
            .with_door(DoorPosition::optional(DoorDirection::Up, 16))
            .with_door(DoorPosition::optional(DoorDirection::Down, 16))
            .in_biome("prison")
            .in_biome("common")
            .with_tag("large")
            .with_combat_tiles(80)
            .with_difficulty(1.2)
    );

    // Treasure room - can be accessed from multiple directions
    registry.register(
        RoomTemplateData::new(20, "Hidden Treasure", 12, 10)
            .of_type(NodeType::Treasure)
            .with_door(DoorPosition::new(DoorDirection::Left, 4))
            .with_door(DoorPosition::new(DoorDirection::Down, 6))
            .in_biome("prison")
            .in_biome("common")
            .with_tag("treasure")
    );

    // Shop room
    registry.register(
        RoomTemplateData::new(30, "Merchant's Corner", 16, 12)
            .of_type(NodeType::Shop)
            .with_door(DoorPosition::new(DoorDirection::Left, 4))
            .with_door(DoorPosition::new(DoorDirection::Right, 4))
            .in_biome("common")
            .with_tag("shop")
    );

    // Transition corridors
    registry.register(
        RoomTemplateData::new(40, "Horizontal Corridor", 12, 8)
            .of_type(NodeType::Transition)
            .with_door(DoorPosition::new(DoorDirection::Left, 3))
            .with_door(DoorPosition::new(DoorDirection::Right, 3))
            .in_biome("common")
            .with_tag("corridor")
    );

    registry.register(
        RoomTemplateData::new(41, "Vertical Shaft", 8, 16)
            .of_type(NodeType::Transition)
            .with_door(DoorPosition::new(DoorDirection::Up, 4).with_code(DoorCode::ladder()))
            .with_door(DoorPosition::new(DoorDirection::Down, 4).with_code(DoorCode::ladder()))
            .in_biome("common")
            .with_tag("corridor")
            .with_tag("vertical")
    );
}

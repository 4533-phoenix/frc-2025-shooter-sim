use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

// Declare the modules
mod ballistics;
mod fuel;
mod hub;
mod setup;
mod simulation;

// Import the plugins we created
use fuel::FuelPlugin;
use hub::HubPlugin;
use setup::ScenePlugin;
use simulation::SimulationPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        // Add Physics
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
        // Add our custom Game Plugins
        .add_plugins((ScenePlugin, FuelPlugin, HubPlugin, SimulationPlugin))
        .run();
}

use bevy::{color::palettes::css::*, prelude::*};
use bevy_rapier3d::prelude::*;

pub struct FuelPlugin;

impl Plugin for FuelPlugin {
    fn build(&self, _app: &mut App) {
        // We do not spawn fuel at startup anymore.
        // We can register the Fuel component here if we add one.
    }
}

// Marker component for Fuel (Balls)
#[derive(Component)]
pub struct Fuel;

// Marker component for balls that have already been counted as scored
#[derive(Component)]
pub struct Scored;

pub fn spawn_fuel_ball(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    position: Vec3,
    launch_velocity: Vec3,
    robot_velocity: Vec3,
) {
    let fuel_radius: f32 = 0.075;
    let fuel_mass: f32 = 0.215;

    let final_velocity = launch_velocity + robot_velocity;

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(fuel_radius).mesh().ico(5).unwrap())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::from(YELLOW),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_translation(position),
        Velocity::linear(final_velocity),
        RigidBody::Dynamic,
        Collider::ball(fuel_radius),
        ColliderMassProperties::Mass(fuel_mass),
        Restitution::coefficient(0.65),
        Friction::coefficient(0.8),
        Damping {
            linear_damping: 0.0,
            angular_damping: 0.0,
        },
        Ccd::enabled(),
        Fuel,
        Lifetime(Timer::from_seconds(5.0, TimerMode::Once)),
    ));
}

#[derive(Component)]
pub struct Lifetime(pub Timer);

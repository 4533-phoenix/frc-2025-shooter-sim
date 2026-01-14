use crate::ballistics;
use crate::fuel;
use bevy::{color::palettes::css::*, prelude::*};
use rand::prelude::*;
use std::time::Duration;

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SimulationManager>()
            .add_systems(Update, (run_simulation, cleanup_balls, check_scoring));
    }
}

struct TestScenario {
    pub start_position: Vec3,
    pub velocity: Vec3,
}

#[derive(Resource)]
struct SimulationManager {
    scenarios: Vec<TestScenario>,
    current_scenario_idx: usize,
    balls_launched: usize,
    balls_scored: usize,
    timer: Timer,
    state: SimState,
    robot_entity: Option<Entity>,
    current_robot_pos: Vec3,
}

#[derive(PartialEq)]
enum SimState {
    Launching,
    Cooldown,
    Finished,
}

impl Default for SimulationManager {
    fn default() -> Self {
        Self {
            scenarios: vec![
                TestScenario {
                    start_position: Vec3::new(2.5, 0.5, 2.5),
                    velocity: Vec3::ZERO,
                },
                TestScenario {
                    start_position: Vec3::new(-2.5, 0.5, 2.5),
                    velocity: Vec3::ZERO,
                },
                TestScenario {
                    start_position: Vec3::new(-4.0, 0.5, 4.0),
                    velocity: Vec3::new(2.0, 0.0, 0.0),
                },
                TestScenario {
                    start_position: Vec3::new(5.0, 0.5, 5.0),
                    velocity: Vec3::new(-1.0, 0.0, -1.0),
                },
                TestScenario {
                    start_position: Vec3::new(-3.0, 0.5, 3.0),
                    velocity: Vec3::new(3.0, 0.0, 0.0),
                },
                TestScenario {
                    start_position: Vec3::new(2.0, 0.5, 0.0),
                    velocity: Vec3::new(2.0, 0.0, 0.0),
                },
                TestScenario {
                    start_position: Vec3::new(-6.0, 0.5, 2.0),
                    velocity: Vec3::new(5.0, 0.0, 0.0),
                },
            ],
            current_scenario_idx: 0,
            balls_launched: 0,
            balls_scored: 0,
            timer: Timer::from_seconds(0.2, TimerMode::Repeating),
            state: SimState::Launching,
            robot_entity: None,
            current_robot_pos: Vec3::ZERO,
        }
    }
}

fn run_simulation(
    mut commands: Commands,
    time: Res<Time>,
    mut sim: ResMut<SimulationManager>,
    mut transform_query: Query<&mut Transform>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    sim.timer.tick(time.delta());

    if sim.robot_entity.is_none() && sim.current_scenario_idx < sim.scenarios.len() {
        let start_pos = sim.scenarios[sim.current_scenario_idx].start_position;
        sim.current_robot_pos = start_pos;
        spawn_robot(
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut sim,
            start_pos,
        );
    }

    if sim.state == SimState::Launching && sim.current_scenario_idx < sim.scenarios.len() {
        let velocity = sim.scenarios[sim.current_scenario_idx].velocity;
        if velocity != Vec3::ZERO {
            sim.current_robot_pos += velocity * time.delta_secs();

            if let Some(entity) = sim.robot_entity {
                if let Ok(mut transform) = transform_query.get_mut(entity) {
                    transform.translation = sim.current_robot_pos - Vec3::new(0.0, 0.2, 0.0);
                }
            }
        }
    }

    match sim.state {
        SimState::Launching => {
            if sim.timer.just_finished() {
                if sim.balls_launched >= 10 {
                    sim.state = SimState::Cooldown;
                    sim.timer.set_duration(Duration::from_secs(3));
                    sim.timer.reset();
                    println!(
                        "Launching Complete for Scenario {}. Waiting for balls to land...",
                        sim.current_scenario_idx
                    );
                } else if sim.current_scenario_idx < sim.scenarios.len() {
                    let pos = sim.current_robot_pos;
                    let vel = sim.scenarios[sim.current_scenario_idx].velocity;

                    let firing_state = ballistics::FiringState {
                        position: pos,
                        shooter_velocity: vel,
                        max_velocity: 8.5,
                        min_angle: 15.0_f32.to_radians(),
                        max_angle: 75.0_f32.to_radians(),
                    };

                    let mut launch_velocity = ballistics::solve_firing_solution(&firing_state);

                    if launch_velocity != Vec3::ZERO {
                        let mut rng = rand::rng();
                        let speed_variance = rng.random_range(0.98..1.02);
                        launch_velocity *= speed_variance;

                        let jitter = Vec3::new(
                            rng.random_range(-0.1..0.1),
                            rng.random_range(-0.1..0.1),
                            rng.random_range(-0.1..0.1),
                        );
                        launch_velocity += jitter;
                    }

                    fuel::spawn_fuel_ball(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        pos,
                        launch_velocity,
                        vel,
                    );

                    sim.balls_launched += 1;
                } else {
                    sim.state = SimState::Finished;
                    println!("Finished.");
                }
            }
        }
        SimState::Cooldown => {
            if sim.timer.just_finished() {
                println!(
                    "Finished Scenario {} ({}/10 Scored).",
                    sim.current_scenario_idx, sim.balls_scored
                );

                sim.current_scenario_idx += 1;
                sim.balls_launched = 0;
                sim.balls_scored = 0;

                if sim.current_scenario_idx >= sim.scenarios.len() {
                    sim.state = SimState::Finished;
                    println!("Finished.");
                } else {
                    sim.state = SimState::Launching;
                    sim.timer.set_duration(Duration::from_secs_f32(0.2));
                    sim.timer.reset();
                    println!("Starting Scenario {}...", sim.current_scenario_idx);

                    let new_start = sim.scenarios[sim.current_scenario_idx].start_position;
                    sim.current_robot_pos = new_start;
                    spawn_robot(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        &mut sim,
                        new_start,
                    );
                }
            }
        }
        SimState::Finished => {}
    }
}

fn spawn_robot(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    sim: &mut ResMut<SimulationManager>,
    position: Vec3,
) {
    if let Some(entity) = sim.robot_entity {
        commands.entity(entity).despawn();
    }

    let robot_size = Vec3::new(0.6, 0.1, 0.6);
    let robot_mesh = meshes.add(Cuboid::from_size(robot_size));
    let robot_mat = materials.add(Color::from(BLUE));

    let entity = commands
        .spawn((
            Mesh3d(robot_mesh),
            MeshMaterial3d(robot_mat),
            Transform::from_translation(position - Vec3::new(0.0, 0.2, 0.0)),
        ))
        .id();

    sim.robot_entity = Some(entity);
}

fn cleanup_balls(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut fuel::Lifetime, &Transform), With<fuel::Fuel>>,
) {
    for (entity, mut lifetime, transform) in query.iter_mut() {
        lifetime.0.tick(time.delta());

        if lifetime.0.is_finished() || transform.translation.y < -2.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn check_scoring(
    mut commands: Commands,
    mut sim: ResMut<SimulationManager>,
    query: Query<(Entity, &Transform), (With<fuel::Fuel>, Without<fuel::Scored>)>,
) {
    let hub_center = Vec3::ZERO;
    let score_radius: f32 = 0.6;
    let score_height_max = 1.5;
    let score_height_min = 0.5;

    for (entity, transform) in query.iter() {
        let pos = transform.translation;
        let dist_sq = (pos.x - hub_center.x).powi(2) + (pos.z - hub_center.z).powi(2);

        if dist_sq < score_radius.powi(2) && pos.y < score_height_max && pos.y > score_height_min {
            sim.balls_scored += 1;
            commands.entity(entity).insert(fuel::Scored);
        }
    }
}

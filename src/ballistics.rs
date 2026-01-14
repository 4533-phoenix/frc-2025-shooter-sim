use bevy::prelude::Vec3;

const GRAVITY: f32 = 9.81;
const MAX_ITERATIONS: usize = 20;
const VELOCITY_SAFETY_FACTOR: f32 = 1.0;

const IDEAL_TARGET_Y: f32 = 1.0;
const IDEAL_ENTRY_DEG: f32 = 60.0;
const ACCEPTABLE_TARGET_Y: f32 = 1.5;
const ACCEPTABLE_ENTRY_DEG: f32 = 30.0;
const SOLVER_STEPS: usize = 10;

pub struct FiringState {
    pub position: Vec3,
    pub shooter_velocity: Vec3,
    pub max_velocity: f32,
    pub min_angle: f32,
    pub max_angle: f32,
}

pub fn solve_firing_solution(state: &FiringState) -> Vec3 {
    for i in 0..=SOLVER_STEPS {
        let t = i as f32 / SOLVER_STEPS as f32;
        let target_y = IDEAL_TARGET_Y + (ACCEPTABLE_TARGET_Y - IDEAL_TARGET_Y) * t;
        let min_entry = IDEAL_ENTRY_DEG + (ACCEPTABLE_ENTRY_DEG - IDEAL_ENTRY_DEG) * t;

        let solution = calculate_launch_velocity(state, Vec3::new(0.0, target_y, 0.0), min_entry.to_radians());
        if solution != Vec3::ZERO {
            return solution;
        }
    }
    Vec3::ZERO
}

fn calculate_launch_velocity(state: &FiringState, target: Vec3, min_entry_rad: f32) -> Vec3 {
    let d_vec = target - state.position;
    let dx = (d_vec.x.powi(2) + d_vec.z.powi(2)).sqrt();
    let dy = d_vec.y;
    let dir_flat = Vec3::new(d_vec.x, 0.0, d_vec.z).normalize_or_zero();

    let v_rob_par = state.shooter_velocity.dot(dir_flat);
    let v_rob_perp = state.shooter_velocity - dir_flat * v_rob_par;
    
    let v_max_sq = state.max_velocity.powi(2) - v_rob_perp.length_squared();
    if v_max_sq <= 0.0 { return Vec3::ZERO; }
    
    let v_safe_limit = v_max_sq.sqrt() * VELOCITY_SAFETY_FACTOR;
    let step_size = (state.max_angle - state.min_angle) / MAX_ITERATIONS as f32;
    let mut best_shot: Option<(f32, f32, f32)> = None;

    for i in 0..=MAX_ITERATIONS {
        let angle = state.max_angle - (i as f32 * step_size);
        if let Some((v_muzzle, v_world)) = solve_arc(angle, dx, dy, v_rob_par, min_entry_rad) {
            if v_muzzle <= v_safe_limit {
                match best_shot {
                    None => best_shot = Some((v_muzzle, v_world, angle)),
                    Some((current_min_v, _, _)) if v_muzzle < current_min_v => {
                        best_shot = Some((v_muzzle, v_world, angle));
                    }
                    _ => {}
                }
            }
        }
    }

    if let Some((_, v_world, best_angle)) = best_shot {
         let (sin_p, cos_p) = best_angle.sin_cos();
         let ideal_vel = Vec3::new(dir_flat.x * cos_p * v_world, sin_p * v_world, dir_flat.z * cos_p * v_world);
         return ideal_vel - state.shooter_velocity;
    }
    
    Vec3::ZERO
}

fn solve_arc(angle: f32, dx: f32, dy: f32, v_rob_par: f32, min_entry: f32) -> Option<(f32, f32)> {  
    let (sin_a, cos_a) = angle.sin_cos();
    let denom = dx * (sin_a/cos_a) - dy;
    
    if denom <= 0.0 { return None; } 
    
    let v_world_sq = (GRAVITY * dx.powi(2)) / (2.0 * cos_a.powi(2) * denom);
    if v_world_sq < 0.0 { return None; }
    let v_world = v_world_sq.sqrt();
    
    let vx = v_world * cos_a;
    let vy_impact = (v_world * sin_a) - (GRAVITY * dx / vx);
    
    if vy_impact.atan2(vx) > -min_entry { return None; }

    let v_muzzle_sq = (vx - v_rob_par).powi(2) + (v_world * sin_a).powi(2);
    Some((v_muzzle_sq.sqrt(), v_world))
}

use bevy::{
    asset::RenderAssetUsages, color::palettes::css::*, mesh::Indices, prelude::*,
    render::render_resource::PrimitiveTopology,
};
use bevy_rapier3d::prelude::*;
use std::f32::consts::PI;

pub struct HubPlugin;

impl Plugin for HubPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_custom_hex_hub);
    }
}

fn spawn_custom_hex_hub(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // --- DIMENSIONS (Inches) ---
    let top_side_length_in: f32 = 23.758854;
    let bot_side_length_in: f32 = 13.569858;
    let panel_slant_height_in: f32 = 18.368473;

    // --- CALCULATIONS (Meters) ---
    let in_to_m: f32 = 0.0254;
    let top_radius = top_side_length_in * in_to_m;
    let bot_radius = bot_side_length_in * in_to_m;
    let slant_height = panel_slant_height_in * in_to_m;

    let run = top_radius - bot_radius;
    let funnel_height = (slant_height.powi(2) - run.powi(2)).sqrt().max(0.001);

    let bot_y: f32 = 1.0;
    let top_y: f32 = bot_y + funnel_height;

    // --- MESH GENERATION ---
    let mut positions: Vec<Vec3> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut rapier_indices: Vec<[u32; 3]> = Vec::new();
    let mut bevy_indices: Vec<u32> = Vec::new();

    for i in 0..6 {
        let angle_curr = (i as f32) * (PI / 3.0);
        let angle_next = ((i + 1) as f32) * (PI / 3.0);

        let t1 = Vec3::new(
            angle_curr.cos() * top_radius,
            top_y,
            angle_curr.sin() * top_radius,
        );
        let t2 = Vec3::new(
            angle_next.cos() * top_radius,
            top_y,
            angle_next.sin() * top_radius,
        );
        let b1 = Vec3::new(
            angle_curr.cos() * bot_radius,
            bot_y,
            angle_curr.sin() * bot_radius,
        );
        let b2 = Vec3::new(
            angle_next.cos() * bot_radius,
            bot_y,
            angle_next.sin() * bot_radius,
        );

        let idx = positions.len() as u32;

        positions.push(t1);
        positions.push(t2);
        positions.push(b1);
        positions.push(b2);

        let up = t1 - b1;
        let right = b2 - b1;
        let normal = right.cross(up).normalize();
        for _ in 0..4 {
            normals.push(normal);
        }

        rapier_indices.push([idx, idx + 2, idx + 1]);
        bevy_indices.extend_from_slice(&[idx, idx + 2, idx + 1]);

        rapier_indices.push([idx + 1, idx + 2, idx + 3]);
        bevy_indices.extend_from_slice(&[idx + 1, idx + 2, idx + 3]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_indices(Indices::U32(bevy_indices));

    let collider = Collider::trimesh(positions, rapier_indices).unwrap();

    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::from(RED),
            cull_mode: None,
            ..default()
        })),
        Transform::default(),
        RigidBody::Fixed,
        collider,
    ));

    // --- DEFLECTOR PANEL ---
    let panel_length_m = 36.416 * in_to_m;
    let panel_width_m = 43.750 * in_to_m;
    let panel_angle_rad: f32 = 0.357;
    let dist_below_hopper_m = 12.0 * in_to_m;

    let panel_thickness = 0.02; // Thin board

    // Position: Centered under the hopper, tilted
    let panel_pos = Vec3::new(0.0, bot_y - dist_below_hopper_m, 0.0);
    let panel_rot = Quat::from_rotation_x(panel_angle_rad);

    let panel_mesh = meshes.add(Cuboid::new(panel_width_m, panel_thickness, panel_length_m));
    let panel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.3, 0.3), // Dark grey
        ..default()
    });

    commands.spawn((
        Mesh3d(panel_mesh),
        MeshMaterial3d(panel_mat.clone()), // Share material
        Transform::from_translation(panel_pos).with_rotation(panel_rot),
        RigidBody::Fixed,
        Collider::cuboid(
            panel_width_m / 2.0,
            panel_thickness / 2.0,
            panel_length_m / 2.0,
        ),
    ));

    // --- COLLECTION BOX ---
    // 1. Translucent Top Panel with Hex Cutout (at bot_y)
    // 2. Side Walls (Left, Right, Back) enclosing the space between Top Panel and Slanted Panel

    let box_half_w = panel_width_m / 2.0;
    let box_half_l = (panel_length_m * panel_angle_rad.cos()) / 2.0;

    // -- TOP PANEL --
    // We construct a mesh that fills the area between the Inner Hexagon and the Outer Box Rectangle.
    // To do this robustly without gaps, we explicitly triangulate the 6 sectors, including box corners where needed.

    let mut top_positions: Vec<Vec3> = Vec::new();
    let mut top_normals: Vec<Vec3> = Vec::new();
    let mut top_indices: Vec<u32> = Vec::new();

    // 1. Inner Hexagon Vertices (H0-H5)
    let mut inner_verts: Vec<Vec3> = Vec::new();
    for i in 0..6 {
        let angle = (i as f32) * (PI / 3.0);
        inner_verts.push(Vec3::new(
            angle.cos() * bot_radius,
            0.0,
            angle.sin() * bot_radius,
        ));
    }

    // 2. Projected Points on Box Boundary (P0-P5)
    // These correspond to the hexagon rays hitting the box walls.
    let mut proj_verts: Vec<Vec3> = Vec::new();
    for i in 0..6 {
        let angle = (i as f32) * (PI / 3.0);
        let cos_a = angle.cos();
        let sin_a = angle.sin();

        let tx = if cos_a.abs() > 0.001 {
            box_half_w / cos_a.abs()
        } else {
            f32::MAX
        };
        let tz = if sin_a.abs() > 0.001 {
            box_half_l / sin_a.abs()
        } else {
            f32::MAX
        };

        let t = tx.min(tz);
        proj_verts.push(Vec3::new(t * cos_a, 0.0, t * sin_a));
    }

    // 3. Box Corners
    // Note: Z+ is Front, Z- is Back, X+ is Right, X- is Left based on ray angles (0 is X+, 90 is Z+)
    let c_fr = Vec3::new(box_half_w, 0.0, box_half_l); // Front Right (between 0 and 60 deg)
    let c_fl = Vec3::new(-box_half_w, 0.0, box_half_l); // Front Left  (between 120 and 180 deg)
    let c_bl = Vec3::new(-box_half_w, 0.0, -box_half_l); // Back Left   (between 180 and 240 deg)
    let c_br = Vec3::new(box_half_w, 0.0, -box_half_l); // Back Right  (between 300 and 0 deg)

    // Assembly
    // Vertices [0..5] = Inner Hex
    // Vertices [6..11] = Projected Points
    // Vertices [12..15] = FR, FL, BL, BR
    top_positions.extend(inner_verts);
    top_positions.extend(proj_verts);
    top_positions.push(c_fr); // 12
    top_positions.push(c_fl); // 13
    top_positions.push(c_bl); // 14
    top_positions.push(c_br); // 15

    for _ in 0..top_positions.len() {
        top_normals.push(Vec3::Y);
    }

    // Triangulation
    // H=0..5, P=6..11, C=[12,13,14,15]

    // Sector 0 (0-60 deg): H0, P0(Right), FR(12), P1(Front), H1
    // Triangles: H0-P0-FR, H0-FR-H1, H1-FR-P1
    top_indices.extend_from_slice(&[0, 6, 12]);
    top_indices.extend_from_slice(&[0, 12, 1]);
    top_indices.extend_from_slice(&[1, 12, 7]);

    // Sector 1 (60-120 deg): H1, P1(Front), P2(Front), H2
    // Triangles: H1-P1-P2, H1-P2-H2
    top_indices.extend_from_slice(&[1, 7, 8]);
    top_indices.extend_from_slice(&[1, 8, 2]);

    // Sector 2 (120-180 deg): H2, P2(Front), FL(13), P3(Left), H3
    // Triangles: H2-P2-FL, H2-FL-H3, H3-FL-P3
    top_indices.extend_from_slice(&[2, 8, 13]);
    top_indices.extend_from_slice(&[2, 13, 3]);
    top_indices.extend_from_slice(&[3, 13, 9]);

    // Sector 3 (180-240 deg): H3, P3(Left), BL(14), P4(Back), H4
    // Triangles: H3-P3-BL, H3-BL-H4, H4-BL-10
    top_indices.extend_from_slice(&[3, 9, 14]);
    top_indices.extend_from_slice(&[3, 14, 4]);
    top_indices.extend_from_slice(&[4, 14, 10]);

    // Sector 4 (240-300 deg): H4, P4(Back), P5(Back), H5
    // Triangles: H4-P4-P5, H4-P5-H5
    top_indices.extend_from_slice(&[4, 10, 11]);
    top_indices.extend_from_slice(&[4, 11, 5]);

    // Sector 5 (300-360 deg): H5, P5(Back), BR(15), P0(Right), H0
    // Triangles: H5-P5-BR, H5-BR-H0, H0-BR-P0
    top_indices.extend_from_slice(&[5, 11, 15]);
    top_indices.extend_from_slice(&[5, 15, 0]);
    top_indices.extend_from_slice(&[0, 15, 6]);

    let mut top_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let top_collider = Collider::trimesh(
        top_positions.clone(),
        top_indices.chunks(3).map(|c| [c[0], c[1], c[2]]).collect(),
    )
    .unwrap();

    top_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, top_positions);
    top_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, top_normals);
    top_mesh.insert_indices(Indices::U32(top_indices));

    commands.spawn((
        Mesh3d(meshes.add(top_mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Srgba::new(0.8, 0.8, 1.0, 0.3).into(),
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        Transform::from_translation(Vec3::new(0.0, bot_y, 0.0)),
        RigidBody::Fixed,
        top_collider,
    ));

    // -- WALLS --
    let n = panel_rot * Vec3::Y;
    let p0 = panel_pos;

    // Calculate Y intersection with slanted plane
    let get_floor_y = |x: f32, z: f32| -> f32 {
        let dot = p0.dot(n);
        (dot - x * n.x - z * n.z) / n.y
    };

    let mut wall_positions: Vec<Vec3> = Vec::new();
    let mut wall_indices: Vec<u32> = Vec::new();

    let c_fl = Vec3::new(-box_half_w, 0.0, box_half_l); // Front Left
    let c_fr = Vec3::new(box_half_w, 0.0, box_half_l); // Front Right
    let c_br = Vec3::new(box_half_w, 0.0, -box_half_l); // Back Right
    let c_bl = Vec3::new(-box_half_w, 0.0, -box_half_l); // Back Left

    let wall_segments = vec![
        (c_bl, c_fl), // Left
        (c_br, c_bl), // Back
        (c_fr, c_br), // Right
    ];

    let top_y_level = bot_y;

    for (start_xz, end_xz) in wall_segments {
        let base = wall_positions.len() as u32;

        let t1 = Vec3::new(start_xz.x, top_y_level, start_xz.z);
        let t2 = Vec3::new(end_xz.x, top_y_level, end_xz.z);

        let b1 = Vec3::new(start_xz.x, get_floor_y(start_xz.x, start_xz.z), start_xz.z);
        let b2 = Vec3::new(end_xz.x, get_floor_y(end_xz.x, end_xz.z), end_xz.z);

        wall_positions.push(t1);
        wall_positions.push(t2);
        wall_positions.push(b2);
        wall_positions.push(b1);

        wall_indices.extend_from_slice(&[base, base + 1, base + 2]);
        wall_indices.extend_from_slice(&[base, base + 2, base + 3]);

        wall_indices.extend_from_slice(&[base, base + 3, base + 2]);
        wall_indices.extend_from_slice(&[base, base + 2, base + 1]);
    }

    let mut wall_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    wall_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, wall_positions.clone());

    let mut wall_normals = Vec::new();
    for i in 0..wall_positions.len() / 4 {
        let idx = i * 4;
        let v0 = wall_positions[idx];
        let v1 = wall_positions[idx + 1];
        let v2 = wall_positions[idx + 2];
        let normal = (v1 - v0).cross(v2 - v0).normalize_or_zero();
        for _ in 0..4 {
            wall_normals.push(normal);
        }
    }
    wall_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, wall_normals);
    wall_mesh.insert_indices(Indices::U32(wall_indices.clone()));

    let wall_collider = Collider::trimesh(
        wall_positions,
        wall_indices.chunks(3).map(|c| [c[0], c[1], c[2]]).collect(),
    )
    .unwrap();

    commands.spawn((
        Mesh3d(meshes.add(wall_mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::from(dull_grey(0.4)),
            double_sided: true,
            ..default()
        })),
        Transform::default(),
        RigidBody::Fixed,
        wall_collider,
    ));
}

fn dull_grey(brightness: f32) -> Srgba {
    Srgba::new(brightness, brightness, brightness, 1.0)
}

use bevy::prelude::*;

pub const CUBE_CENTER: Vec3 = Vec3::new(0.0, 0.5, 0.0);
const GROUND_HALF_SIZE: i32 = 10;

pub fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ground_size = 2.0 * GROUND_HALF_SIZE as f32;
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(ground_size, ground_size))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.40, 0.42),
            perceptual_roughness: 1.0,
            ..default()
        })),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.77, 0.46, 0.24),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_translation(CUBE_CENTER),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 8_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-6.0, 6.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.insert_resource(GlobalAmbientLight {
        brightness: 130.0,
        ..default()
    });
}

pub fn draw_guides(mut gizmos: Gizmos) {
    let edge = GROUND_HALF_SIZE as f32;
    let grid_color = Color::srgb(0.32, 0.34, 0.36);
    // Raise the lines slightly above the ground so they remain visible at grazing angles.
    let height = 0.01;
    for step in -GROUND_HALF_SIZE..=GROUND_HALF_SIZE {
        let coordinate = step as f32;
        gizmos.line(
            Vec3::new(coordinate, height, -edge),
            Vec3::new(coordinate, height, edge),
            grid_color,
        );
        gizmos.line(
            Vec3::new(-edge, height, coordinate),
            Vec3::new(edge, height, coordinate),
            grid_color,
        );
    }

    let origin = Vec3::new(-1.0, height + 0.01, 1.0);
    for (axis, color) in [
        (Vec3::X, Color::srgb(0.90, 0.32, 0.30)),
        (Vec3::Y, Color::srgb(0.36, 0.79, 0.40)),
        (Vec3::Z, Color::srgb(0.38, 0.58, 0.95)),
    ] {
        gizmos.arrow(origin, origin + axis, color);
    }
}

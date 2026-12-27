use std::time::{Duration, Instant};

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    rock::{self, Geometry, Parameters},
    rock_mesh::{self, Shading},
};

const COLUMNS: usize = 3;
const ROCKS: usize = 6;
const PRESETS: [(Vec3, f32); 2] = [
    (Vec3::new(1.2, 0.8, 1.0), 0.20),
    (Vec3::new(1.5, 1.1, 1.0), 0.65),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub base_seed: u64,
    pub subdivision: u8,
    pub shading: Shading,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            base_seed: 42,
            subdivision: 2,
            shading: Shading::Flat,
        }
    }
}

impl Settings {
    pub fn seed(self, column: usize) -> u64 {
        self.base_seed.wrapping_add(column as u64)
    }

    fn with_input(mut self, keys: &ButtonInput<KeyCode>) -> Self {
        if keys.just_pressed(KeyCode::KeyG) {
            self.base_seed = self.base_seed.wrapping_add(COLUMNS as u64);
        }
        for (key, level) in [
            (KeyCode::Digit1, 1),
            (KeyCode::Digit2, 2),
            (KeyCode::Digit3, 3),
        ] {
            if keys.just_pressed(key) {
                self.subdivision = level;
            }
        }
        if keys.just_pressed(KeyCode::KeyF) {
            self.shading = match self.shading {
                Shading::Flat => Shading::Smooth,
                Shading::Smooth => Shading::Flat,
            };
        }
        self
    }

    fn geometry_changed(self, previous: Self) -> bool {
        self.base_seed != previous.base_seed || self.subdivision != previous.subdivision
    }
}

#[derive(Resource)]
pub struct Gallery {
    pub settings: Settings,
    pub geometry_time: Duration,
    pub vertices: usize,
    pub triangles: usize,
}

#[derive(Component)]
pub struct GalleryRock {
    index: usize,
    geometry: Geometry,
}

fn generate_batch(settings: Settings) -> ([Geometry; ROCKS], Gallery) {
    let start = Instant::now();
    let rocks = std::array::from_fn(|index| {
        let (dimensions, roughness) = PRESETS[index / COLUMNS];
        rock::generate(Parameters {
            seed: settings.seed(index % COLUMNS),
            dimensions,
            subdivision: settings.subdivision,
            roughness,
        })
        .expect("gallery presets and subdivision hotkeys stay within generator bounds")
    });
    let geometry_time = start.elapsed();
    let gallery = Gallery {
        settings,
        geometry_time,
        vertices: rocks[0].positions.len(),
        triangles: rocks[0].triangles.len(),
    };
    (rocks, gallery)
}

pub fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let settings = Settings::default();
    let (rocks, gallery) = generate_batch(settings);
    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.50, 0.46),
        perceptual_roughness: 0.95,
        ..default()
    });

    for (index, geometry) in rocks.into_iter().enumerate() {
        let x = 3.0 * ((index % COLUMNS) as f32 - 1.0);
        let z = 4.0 * (index / COLUMNS) as f32 - 2.0;
        commands.spawn((
            Mesh3d(meshes.add(rock_mesh::mesh(&geometry, settings.shading))),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(x, 0.0, z),
            GalleryRock { index, geometry },
        ));
    }
    commands.insert_resource(gallery);
}

pub fn control(
    window: Single<&Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut gallery: ResMut<Gallery>,
    mut rocks: Query<(&Mesh3d, &mut GalleryRock)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let previous = gallery.settings;
    let settings = previous.with_input(&keys);
    if !window.focused || settings == previous {
        return;
    }

    let mut batch = if settings.geometry_changed(previous) {
        let (geometry, next_gallery) = generate_batch(settings);
        *gallery = next_gallery;
        Some(geometry.map(Some))
    } else {
        gallery.settings = settings;
        None
    };

    for (handle, mut rock) in &mut rocks {
        if let Some(geometry) = &mut batch {
            rock.geometry = geometry[rock.index]
                .take()
                .expect("each gallery slot is unique");
        }
        // Every preset keeps the same AABB between batches. Keep the handle
        // and entity stable while replacing the asset's render data.
        *meshes
            .get_mut(&handle.0)
            .expect("gallery rock owns its mesh") =
            rock_mesh::mesh(&rock.geometry, settings.shading);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_wrap_and_settings_preserve_unrelated_values() {
        let initial = Settings {
            base_seed: u64::MAX - 1,
            ..default()
        };
        assert_eq!(
            [initial.seed(0), initial.seed(1), initial.seed(2)],
            [u64::MAX - 1, u64::MAX, 0]
        );
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyG);
        let next = initial.with_input(&keys);
        assert_eq!(next.base_seed, 1);
        keys.reset_all();
        keys.press(KeyCode::Digit3);
        let detailed = next.with_input(&keys);
        assert_eq!(detailed.base_seed, next.base_seed);
        assert_eq!(detailed.subdivision, 3);
        assert!(detailed.geometry_changed(next));
        keys.reset_all();
        keys.press(KeyCode::KeyF);
        let smooth = detailed.with_input(&keys);
        assert_eq!(smooth.shading, Shading::Smooth);
        assert!(!smooth.geometry_changed(detailed));
    }

    #[test]
    fn repeated_settings_changes_reuse_assets_and_preserve_camera() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Startup, (spawn, crate::camera::spawn))
            .add_systems(Update, control);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app.update();
        let world = app.world_mut();
        let mut rock_meshes = world.query_filtered::<(Entity, &Mesh3d), With<GalleryRock>>();
        let mut cameras = world.query_filtered::<&Transform, With<Camera3d>>();
        let initial_view = *cameras.single(world).unwrap();
        let handles: Vec<_> = rock_meshes
            .iter(world)
            .map(|(entity, mesh)| (entity, mesh.0.id()))
            .collect();

        for key in [
            KeyCode::KeyG,
            KeyCode::Digit1,
            KeyCode::KeyF,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::KeyF,
        ]
        .into_iter()
        .cycle()
        .take(36)
        {
            let world = app.world_mut();
            let gallery = world.resource::<Gallery>();
            let previous_time = gallery.geometry_time;
            let expected = (key == KeyCode::KeyF).then(|| generate_batch(gallery.settings).0);
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();

            let world = app.world();
            assert_eq!(world.resource::<Assets<Mesh>>().len(), ROCKS);
            assert_eq!(world.resource::<Assets<StandardMaterial>>().len(), 1);
            let current: Vec<_> = rock_meshes
                .iter(world)
                .map(|(entity, mesh)| (entity, mesh.0.id()))
                .collect();
            assert_eq!(current, handles);
            assert_eq!(*cameras.single(world).unwrap(), initial_view);
            if let Some(expected) = expected {
                assert_eq!(world.resource::<Gallery>().geometry_time, previous_time);
                for &(entity, _) in &handles {
                    let rock = world.get::<GalleryRock>(entity).unwrap();
                    assert_eq!(rock.geometry, expected[rock.index]);
                }
            }
        }
    }
}

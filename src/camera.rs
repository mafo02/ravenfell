use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::{
    input::mouse::{AccumulatedMouseMotion, MouseScrollUnit, MouseWheel},
    prelude::*,
    window::PrimaryWindow,
};

const GALLERY_FOCUS: Vec3 = Vec3::new(0.0, 0.4, 0.0);
const START_DISTANCE: f32 = 12.0;

const MIN_DISTANCE: f32 = 1.5;
const MAX_DISTANCE: f32 = 40.0;
const MAX_ELEVATION: f32 = FRAC_PI_2 - 0.04;

#[derive(Component, Debug, PartialEq)]
pub(super) struct OrbitCamera {
    focus: Vec3,
    yaw: f32,
    elevation: f32,
    distance: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            focus: GALLERY_FOCUS,
            yaw: 10.0_f32.to_radians(),
            elevation: 44.0_f32.to_radians(),
            distance: START_DISTANCE,
        }
    }
}

impl OrbitCamera {
    fn orbit(&mut self, motion: Vec2) {
        self.yaw = (self.yaw - motion.x * 0.006).rem_euclid(TAU);
        self.elevation = (self.elevation + motion.y * 0.006).clamp(-MAX_ELEVATION, MAX_ELEVATION);
    }

    fn pan(&mut self, motion: Vec2) {
        let view = self.transform();
        self.focus += (-motion.x * view.right() + motion.y * view.up()) * (self.distance * 0.0015);
    }

    fn zoom(&mut self, lines: f32) {
        self.distance = (self.distance * (-0.12 * lines).exp()).clamp(MIN_DISTANCE, MAX_DISTANCE);
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn transform(&self) -> Transform {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_elevation, cos_elevation) = self.elevation.sin_cos();
        let direction = Vec3::new(
            cos_elevation * sin_yaw,
            sin_elevation,
            cos_elevation * cos_yaw,
        );
        Transform::from_translation(self.focus + self.distance * direction)
            .looking_to(-direction, Vec3::Y)
    }
}

pub(super) fn spawn(mut commands: Commands) {
    let orbit = OrbitCamera::default();
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 45.0_f32.to_radians(),
            ..default()
        }),
        orbit.transform(),
        orbit,
    ));
}

pub(super) fn control(
    window: Single<(Entity, &Window), With<PrimaryWindow>>,
    mut camera: Single<(&mut OrbitCamera, &mut Transform)>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    mut wheel: MessageReader<MouseWheel>,
) {
    let (window_entity, window) = *window;
    let lines: f32 = wheel
        .read()
        .filter(|event| event.window == window_entity && event.y.is_finite())
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / 40.0,
        })
        .sum();

    if !window.focused {
        return;
    }

    let (orbit, transform) = &mut *camera;
    let delta = motion.delta;
    if keys.just_pressed(KeyCode::KeyR) {
        orbit.reset();
    } else {
        let dragging = delta != Vec2::ZERO && delta.is_finite();
        let orbiting = dragging && buttons.pressed(MouseButton::Right);
        let panning = dragging && buttons.pressed(MouseButton::Middle);
        if !orbiting && !panning && lines == 0.0 {
            return;
        }

        if orbiting {
            orbit.orbit(delta);
        }
        if panning {
            orbit.pan(delta);
        }
        if lines != 0.0 {
            orbit.zoom(lines);
        }
    }
    **transform = orbit.transform();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::touch::TouchPhase;

    #[test]
    fn controls_handle_drag_scroll_reset_and_idle_frames() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<AccumulatedMouseMotion>()
            .add_message::<MouseWheel>()
            .add_systems(Startup, spawn)
            .add_systems(Update, control);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        app.update();

        let initial_view = OrbitCamera::default().transform();
        let world = app.world_mut();
        let camera = world
            .query_filtered::<Entity, With<OrbitCamera>>()
            .single(world)
            .unwrap();
        world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(50.0, 30.0);
        app.update();
        assert_eq!(*app.world().get::<Transform>(camera).unwrap(), initial_view);

        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        app.update();
        let orbit = app.world().get::<OrbitCamera>(camera).unwrap();
        assert_ne!(orbit.yaw, OrbitCamera::default().yaw);
        assert_eq!(orbit.focus, GALLERY_FOCUS);

        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.release(MouseButton::Right);
        buttons.press(MouseButton::Middle);
        app.update();
        assert_ne!(
            app.world().get::<OrbitCamera>(camera).unwrap().focus,
            GALLERY_FOCUS
        );
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = Vec2::ZERO;

        for (unit, y, expected) in [
            (
                MouseScrollUnit::Line,
                1.0,
                START_DISTANCE * (-0.12_f32).exp(),
            ),
            (MouseScrollUnit::Pixel, -40.0, START_DISTANCE),
        ] {
            app.world_mut().write_message(MouseWheel {
                unit,
                x: 0.0,
                y,
                window,
                phase: TouchPhase::Moved,
            });
            app.update();
            assert!(
                (app.world().get::<OrbitCamera>(camera).unwrap().distance - expected).abs() < 1e-5
            );
        }

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyR);
        app.update();
        assert_eq!(*app.world().get::<Transform>(camera).unwrap(), initial_view);
    }

    #[test]
    fn reset_restores_the_default_view() {
        let default = OrbitCamera::default();
        let mut camera = OrbitCamera::default();
        assert_eq!(camera.focus, GALLERY_FOCUS);
        assert!(camera.transform().translation.y > GALLERY_FOCUS.y);

        camera.orbit(Vec2::new(215.0, 50.0));
        camera.pan(Vec2::new(100.0, -70.0));
        camera.zoom(4.0);
        camera.reset();
        assert_eq!(camera, default);
        assert_eq!(camera.transform(), default.transform());
    }

    #[test]
    fn extreme_orbit_and_zoom_stay_bounded_and_finite() {
        let mut camera = OrbitCamera::default();
        for (vertical, elevation, distance) in [
            (10_000.0, MAX_ELEVATION, MIN_DISTANCE),
            (-10_000.0, -MAX_ELEVATION, MAX_DISTANCE),
        ] {
            for _ in 0..50 {
                camera.orbit(Vec2::new(10_000.0, vertical));
                camera.zoom(vertical);
            }
            assert!((0.0..TAU).contains(&camera.yaw));
            assert_eq!(camera.elevation, elevation);
            assert_eq!(camera.distance, distance);

            let view = camera.transform();
            assert!(view.translation.is_finite());
            assert!(view.rotation.is_finite());
            assert!(view.up().dot(Vec3::Y) > 0.0);
            let toward_focus = (camera.focus - view.translation).normalize();
            assert!(view.forward().dot(toward_focus) > 0.999);
        }
    }

    #[test]
    fn pan_moves_focus_and_camera_together_in_the_view_plane() {
        let mut camera = OrbitCamera::default();
        camera.orbit(Vec2::new(200.0, -42.0));
        camera.zoom(-5.0);
        let initial_view = camera.transform();
        let initial_focus = camera.focus;

        camera.pan(Vec2::new(100.0, 50.0));
        let offset = camera.focus - initial_focus;
        let view_offset = camera.transform().translation - initial_view.translation;
        assert!(offset.abs_diff_eq(view_offset, 1e-5));
        assert!(offset.dot(*initial_view.forward()).abs() < 1e-5);
        assert!(offset.dot(*initial_view.right()) < 0.0);
        assert!(offset.dot(*initial_view.up()) > 0.0);
    }
}

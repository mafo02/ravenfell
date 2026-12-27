mod camera;
mod diagnostics;
mod scene;

use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, prelude::*, window::WindowResizeConstraints};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Ravenfell — Asset Lab".into(),
                resolution: (1280, 800).into(),
                resize_constraints: WindowResizeConstraints {
                    min_width: 360.0,
                    min_height: 240.0,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(ClearColor(Color::srgb(0.13, 0.15, 0.17)))
        .add_systems(Startup, (scene::spawn, camera::spawn, diagnostics::spawn))
        .add_systems(
            Update,
            (scene::draw_guides, camera::control, diagnostics::update),
        )
        .run();
}

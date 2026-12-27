use bevy::{
    diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

use crate::{gallery::Gallery, rock, rock_mesh::Shading};

#[derive(Component)]
pub struct FrameReadout;

#[derive(Component)]
pub struct GalleryReadout;

pub fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                left: px(12),
                max_width: percent(94),
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(20),
                row_gap: px(6),
                padding: UiRect::all(px(10)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.06, 0.88)),
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                })
                .with_children(|readouts| {
                    readouts.spawn((
                        FrameReadout,
                        Text::new("Smoothed  |  -- FPS  |  -- ms"),
                        TextFont::from_font_size(13.0),
                        TextColor(Color::srgb(0.94, 0.95, 0.96)),
                    ));
                    readouts.spawn((
                        GalleryReadout,
                        Text::default(),
                        TextFont::from_font_size(13.0),
                        TextColor(Color::srgb(0.94, 0.95, 0.96)),
                    ));
                });
            panel.spawn((
                Text::new("Right drag  Orbit  |  Middle drag  Pan\nScroll  Zoom  |  R  Reset\nG  New seeds  |  1/2/3  Detail\nF  Flat / smooth"),
                TextFont::from_font_size(13.0),
                TextColor(Color::srgb(0.83, 0.86, 0.89)),
            ));
        });
}

pub fn update(diagnostics: Res<DiagnosticsStore>, mut text: Single<&mut Text, With<FrameReadout>>) {
    let reading = |path: &DiagnosticPath| {
        diagnostics
            .get(path)
            .and_then(Diagnostic::smoothed)
            .filter(|value| value.is_finite())
            .map_or_else(|| "--".into(), |value| format!("{value:.1}"))
    };
    let label = format!(
        "Smoothed  |  {} FPS  |  {} ms/frame",
        reading(&FrameTimeDiagnosticsPlugin::FPS),
        reading(&FrameTimeDiagnosticsPlugin::FRAME_TIME),
    );
    if text.0 != label {
        text.0 = label;
    }
}

pub fn update_gallery(gallery: Res<Gallery>, mut text: Single<&mut Text, With<GalleryReadout>>) {
    if !gallery.is_changed() {
        return;
    }
    let settings = gallery.settings;
    let (shading, render_vertices) = match settings.shading {
        Shading::Flat => ("Flat", format!("  |  {} render", gallery.triangles * 3)),
        Shading::Smooth => ("Smooth", String::new()),
    };
    text.0 = format!(
        "{}  |  L{}  |  {}\nSeeds {} / {} / {}\n{} unique  |  {} tris{}\n6-rock geometry CPU  {:.2} ms",
        rock::VERSION,
        settings.subdivision,
        shading,
        settings.seed(0),
        settings.seed(1),
        settings.seed(2),
        gallery.vertices,
        gallery.triangles,
        render_vertices,
        gallery.geometry_time.as_secs_f64() * 1_000.0,
    );
}

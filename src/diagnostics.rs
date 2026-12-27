use bevy::{
    diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

#[derive(Component)]
pub struct FrameReadout;

pub fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                left: px(12),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                padding: UiRect::all(px(10)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.06, 0.88)),
        ))
        .with_children(|panel| {
            panel.spawn((
                FrameReadout,
                Text::new("FPS --  |  Frame -- ms\nSmoothed"),
                TextFont::from_font_size(15.0),
                TextColor(Color::srgb(0.94, 0.95, 0.96)),
            ));
            panel.spawn((
                Text::new("Right drag  Orbit  |  Middle drag  Pan\nScroll  Zoom  |  R  Reset"),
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
        "FPS {}  |  Frame {} ms\nSmoothed",
        reading(&FrameTimeDiagnosticsPlugin::FPS),
        reading(&FrameTimeDiagnosticsPlugin::FRAME_TIME),
    );
    if text.0 != label {
        text.0 = label;
    }
}

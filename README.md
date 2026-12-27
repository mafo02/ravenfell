# Ravenfell

Ravenfell is an experimental fantasy world-building laboratory built with Rust and Bevy. Its focus is procedural asset generation and the incremental composition of those assets into a world.

The project explores offline generation for assets that can be inspected and reused ahead of time, and runtime generation as the world is assembled or explored in Bevy. Where practical, the same seed, inputs, and generator version should reproduce the same result.

## Asset Lab

The native 3D lab shows six procedural rocks on a one-metre ground grid beside a one-metre reference cube. The overlay displays smoothed FPS and application frame duration, plus rock settings, mesh counts, and CPU generation time.

Launch from the repository root with a stable Rust toolchain compatible with the lockfile. The scene uses built-in Bevy assets.

```sh
cargo run --locked
```

| Input | Action |
| --- | --- |
| Right mouse drag | Orbit around the current focus |
| Middle mouse drag | Pan in the camera’s view plane |
| Scroll up or down | Zoom in or out |
| R | Restore the starting camera view |
| G | Advance the base seed by three and regenerate |
| 1 / 2 / 3 | Change subdivision level |
| F | Toggle flat and smooth shading |

## Reproducing a rock

Record the generator version, seed, dimensions, roughness, and subdivision level. Record shading when comparing rendered views. `rock-v1` reproduces ordered geometry for the same inputs on the same build and platform.

Each launch starts at base seed **42**, subdivision **2**, and **flat** shading. From negative to positive X, the columns use base seed plus 0, 1, and 2, with wrapping `u64` arithmetic. The same seeds apply to both rows.

| Row | Preset | Width × height × depth (m) | Roughness |
| --- | --- | --- | --- |
| Back, Z = −2 | Weathered | 1.2 × 0.8 × 1.0 | 0.20 |
| Front, Z = +2 | Rugged | 1.5 × 1.1 × 1.0 | 0.65 |

The Rust generator accepts dimensions from 0.25 to 3.0 m per axis, roughness from 0 to 1, and subdivision levels 1–3. Levels 1, 2, and 3 give 42, 162, and 642 canonical vertices per rock respectively. Changing shading preserves the canonical triangles and their placement.

See the [M1 specification](docs/milestones/M1-native-procedural-rocks.md) for acceptance criteria and the [verification report](docs/milestones/M1-verification.md) for reproduction details, captures, and measured results. The [M0 report](docs/milestones/M0-verification.md) records the original lab baseline.

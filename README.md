# Ravenfell

Ravenfell is an experimental fantasy world-building laboratory built with Rust and Bevy. Its focus is procedural asset generation and the incremental composition of those assets into a world.

The project explores offline generation for assets that can be inspected and reused ahead of time, and runtime generation as the world is assembled or explored in Bevy. Where practical, the same seed, inputs, and generator version should reproduce the same result.

## Asset Lab

M0 provides a native 3D inspection window with a lit reference cube, a one-metre ground grid, coloured coordinate axes, and a smoothed FPS and application frame-time overlay.

Launch from the repository root with a stable Rust toolchain compatible with the lockfile. The scene uses built-in Bevy assets.

```sh
cargo run --locked
```

| Input | Action |
| --- | --- |
| Right mouse drag | Orbit around the current focus |
| Middle mouse drag | Pan in the camera’s view plane |
| Scroll up or down | Zoom in or out |
| R | Restore the starting view |

See the [M0 specification](docs/milestones/M0-asset-laboratory-bootstrap.md) for acceptance criteria and manual reproduction steps, and the [verification report](docs/milestones/M0-verification.md) for results.

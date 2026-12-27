# M0 verification

See the [milestone specification](M0-asset-laboratory-bootstrap.md) for the acceptance criteria and native-input reproduction steps.

## Environment and baseline

- Apple M1 MacBook Air, 16 GB RAM, arm64, macOS 27.2.1 (26B131), Metal.
- Stable Rust 1.100.1 (`20ddd0171`), Cargo 1.100.1 (`3acc79c0c`), locked Bevy 0.20.1.
- The first locked debug build took 112 seconds wall time. The target directory was cold and Cargo downloaded dependencies that were missing from its cache.
- A subsequent no-change locked debug build took 0.34 seconds wall time.
- The macOS linker emitted a warning about the debug binary's `__eh_frame` section exceeding the compact unwind table size. Linking succeeded.

## Default scene

One world unit represents one metre. The 20 × 20 m ground sits at Y = 0, and the 1 m cube is centred at (0, 0.5, 0). The 45° vertical-FOV camera starts 6 m from the cube centre, at an azimuth of 35° from +Z toward +X and an elevation of 25°. Elevation is limited to ±87.7° and distance to 1.5–40 m. One scroll line and 40 pixel-scroll units produce the same zoom factor.

The directional key points from (−6, 6, 2) toward the origin, at 8,000 lux with shadow maps enabled. Global ambient brightness is 130. The one-metre grid is raised 0.01 m above the plane, and the axis arrows are offset beside the cube so all three directions can be seen in the starting view. The scene uses fixed geometry with no seed or external asset files.

## Automated checks

| Command | Result |
| --- | --- |
| `cargo fmt --check` | Passed |
| `cargo clippy --locked --all-targets` | Passed |
| `cargo test --locked` | Passed, four camera tests |
| `cargo build --locked` | Passed, with the linker warning above |
| `git diff --check` | Passed |

The tests cover orbit and zoom bounds, finite upright transforms under repeated extreme input, view-plane pan, reset, and the camera system's handling of drag states, line and pixel scroll messages, and idle frames. `Cargo.toml` and the tracked `Cargo.lock` match the milestone base. Source review found the implementation confined to the reference scene, camera, guides, and read-only overlay.

## Visual and runtime results

[Default scene screenshot](M0-default-scene.png)

- **AC02, AC06, AC07.** `cargo run --locked` created the native Metal window. Bevy render captures confirmed ground contact, a visible cast shadow, the grid and all three coloured axes, and a readable overlay at 1280 × 800 and after a programmatic resize to 700 × 480 logical pixels. Two default-size captures five seconds apart showed the same scene framing.
- **Idle baseline.** The focused 1280 × 800 logical window (2560 × 1600 physical pixels) showed about 50–52 FPS and 19–20 ms of smoothed application frame time in the debug profile. These are point-in-time overlay readings taken during the instrumented capture run.
- **AC08.** A programmatic `WindowCloseRequested` exited successfully. The logs showed a single Bevy/Winit warning about a late `Destroyed` event for an unknown window ID during shutdown. No repeated runtime errors appeared during the capture session.
- **AC03–AC05 and native window interaction.** Automated coverage passed. Desktop automation could not attach to the native window for interactive testing. Physical right and middle drag, mouse and trackpad scroll feel, extreme views, R reset, dragging the window border, and closing via the title bar remain for maintainer review. Follow the [manual checklist](M0-asset-laboratory-bootstrap.md#82-manual-visual-check). Capture, resize, and close instrumentation was removed before the final build and checks.

M0 remains pending maintainer acceptance under the specification's completion gate.

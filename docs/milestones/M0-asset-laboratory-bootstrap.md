# M0 — Asset Laboratory Bootstrap

**Project:** Ravenfell  
**Status:** Proposed  
**Branch:** `milestone/M0-asset-laboratory-bootstrap`  
**Specification path:** `docs/milestones/M0-asset-laboratory-bootstrap.md`

## 1. Objective

Establish a minimal, reusable 3D inspection environment in Bevy for future procedural asset experiments. The result is a standalone native application in which an object can be viewed from different angles and distances under consistent lighting.

M0 establishes the laboratory, not an asset generation pipeline or a game.

## 2. Baseline

The existing repository already contains a single Cargo binary crate, Rust edition 2024, Bevy `0.20.1` declared in `Cargo.toml`, a tracked `Cargo.lock`, and a placeholder `src/main.rs`.

- Follow the repository's `AGENTS.md`.
- Retain the current Bevy dependency and lockfile. Do not upgrade dependencies as part of M0.
- Use stable Rust compatible with the locked dependency graph. Record the toolchain actually used.
- Primary manual acceptance platform: Apple Silicon macOS (M1 MacBook Air).
- Keep a single crate and use standard Bevy functionality. No new direct dependencies are expected.

## 3. Scope

- Native, resizable 3D window.
- Neutral reference scene.
- Orbit camera, pan, zoom and reset.
- World-space reference grid and coordinate axes.
- Minimal frame timing diagnostics and control hints.
- Documented launch and verification procedures.

## 4. Non-goals

- Procedural rocks, terrain, vegetation or other assets.
- Blender integration, import/export pipelines or asset catalogues.
- Generator selection, parameter editors, seed management or asset galleries.
- Gameplay, player movement, physics, collision, navigation, NPCs or combat.
- Custom rendering engine, shaders, plugin framework or general-purpose scene editor.
- Persistent settings, networking or ECS abstractions beyond what M0 needs.

## 5. Functional requirements

### M0-F01 — Application and window

Replace the placeholder executable with a Bevy application using its normal window, input and rendering facilities.

- Window title: `Ravenfell — Asset Lab`.
- Initial logical size: approximately 1280 × 800; allow resizing.
- Start directly in the inspection scene. No splash screen or menu.
- Closing the window exits cleanly.
- The application launches via `cargo run --locked` from the repository root without external asset files.

### M0-F02 — Reference scene

Create the scene using built-in primitive meshes and standard materials:

- A neutral matte ground plane at Y = 0, approximately 20 × 20 world units.
- A 1 × 1 × 1 unit cube centred at (0, 0.5, 0), resting on the ground.
- A contrasting matte cube material so that the shape and lighting remain easy to observe.
- A directional key light with shadows enabled and sufficient ambient/fill lighting to distinguish unlit faces.
- A subdued background and visually consistent, legible scene, without decorative fantasy content.

Use Bevy's Y-up convention. Treat one world unit as one metre for the reference scene. Use a fixed perspective camera at an elevated oblique angle showing the cube and its surroundings. Choose reasonable camera and lighting values; document the final defaults.

### M0-F03 — Camera interaction

Implement a perspective orbit camera which looks at a mutable focus point. Its initial focus is the reference cube's centre.

| Input | Behaviour |
| --- | --- |
| Right mouse drag | Orbit horizontally and vertically around the focus |
| Middle mouse drag | Pan in the camera's view plane, moving both focus and camera |
| Scroll up / down | Zoom in / out by moving the camera toward / away from the focus |
| R | Restore the initial focus, orientation and distance |

- Orbit must be continuous horizontally; constrain vertical angle to avoid flipping at the poles.
- Clamp zoom distance to a practical finite range (suggested 1.5–40 units).
- Pan and zoom must remain usable at different orbit angles and distances.
- Process only intentional mouse input; the camera remains still otherwise.
- Apply mouse displacement without multiplying it by frame delta a second time.
- Support both line and pixel scroll input as appropriate for macOS mouse/trackpad use.
- Reset restores the same starting view regardless of previous camera interaction.
- No free-flight or first-person camera is required.

Keep camera state explicit and separate from the reference scene. Derive camera placement and look direction from this state.

### M0-F04 — Spatial reference

Provide a subtle world-space grid on the XZ ground plane with one-unit spacing and distinguishable X, Y and Z reference directions.

- X is red, Y green, Z blue.
- The grid and axes remain anchored to the world while the camera moves.
- Avoid z-fighting with the ground, excessive brightness and unnecessary obstruction of the cube.
- Use Bevy's built-in gizmos or an equally simple native solution. No custom grid shader is required.

### M0-F05 — Diagnostics and controls

Display a small, unobtrusive read-only overlay showing:

- FPS.
- Frame time in milliseconds.
- Camera control hints (orbit, pan, zoom, reset).

Use Bevy's existing diagnostics where practical. Label smoothed/averaged readings if used. If data has not yet been collected, display a placeholder rather than an invalid value.

The overlay must remain readable after resizing. Frame time refers to application frame duration, not GPU render time.

## 6. Implementation guidance

Start with the minimum organisation that makes the code readable. A suitable initial structure is:

```text
src/
  main.rs       # Application configuration and system registration
  scene.rs      # Reference scene, lights and spatial guides
  camera.rs     # Camera state and input
  diagnostics.rs # Read-only overlay
```

This structure is indicative, not mandatory. A smaller structure is acceptable if responsibilities remain clear.

Use Bevy systems and components/resources where appropriate. Avoid introducing a custom application framework or speculative asset generator traits. Keep camera calculations small enough to test without a window where practical. Do not add a separate library crate merely for testing.

## 7. Acceptance criteria

| ID | Criterion | Verification |
| --- | --- | --- |
| AC01 | Existing crate builds with the tracked lockfile and no additional direct dependencies | Locked build and dependency diff |
| AC02 | Running the application opens a resizable window and renders the ground, reference cube and visible shadow | Manual launch |
| AC03 | Orbit, pan and zoom behave as specified; camera is stationary without input | Manual interaction |
| AC04 | Repeated extreme orbit/zoom inputs do not flip the camera, yield invalid transforms or bypass zoom limits | Automated calculation tests and manual inspection |
| AC05 | Reset restores the original camera view after interaction | Automated state test and manual inspection |
| AC06 | World-space grid and coloured axes provide a useful scale and orientation reference | Visual inspection |
| AC07 | FPS, frame time and control hints are readable during normal operation and after resizing | Visual inspection |
| AC08 | Application closes normally; no repeated runtime errors during the inspection session | Manual inspection and logs |
| AC09 | Repository documentation is accurate, and mandatory automated checks pass | Documentation review and check results |
| AC10 | No out-of-scope gameplay, asset pipeline or speculative framework has been added | Code review |

## 8. Verification

### 8.1 Automated checks

From the repository root, run the checks required by `AGENTS.md`:

```sh
cargo fmt --check
cargo clippy --locked --all-targets
cargo test --locked
cargo build --locked
```

Add focused tests for camera state and pure calculations where practical: default/reset state, bounded elevation and distance, and finite transforms under representative inputs. Test behaviour rather than the presence of systems. If a calculation is only exercised through a window, record that limitation and the corresponding manual test.

### 8.2 Manual visual check

Launch with:

```sh
cargo run --locked
```

1. Inspect the default view: cube, ground contact, shadows, grid, axis colours and overlay.
2. Orbit through a full revolution and try extreme upward/downward movement.
3. Pan horizontally and vertically from two different viewing angles.
4. Zoom in and out repeatedly, including to both bounds.
5. Press R and compare with the initial view.
6. Resize the window and ensure the viewport and overlay remain usable.
7. Leave the application idle and confirm stable rendering and no unintended camera movement.
8. Close the window and inspect logs for errors.

Capture at least one screenshot of the default scene for review if practical. A graphical environment is necessary to accept visual criteria. If unavailable, explicitly mark them as not verified and leave them for the maintainer's local review.

### 8.3 Baseline observations

Record Rust and Cargo versions, OS/architecture, and the locked Bevy version.

On the primary development machine, record a first build duration (state whether dependencies were already cached) and a subsequent no-change build duration. If convenient, also measure an incremental rebuild after a trivial application-source edit that is restored afterwards. Record approximate FPS/frame time for an idle default scene and specify window size and build profile.

These measurements establish a baseline for subsequent experiments; there is no numeric performance threshold in M0. Do not fabricate unavailable measurements or change the build profile merely to achieve a target.

## 9. Deliverables and handoff

- Runnable Bevy asset laboratory.
- Source code and focused tests.
- This specification under `docs/milestones/`.
- Updated `README.md` describing current capabilities, launch command and camera controls.
- Verification results, baseline observations and screenshots or manual reproduction steps.
- A focused commit or commits on the milestone branch, pushed for review in accordance with `AGENTS.md`.

Report the branch and commit SHA, changed files, checks run, visual results, unresolved limitations and any deviations from this specification. Do not merge before review.

## 10. Completion gate

M0 is complete when the automated checks and visual acceptance criteria have been verified and the maintainer accepts the result.

The intended next experiment is M1: a small native procedural rock generator. It is not part of M0. The laboratory should make that experiment easy to introduce without requiring a redesign of the camera or reference scene.

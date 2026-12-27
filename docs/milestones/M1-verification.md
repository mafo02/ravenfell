# M1 verification

The [M1 specification](M1-native-procedural-rocks.md) contains the acceptance criteria and native-input reproduction steps.

## Reproduction and geometry

Use `cargo run --locked` from the repository root. The default `rock-v1` gallery uses seeds 42, 43, and 44 from left to right in both rows, at X = −3, 0, and 3 m. The Weathered back row at Z = −2 uses 1.2 × 0.8 × 1.0 m and roughness 0.20. The Rugged front row at Z = +2 uses 1.5 × 1.1 × 1.0 m and roughness 0.65. The presets match the specification. Both rows start at subdivision 2 with flat shading. The reference cube is centred at (1.5, 0.5, 0) m. The camera looks at (0, 0.4, 0) m from 12 m away, at azimuth 10° from +Z toward +X and elevation 44°, with the M0 45° vertical field of view. R returns to this pose.

The generator walks the icosahedron faces in fixed order and reuses the normalized midpoint of each shared edge. SplitMix64 starts from the supplied seed. Each sample takes the upper 24 bits of its mixed output and divides by 2²⁴. These samples pick nine plane directions and offsets, then an asymmetry vector. An additional lower plane reduces rounding underneath. Each direction samples the same radial field at every subdivision. The roughness weight `r × (2 − r)` blends the sphere's reciprocal radius with the tightest plane constraint. A small directional tilt adds asymmetry, scaled by roughness. Roughness zero leaves the spherical base intact.

Positive radii keep each triangle in its original cone about the interior, preserving radial order and winding. A positive axis fit sets the final bounding-box dimensions and translates the rock to a centred X/Z footprint with minimum Y at zero. Flat normals are normalized face cross products. Smooth normals normalize the sum of incident cross products, weighting by face area. Both modes use the final fitted positions. A rock keeps its entity and mesh handle throughout regeneration. F replaces only the render mesh using stored geometry.

## Automated checks

| Command | Result |
| --- | --- |
| `cargo fmt --check` | Passed |
| `cargo clippy --locked --all-targets` | Passed |
| `cargo test --locked` | Passed, 10 tests |
| `cargo build --locked` | Passed |
| `git diff --check` | Passed |

The tests check deterministic ordered geometry and seed/roughness variation, exact topology counts, index bounds, oppositely directed edge pairs, nonzero areas, outward winding, grounding, fitted bounds, invalid parameters, and unit outward normals without triangle changes. The invariant sweep covers subdivisions 1–3, seeds 0, 42, 43, 44 and `u64::MAX`, both roughness endpoints and presets, and five dimension sets. The gallery test drives 36 settings changes with a stable camera, six mesh handles, six rock entities, one shared material, and identical canonical geometry across shading changes. The four M0 camera tests still run. The Cargo manifest and tracked lockfile match M0.

## Performance baseline

Measured on an Apple M1 MacBook Air (arm64, 16 GB RAM) running macOS 27.2.1 (26B131), Bevy 0.20.1 on Metal, Rust 1.100.1 (`20ddd0171`), and Cargo 1.100.1 (`3acc79c0c`). The build used the default debug profile. The macOS linker warned that the debug binary's `__eh_frame` section exceeds the compact unwind table size. Linking succeeded.

Each sample uses the gallery's `Instant` timing around the six calls to the geometry generator. The timer includes topology, deformation, and fitting. Mesh conversion, rendering, and GPU upload are outside that interval. Five consecutive batches per level used base seeds 42, 45, 48, 51, and 54 with the two normal presets.

| Subdivision | Geometry CPU time per six-rock batch (ms, in run order) | Canonical verts / tris | Flat render verts |
| --- | --- | --- | --- |
| 1 | 0.41, 0.17, 0.16, 0.17, 0.17 | 42 / 80 | 240 |
| 2 | 0.75, 0.76, 0.71, 0.76, 0.77 | 162 / 320 | 960 |
| 3 | 3.09, 2.91, 2.91, 2.98, 3.01 | 642 / 1,280 | 3,840 |

The focused idle default capture showed about 59 FPS and 16.8 ms of smoothed application frame duration at 1280 × 800 logical (2560 × 1600 physical) pixels. This is a point reading from the debug overlay. The sampled geometry batches took at most 3.09 ms. Transient frame-time spikes during settings changes were outside the screenshot measurement.

## Visual and runtime results

| Capture | Settings and observation |
| --- | --- |
| [Default flat](M1-captures/default-flat.jpg) | Seeds 42–44 and subdivision 2 with the two standard presets. The cube and six stones are separated and cast visible shadows. The back row is rounded and squat. The front row shows broader cuts and more varied silhouettes. |
| [Default smooth](M1-captures/default-smooth.jpg) | Same seeds, settings, and framing. The face-to-face shading transitions soften while the outlines and contact points align with the flat capture. |
| [Roughness only](M1-captures/roughness-only.jpg) | Seeds 42–44, subdivision 2, smooth. Both rows use 1.2 × 0.8 × 1.0 m. Back roughness 0.20, front roughness 0.65. Compare vertically within a column. The higher-roughness stones show broader planes and less rounded profiles at matching dimensions. |
| [Next seed batch](M1-captures/new-seeds.jpg) | One G action advanced the base seed from 42 to 45. Seeds 45–47 use the standard presets at subdivision 2 in smooth mode. The rugged variants show different cut directions and profiles. |

The level-1 and level-3 captures used the same 42–44 seeds with matching shading. Level 1 showed coarse silhouette steps and 80 triangles per rock. Level 3 showed finer sampling of the same broad shapes and 1,280 triangles per rock. No holes or visible inverted facets appeared in the captured views. The overlay remained readable at 1280 × 800 and at 700 × 480 logical pixels after a programmatic resize.

The native Metal-window review used temporary in-app capture and settings injection. Final sources exclude the verification instrumentation. Programmatic close returned successfully. Bevy/Winit logged a single warning about a late `Destroyed` event during shutdown, also observed in M0. The capture session showed no repeated runtime errors.

Native mouse and trackpad feel, inspection of the underside and seams from manually chosen angles, physical key and window controls, and transient frame-time hitches remain for maintainer review. The M0 camera input and reset tests and the M1 settings and asset-reuse tests passed. Follow the [manual checklist](M1-native-procedural-rocks.md#62-manual-visual-acceptance) for acceptance.

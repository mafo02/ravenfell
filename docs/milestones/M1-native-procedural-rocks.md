# M1 — Native Procedural Geometry: Rocks and Boulders

**Project:** Ravenfell\
**Status:** Proposed\
**Branch:** `milestone/M1-native-procedural-rocks`\
**Specification path:** `docs/milestones/M1-native-procedural-rocks.md`

## 1. Objective

Explore the generation of low-poly rocks directly in Rust, without external modelling tools or imported assets. Learn how topology, seeded deformation, proportions and surface normals affect the visual quality of an asset.

Extend the M0 asset lab into a small rock gallery in which the same generator can produce reproducible variants for inspection. The outcome should look like a collection of natural stones, not merely irregular spheres.

## 2. Baseline and constraints

M0 is integrated into `master` at commit `6bdcba3c06a59081ac1ddaaba901fe1c862e96e3`. Use the existing Rust 2024 binary crate, Bevy 0.20.1, tracked lockfile, camera controls, reference ground/grid, lighting and diagnostics.

- Follow `AGENTS.md`; branch from the current accepted M0 foundation.
- No new direct dependencies or dependency upgrades are expected.
- Keep one crate; introduce only modules and data types needed by this experiment.
- Generate rock geometry in Rust independently of Bevy's rendering and ECS APIs where practical. Bevy's existing math types are acceptable; do not introduce a custom math library.
- Use explicit parameters and a seed; do not use wall-clock time or global randomness.
- Preserve the existing orbit, pan, zoom and reset responsibilities. Adapt the initial camera framing to the larger scene, rather than duplicating the camera implementation.
- Primary manual acceptance platform: Apple Silicon macOS.

## 3. Scope and non-goals

**In scope:** one generator, low-poly mesh construction, two shape presets, deterministic variants, flat and smooth normals, runtime regeneration, a small inspection gallery, diagnostic statistics and focused tests.

**Out of scope:** offline Blender integration, textures and UV mapping, erosion simulation, physically based geology, LODs, collisions, physics, world generation, asset export/cache formats, a general generator framework, procedural material systems and elaborate user interfaces.

## 4. Geometry generation

### M1-F01 — Generator contract

Implement a concrete rock generator with explicit input and output types. Suggested module: `src/rock.rs`. The specific Rust API is an implementation choice.

Inputs:

| Parameter | Type / range | Meaning |
| --- | --- | --- |
| Seed | `u64` | Selects reproducible deformation |
| Dimensions | Three finite positive values, in metres; each 0.25–3.0 inclusive | Target X width, Y height, Z depth |
| Subdivision | Integer 1, 2 or 3 | Triangle density |
| Roughness | Finite scalar 0.0–1.0 inclusive | Strength of seeded silhouette deformation |

Provide validated inputs or return a descriptive error for invalid values. Validate before allocating mesh buffers. No silent clamping of invalid generator inputs.

Output: mesh-local positions and triangle indices, independent of render-world objects, materials, entity IDs and timing. Normal construction may live alongside geometry generation or in a small mesh adaptation module.

Set a documented generator version (e.g. `rock-v1`). The generator version, seed and full parameters constitute the reproduction description. Equal inputs must yield equal ordered geometry on repeated calls in the same build and platform. Do not promise bitwise equality across arbitrary floating-point implementations or future generator versions.

### M1-F02 — Base topology and deformation

Use an icosahedron as the starting polyhedron and subdivide its triangular faces by sharing edge midpoints on the sphere. Retain indexed, closed topology. Avoid creating duplicate vertices along shared edges during subdivision. Expected canonical mesh sizes:

| Subdivision level | Unique vertices | Triangles |
| --- | ---: | ---: |
| 1 | 42 | 80 |
| 2 | 162 | 320 |
| 3 | 642 | 1,280 |

Apply controlled, seeded radial or equivalent coherent deformation to the base geometry. Prefer broad variations in silhouette and several irregular facets rather than independently jittering every vertex. Ensure bounded positive radial distances and outward-facing winding. The exact deformation function and seeded random sequence are implementation decisions. A tiny deterministic integer-based PRNG is sufficient; document its algorithm and how the generated values influence the shape.

- The same seed affects the same underlying shape as subdivision changes, as far as the chosen technique allows.
- Roughness zero yields an undeformed spherical base before aspect-ratio fitting.
- Higher roughness should visibly increase irregularity without producing spikes, intersecting triangles or implausibly jagged noise.
- Fit the deformed geometry to the requested dimensions using positive axis scaling.
- Centre the X and Z bounds around zero and place the lowest Y coordinate at zero. The rock's local origin therefore represents its ground placement, not necessarily its geometric centre.
- Interpret the dimensions as the final axis-aligned bounding-box extents (within normal floating-point tolerance).
- Return finite positions, valid indices and non-degenerate triangles, with consistently outward winding and a closed surface throughout the supported range.

A fixed seed must reproduce geometry. Changing only seed, roughness or dimensions should yield meaningful, explainable variation.

### M1-F03 — Rendering and normals

Convert the generated geometry to Bevy mesh assets. Support two shading modes for the same underlying geometry:

- **Flat:** one normal per triangle; expand vertices per face if necessary. This is the default and should emphasise faceted geometry.
- **Smooth:** shared-vertex normals derived from incident faces, using a documented weighting scheme.

Compute normals from the final deformed and scaled geometry. All normals must be finite, unit length within tolerance and consistently outward. Shading must not change the mesh silhouette, placement or triangle count.

Use standard opaque matte materials and a restrained neutral stone colour. Keep the material the same across variants so geometry, rather than colour, drives the comparison. Preserve the existing M0 key light, ambient light, world grid and axes.

Distinguish canonical unique vertex count from render vertex count in diagnostics; flat shading may have three render vertices per triangle.

## 5. Asset laboratory

### M1-F04 — Reference gallery

On launch, display six independently generated rocks, arranged on the existing ground plane in a two-row, three-column gallery. Keep the original one-metre cube as a size reference, in a separate non-overlapping position.

Use a default base seed of 42 and three column seeds 42, 43 and 44. Both rows use the same column seeds. For each column, calculate its seed as the base seed plus the zero-based column index, using wrapping u64 arithmetic.

| Row / position | Preset | Dimensions X × Y × Z (m) | Roughness |
| --- | --- | --- | ---: |
| Back row, negative Z | Weathered | 1.2 × 0.8 × 1.0 | 0.20 |
| Front row, positive Z | Rugged | 1.5 × 1.1 × 1.0 | 0.65 |

Use subdivision level 2 and flat shading by default. Arrange gallery objects with a visible gap around each rock (suggested centres X = -3, 0, 3 and Z = -2, +2). Provide an initial elevated view that frames the complete gallery; retain a consistent view when regenerating so users can compare results. The exact positions and camera defaults may be adjusted for presentation and must be documented. Row and column mapping must remain deterministic.

The presets are starting points, not independent algorithms. Adjust parameters if the initial values do not produce a satisfactory visual distinction; document any changes. Verify the effect of roughness separately with all other parameters fixed in a visual or test comparison.

### M1-F05 — Runtime controls

Retain M0's mouse controls and add only:

| Input | Action |
| --- | --- |
| G | Advance the base seed by three (wrapping on overflow) and regenerate all six rocks |
| 1 / 2 / 3 | Set subdivision level and regenerate geometry with the same seeds and presets |
| F | Toggle flat/smooth shading without changing canonical geometry |
| R | Restore the current gallery's initial camera view (no change to seeds or shading) |

Keep the camera unchanged on G, F and subdivision changes. Using a fresh launch reproduces the initial state. No parameter editor, picking system or individual asset selection is needed.

Generate only at startup or when geometry-affecting settings change. Shading changes may rebuild the render meshes from stored canonical geometry, but must not change geometry. Do not regenerate every frame.

Replace existing mesh contents or remove superseded mesh assets so repeated interaction does not accumulate rendered entities, meshes or materials. Keep scene setup, generation, mesh conversion and camera interaction separate without introducing speculative plugin or registry systems.

### M1-F06 — Diagnostics

Extend the existing overlay without obscuring the gallery. Display:

- FPS and application frame duration (retain M0's smoothed readings).
- Generator version, base seed / current seed range, subdivision and shading mode.
- Canonical vertices and triangles per rock; render vertices per rock if different.
- CPU duration of the most recent batch's geometry generation, clearly labelled (six rocks, in ms or µs; exclude rendering and GPU upload).
- Control hints.

Document both presets and the position-to-seed mapping in the README or a linked explanation. Exact per-entity world labels are not required.

## 6. Testing and verification

### 6.1 Automated tests

Add focused tests for the concrete generator, mesh normal construction, and runtime state where practical.

- Equal parameters, seed and version produce identical ordered positions and indices; different representative seeds produce distinct geometry.
- For levels 1, 2 and 3, verify the expected counts, valid index bounds and consistent closed topology (each undirected edge has exactly two oppositely oriented incident faces).
- Verify finite positions, nonzero triangle area, outward winding (relative to a known interior point retained by the generator or equivalent invariant), and bounding-box extents/origin.
- Exercise roughness 0, 1 and both presets over several fixed seeds (include 0, 42, 43, 44 and `u64::MAX`), representative dimensions and range endpoints. Reject invalid levels, non-finite/out-of-range scalars and dimensions.
- Prove that flat and smooth modes preserve positions (allow render vertex expansion) and triangle geometry. Verify finite unit normals and appropriate face/vertex orientation.
- Verify seed sequencing and settings changes, including wraparound, where feasible without graphics.
- Preserve existing M0 camera tests; update expectations if the documented starting view changes.

Run:

```sh
cargo fmt --check
cargo clippy --locked --all-targets
cargo test --locked
cargo build --locked
```

Record actual results, warnings and limitations.

### 6.2 Manual visual acceptance

Run `cargo run --locked` from the repository root:

1. Verify the default gallery shows six grounded, separated stones and the reference cube. Rocks should read as natural irregular stones with distinct silhouettes, not cloned spheres or spiky debris.
2. Orbit through the gallery, zoom to inspect facets and pan between stones. Check shadowing, ground contact, triangle seams and visible winding defects (holes or inverted facets).
3. Press G several times. Confirm varied but coherent shapes, stationary camera and correct seed readout. Relaunch and compare the initial gallery with the first capture.
4. Switch between subdivision levels 1, 2 and 3 for the same seeds. Inspect silhouette, facet density and the reported counts.
5. Toggle flat/smooth shading. Verify a visible normal/shading difference but unchanged shape and location.
6. Verify camera reset and M0 controls, overlay legibility after resizing, clean exit and absence of repeated runtime errors.
7. Repeatedly change seed, subdivision and shading (at least 30 changes in total). Confirm scene counts do not grow monotonically; inspect code and/or use temporary instrumentation to confirm that old mesh assets are discarded or reused.

Capture at least the default flat-shaded gallery and a matching smooth-shaded view, with seeds, preset parameters, subdivision, generator version and settings recorded. Also capture or document the roughness-only comparison and a new seed batch. If graphical verification is unavailable, state which criteria remain for maintainer review; do not fabricate visual outcomes.

### 6.3 Baseline observations

On the primary machine, report:

- Toolchain, platform, Bevy version and build profile.
- Batch CPU geometry-generation durations for each subdivision (report measurement method and several runs, or label single readings).
- Idle FPS/frame duration in the default view, logical and physical window size.
- Any notable generation hitch or visual issue when changing settings.

There is no numeric FPS or generation-time threshold in M1. Compare cautiously with M0 because scene complexity differs.

## 7. Acceptance criteria

| ID | Criterion |
| --- | --- |
| AC01 | Locked build and checks pass with no new direct dependencies or incidental upgrades. |
| AC02 | Seeded generator returns reproducible ordered geometry with the specified indexed topology, dimensions, and ground-relative origin. |
| AC03 | Geometry invariants and normal calculations pass focused automated tests. |
| AC04 | Six distinguishable, visually convincing rocks appear in the gallery with reference cube, consistent lighting and clear separation. |
| AC05 | G and subdivision controls regenerate only on setting changes; seed sequencing and reported counts match the contract. |
| AC06 | Flat/smooth shading changes normals without modifying canonical geometry, silhouette or placement. |
| AC07 | M0 camera controls remain usable; interacting with generator settings does not move the camera. |
| AC08 | Repeated regeneration does not retain obsolete entities or mesh assets; the application exits normally. |
| AC09 | Overlay, documentation, screenshots and measurements contain enough information to reproduce and compare the inspected variants. |
| AC10 | No unrelated gameplay, generic asset framework or offline pipeline is introduced. |

## 8. Deliverables and review

- Working Rust rock generator, Bevy mesh adaptation and gallery.
- Focused tests alongside the implementation.
- This specification under `docs/milestones/`.
- Updated README with launch command, controls, parameters, preset mapping and reproduction instructions.
- `docs/milestones/M1-verification.md` and representative screenshot evidence (unless graphical verification is unavailable).
- Focused commits on the milestone branch, pushed for review per `AGENTS.md`.

Report the branch and commit SHA, checks, visual outcomes, baseline observations, documented parameter/deformation choices and remaining limitations. Do not merge before review.

M1 is complete when the automated contract and visual quality have been accepted by the maintainer. The next generation technique will be selected based on what we learn; do not implement it here.

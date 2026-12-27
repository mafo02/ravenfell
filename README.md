# Ravenfell

Ravenfell is an experimental fantasy world-building laboratory built with Rust and Bevy. Its focus is procedural asset generation and the incremental composition of those assets into a world.

The project explores two generation pipelines:

- **Offline generation** produces assets ahead of time so they can be inspected, refined, and reused.
- **Runtime generation** produces assets as the world is assembled or explored in Bevy.

Generation should be reproducible where practical. Given the same seed, inputs, and generator version, a run should produce the same result. This makes it easier to revisit a world, compare changes, and compose it one piece at a time.

The repository currently contains a minimal Rust executable with Bevy declared as a dependency. The generation pipelines and world composition are project goals.

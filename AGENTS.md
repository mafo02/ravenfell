# Working on Ravenfell

Work in small, specification-driven milestones. Define the scope and acceptance criteria before implementation, and keep each change focused on what the milestone needs.

- Use idiomatic Rust and keep dependencies minimal. Introduce abstractions when concrete use cases justify them.
- Make procedural generation deterministic where practical. Pass seeds explicitly and record the seed, relevant settings, and generator version when reproducing an output.
- Visually verify changes that affect generated assets or rendered scenes. Use representative seeds and compare the results against the milestone's acceptance criteria. Record the seeds and settings used for review.

## Branches and review

Create a milestone branch from `master`. Push the branch for review before merging. Direct commits to `master` or merging before review require explicit authorization.

## Verification

Run these checks before handing off a milestone:

```sh
cargo fmt --check
cargo clippy --locked --all-targets
cargo test --locked
cargo build --locked
```

Keep `Cargo.lock` tracked. Report which checks passed, failed, or could not run, and include the reason for any limitation. Report visual verification separately when the milestone affects visible output.

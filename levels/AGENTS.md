# Level Contract

## Overview
`levels/*.json` describes the shared level content in Godot coordinates: platforms, walls, house/cave shells, coins, spikes, spiders, goals and kill zones. Rust reads it directly; the Godot importer uses the same layout by convention.

## Boundaries
- Does: define static level geometry and spawn/entity positions.
- Does not: contain runtime state, visuals, audio or engine-specific node paths.

## Non-Obvious Rules
- Coordinates match Godot: `+x` right, `+y` down, pixels, radians.
- `pos` is the center for platforms/walls and the floor point for house/cave shells.
- New entity kinds must be added to `crates/sim/src/level.rs` and handled by the simulation and renderer.
- A Rust-only story may temporarily change this contract before Godot catches up; document that in the story.

## Verification
Run from `rust/`:
- `cargo test -p sky-sim --test contract`
- `cargo run -p sky-bench -- --json` loads and validates the default level.
- Counts and key positions pinned by `contract.rs` must be updated together with the JSON.

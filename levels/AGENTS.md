# Level Contract

## Overview
`levels/*.json` describes the shared level content in Godot coordinates: platforms, walls, house/cave shells, coins, spikes, spiders, goals, kill zones, the pit cave and drips. Both runtimes read the files directly; `index.json` is the shared menu list.

## Boundaries
- Does: define static level geometry and spawn/entity positions.
- Does not: contain runtime state, visuals, audio or engine-specific node paths.

## Non-Obvious Rules
- Coordinates match Godot: `+x` right, `+y` down, pixels, radians.
- `pos` is the center for platforms/walls and the floor point for house/cave shells.
- `index.json` lists levels in menu order; both runtimes build their menus from it.
- New entity kinds must be added to `crates/sim/src/level.rs`, the Godot
  `level_geometry.gd` builder, the simulation and the renderer.
- The Godot editor saves into the same file Rust reads. Houses, caves,
  cave tunnels and drip sources are preserved unchanged by both editors.

## Verification
Run from `rust/`:
- `cargo test -p sky-sim --test contract`
- `cargo run -p sky-bench -- --json` loads and validates the default level.
- `cargo test -p sky-sim --test editor_contract` checks the menu list and saved files.
- Counts and key positions pinned by `contract.rs` must be updated together with the JSON.

# Level Contract

## Overview
`levels/*.json` describes the shared level content in Godot coordinates: platforms, walls, house/cave shells, coins, spikes, spiders, goals, kill zones, the pit cave and drips. Active Rust reads and writes the files directly; the frozen Godot version still reads them as an archive. `index.json` is the shared menu list.

## Boundaries
- Does: define static level geometry and spawn/entity positions.
- Does not: contain runtime state, visuals, audio or engine-specific node paths.

## Non-Obvious Rules
- Coordinates match Godot: `+x` right, `+y` down, pixels, radians.
- `pos` is the center for platforms/walls and the floor point for house/cave shells.
- `index.json` lists levels in menu order; both runtimes build their menus from it.
- New entity kinds are added to `crates/sim/src/level.rs`, the simulation and
  the renderer. The Godot `level_geometry.gd` builder is frozen and is not
  updated for new kinds.
- The Rust editor saves into the same file the frozen Godot version can still
  read. Houses, caves, cave tunnels and drip sources are preserved unchanged.
- `world.bounds` defines the level extent and the Rust camera limits.
- `goblin` entities carry their own patrol parameters and `dialogue` lines;
  the simulation owns patrol, looking around and dialogue progression.

## Verification
Run from `rust/`:
- `cargo test -p sky-sim --test contract`
- `cargo run -p sky-bench -- --json` loads and validates the default level.
- `cargo test -p sky-sim --test editor_contract` checks the menu list and saved files.
- Counts and key positions pinned by `contract.rs` must be updated together with the JSON.

Godot contract tests are archived together with the frozen Godot version.

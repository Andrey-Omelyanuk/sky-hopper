# sky-sim

## Overview
Engine-agnostic, deterministic fixed-tick simulation for Sky Hopper. It is the source of truth for movement, collisions, level geometry, FOV rays, fog memory and gameplay state.

## Boundaries
- Does: level JSON loading/validation/saving, the shared level manifest,
  engine-agnostic editor model, static AABB world, player movement, vision
  rays, fog memory, coins/spikes/spiders/goal/weapons, death and respawn,
  drip timing.
- Does not: render, light, play sound, read input devices, or know about macroquad/Godot types.

## Patterns
- Keep per-tick systems in `sim.rs`; state lives in ECS resources.
- Tests in `crates/sim/tests/` mirror story behavior and use real per-tick stepping.
- New level entity variants must be handled in `level.rs`, `world.rs`, `fog.rs`, `gameplay.rs` and the renderer.
- `editor.rs` only mutates the `Level`; input and drawing live in `crates/view`.
  Houses, caves, cave tunnels and drip sources are never edited.

## Non-Obvious Rules
- `levels/*.json` is the shared contract; `crates/sim/tests/contract.rs` pins its current counts. Update that test when a story intentionally changes the level layout.
- The level's `kill_plane_y` is the real death boundary; `KillZone` entities are kept for Godot parity and ignored by the Rust collision world.
- A cave/tunnel may need a render marker plus separate solid platforms; not every visual region is a blocking entity.

## Verification
Run from `rust/`:
- `cargo test -p sky-sim`
- `cargo test -p sky-sim --test contract`
- `cargo fmt -p sky-sim -- --check`
- `cargo clippy -p sky-sim --all-targets -- -D warnings`

Behavior tests should use the shared `levels/level1.json` when the story is about the real level.

# Rust Sky Hopper

## Overview
Active Rust implementation of Sky Hopper: deterministic simulation, benchmark and macroquad renderer. The Godot version is frozen as an archived reference: all new features, fixes and stories happen here in `rust/`. Rust visual/gameplay parameters are authoritative and do not have to be synced back to the frozen Godot code.

## Boundaries
- Does: active development of the level contract consumer, fixed-tick simulation, FOV/fog memory, gameplay entities, editor, renderer, synthesized audio, benchmarks.
- Does not: update Godot `scenes/`, `scripts/`, `resources/` or Godot `tests/*.gd`; that version is frozen.
- Does not: require porting Rust behavior back to Godot.

## Tech Stack
Rust 2021, `bevy_ecs`, `glam`, `serde_json`, `macroquad`, system audio players (`pw-play`/`aplay`).

## Architecture
- `crates/sim` — engine-agnostic simulation and level contract.
- `crates/bench` — headless benchmarks, replay traces and report comparison.
- `crates/view` — macroquad renderer, CPU lighting, FOV overlay, audio.
- `../levels` — shared JSON level data and replay input.

## Non-Obvious Rules
- `levels/index.json` is the shared menu list and `levels/*.json` is the shared
  level contract. Active Rust reads and writes them; the frozen Godot version
  still reads the same files as an archive. The editor saves back into them.
- Camera limits come from `level.world.bounds`; do not hardcode per-level
  camera bounds in Rust.
- The simulation owns geometry, movement, vision rays and object state. Audio and lighting are presentation concerns and live in `crates/view`.
- Audio events are derived by comparing simulation state between frames; the simulation must not depend on a window or audio device.
- The renderer's FOV overlay is screen-space: anything outside the cone, including the sky, is dark.

## Verification
Run from `rust/`:
- `cargo test --all-targets`
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- Render smoke: `cargo run -p sky-view -- --screenshot /tmp/sky-view.png --at-tick 0`
- Shared editor contract: `cargo test -p sky-sim --test editor_contract`

A story is done when its Rust behavior tests are green, formatting/clippy pass, and the render smoke produces a PNG. Do not modify the frozen Godot version to satisfy a new story.

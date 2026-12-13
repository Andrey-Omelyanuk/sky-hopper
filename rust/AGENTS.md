# Rust Sky Hopper

## Overview
Parallel Rust implementation of Sky Hopper: deterministic simulation, benchmark and macroquad renderer. Godot remains the gameplay reference, but new Rust-only content may land here first and catch up in Godot later.

## Boundaries
- Does: level contract, fixed-tick simulation, FOV/fog memory, gameplay entities, renderer, synthesized audio, benchmarks.
- Does not: update Godot scenes or GDScript. Godot is ported separately after the Rust behavior is settled.
- Does not: merge or replace the Godot runtime.

## Tech Stack
Rust 2021, `bevy_ecs`, `glam`, `serde_json`, `macroquad`, system audio players (`pw-play`/`aplay`).

## Architecture
- `crates/sim` — engine-agnostic simulation and level contract.
- `crates/bench` — headless benchmarks, replay traces and report comparison.
- `crates/view` — macroquad renderer, CPU lighting, FOV overlay, audio.
- `../levels` — shared JSON level data and replay input.

## Non-Obvious Rules
- `levels/index.json` is the shared menu list and `levels/*.json` is the shared
  level contract. Both Rust and Godot read them directly; the editor saves
  back into the same files.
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

A story is done when its behavior tests are green, formatting/clippy pass, and the render smoke produces a PNG.

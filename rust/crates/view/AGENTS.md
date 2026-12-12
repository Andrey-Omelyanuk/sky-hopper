# sky-view

## Overview
Macroquad renderer for the Rust simulation: sky and parallax, world geometry, CPU light map, FOV overlay, fog memory, HUD and synthesized sound effects.

## Boundaries
- Does: draw the simulation, approximate Godot lighting, turn simulation state into audio events, take deterministic screenshots.
- Does not: own gameplay rules or mutate the simulation outside normal input/replay stepping.

## Patterns
- Keep pure visual/audio helpers testable without a window (colours, attenuation, cone inclusion, WAV encoding).
- Draw world geometry under the lighting material; draw UI and FOV overlays after it.
- Audio uses a system player and must degrade to silence when no player is available.

## Non-Obvious Rules
- The FOV overlay is drawn after the sky, so the moon and stars are hidden outside the vision cone.
- The light map is a low-resolution CPU texture; ambient is applied per world sample, so cave regions can opt out of moonlight.
- Sound events are derived from state changes, not emitted by the simulation. Proximity attenuation must be computed here from player and source positions.

## Verification
Run from `rust/`:
- `cargo test -p sky-view`
- `cargo fmt -p sky-view -- --check`
- `cargo clippy -p sky-view --all-targets -- -D warnings`
- Render smoke: `cargo run -p sky-view -- --screenshot /tmp/sky-view.png --at-tick 0`

Pure helpers should have unit tests; screenshots are a smoke check, not a pixel-perfect oracle.

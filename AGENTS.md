# Godot Sky Hopper

## Overview
Godot 4 implementation of Sky Hopper and the gameplay reference for the parallel
Rust port. Scenes, GDScript, lighting, synthesized audio and the headless test
harness live here.

## Boundaries
- Does: level scenes, player/enemy/weapon behavior, vision cone and fog memory,
  lighting, synthesized sound, HUD and menu.
- Does not: read `levels/*.json` at runtime. The shared level contract is
  mirrored into `scenes/main.tscn` and `scenes/level2.tscn` by hand.
- Does not: own the Rust simulation or its benchmarks; those live in `rust/`.

## Tech Stack
Godot 4.3+ (verified on 4.5), GDScript, GL Compatibility renderer. No external
art or audio assets: visuals are drawn by code and sounds are synthesized.

## Architecture
- `scenes/` — level and entity scenes.
- `scripts/` — GDScript behavior, drawing and lighting.
- `resources/` — FOV/memory shaders and generated light textures.
- `tests/` — standalone `SceneTree` scripts run headlessly.
- `levels/` — shared JSON contract and replay input (Rust reads it directly).

## Patterns
- Code-drawn visuals use `_draw()` and exported sizes, not `.png` files.
- Level geometry is composed from `platform.tscn` (surface) and
  `rock_platform.tscn` (cave/underground).
- Per-behavior tests live in `tests/*_test.gd`; each test function is named after
  the story behavior it proves.

## Non-Obvious Rules
- `VisionMask` is a screen-space `CanvasLayer` above the sky and parallax. It
  hides everything outside the cone, including the moon and directional light,
  so vision must not be implemented per-object.
- The first-level pits are entrances to `PitCave`. The cave floor top is at
  y=840 while `KillZone` starts at y=1000; do not raise the kill zone or move the
  floor, or falling into a pit kills the player again.
- `Player/Camera2D.limit_bottom` must stay below the cave floor so the camera can
  follow the player underground.
- `MoonLight` is disabled while the player is inside a `pit_caves` node: the
  moon is weak and cold and must not light the cave depth.
- A change to `levels/*.json` still needs a matching manual edit of the Godot
  scene; the importer is a convention, not runtime code.

## Verification
Run from the project root:
- `tools/godot/godot --headless --path . --script tests/smoke_test.gd`
- `tools/godot/godot --headless --path . --script tests/levels_test.gd`
- `tools/godot/godot --headless --path . --script tests/pit_cave_test.gd`

A story is done when its behavior tests are green, the full suite above passes,
and each `## Поведение` item has a test named after it.

## Dependencies
- `levels/` shared JSON contract (mirrored manually).
- Godot 4.3+ runtime; local portable build lives in `tools/godot/`.

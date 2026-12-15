# Sky Hopper (Godot version frozen)

## Status
**The Godot version is frozen.** Do not modify `scenes/`, `scripts/`, `resources/`,
the Godot `tests/*.gd` suites, or Godot-specific behavior as part of new work.
It is kept as an archived gameplay/visual reference. All active development,
fixes and new stories happen only in `rust/`.

## Overview
Archived Godot 4 implementation of Sky Hopper. Scenes, GDScript, lighting,
synthesized audio and the headless test harness live here and are preserved as
the frozen reference.

## Boundaries
- Does: preserve the archived Godot implementation: runtime loading of
  `levels/*.json`, level scenes, player/enemy/weapon behavior, vision cone and
  fog memory, lighting, synthesized sound, HUD, menu and the level editor.
- Does not: accept new features, fixes or visual changes; the Godot runtime is
  frozen.
- Does not: own the active Rust simulation, benchmarks or renderer; those live
  in `rust/`.
- Does not: create new levels or edit houses/caves/drip sources in the frozen
  editor version; they are preserved on save.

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
These rules describe the frozen Godot runtime and are kept for reading only.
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
- `scenes/main.tscn` and `scenes/level2.tscn` are environment templates; the
  `World/LevelGeometry` node clears itself and builds entities from the JSON.
  Do not mirror geometry back into the scenes.
- `GameState` carries the selected level between menu, game and editor.
  Geometry is built deferred because a scene cannot add children during its
  own `_ready`; `game.gd` also resolves `Goal`/`Player` deferred.
- The editor saves into the same `res://levels/*.json` file Rust reads, so an
  edit made in one runtime is visible to the other on the next level load.

## Verification
Active verification runs from `rust/` and is defined in `rust/AGENTS.md`:
- `cargo test --all-targets`
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`

The archived Godot suite below is kept for reference and is not required for
new work:
- `tools/godot/godot --headless --path . --script tests/smoke_test.gd`
- `tools/godot/godot --headless --path . --script tests/levels_test.gd`
- `tools/godot/godot --headless --path . --script tests/pit_cave_test.gd`
- `tools/godot/godot --headless --path . --script tests/level_editor_test.gd`

A story is done when its Rust behavior tests are green, formatting/clippy pass,
and each `## Поведение` item has a test named after it.

## Dependencies
- `levels/` shared JSON contract (mirrored manually).
- Godot 4.3+ runtime; local portable build lives in `tools/godot/`.

extends SceneTree

## Нагрузочный прогон Godot-версии: добавляет N проб памяти и M платформ,
## затем измеряет время физических кадров. Это «сырой» замер всего кадра
## (свет, маска, физика, fog memory), а не только Rust-подобного тика.
##
## Запуск:
##   godot --headless --path . --script tests/scaling_trace.gd -- \
##     --memory 5000 --solids 1000 --ticks 300 --out /tmp/godot_scaling.json

const PROBE_SCRIPT := "res://tests/memory_probe.gd"
const PLATFORM_SCENE := "res://scenes/platform.tscn"
const LEVEL_SCENE := "res://scenes/main.tscn"
const LEVEL_JSON := "res://levels/level1.json"

var _memory := 1000
var _solids := 0
var _ticks := 300
var _seed := 1
var _out := "user://scaling_godot.json"


class Lcg:
	var state: int

	func _init(seed_value: int) -> void:
		state = seed_value ^ -7046029254386353131
		if state == 0:
			state = 1

	func next_u64() -> int:
		state = state * 6364136223846793005 + 1442695040888963407
		return state

	func unit() -> float:
		var shifted := (next_u64() >> 11) & 0x1FFFFFFFFFFFFF
		return float(shifted) / 9007199254740992.0

	func next_range(min_value: float, max_value: float) -> float:
		return min_value + (max_value - min_value) * unit()


func _initialize() -> void:
	_parse_args()
	_run.call_deferred()


func _parse_args() -> void:
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		match args[i]:
			"--memory":
				i += 1
				if i < args.size():
					_memory = int(args[i])
			"--solids":
				i += 1
				if i < args.size():
					_solids = int(args[i])
			"--ticks":
				i += 1
				if i < args.size():
					_ticks = int(args[i])
			"--seed":
				i += 1
				if i < args.size():
					_seed = int(args[i])
			"--out":
				i += 1
				if i < args.size():
					_out = args[i]
		i += 1


func _run() -> void:
	Engine.physics_ticks_per_second = 60
	Engine.max_physics_steps_per_frame = 1
	seed(_seed)

	var level_data: Variant = _read_json(LEVEL_JSON)
	var level_name := "level1_night_hills"
	var level_entities := 0
	var level_coins := 0
	var level_blocking := 0
	var min_x := -40.0 + 64.0
	var max_x := 3810.0 - 64.0
	var ground := 750.0
	if level_data is Dictionary:
		level_name = String(level_data.get("name", level_name))
		for entity in level_data.get("entities", []):
			level_entities += 1
			var kind := String(entity.get("kind", ""))
			if kind == "coin":
				level_coins += 1
			elif kind in ["platform", "wall", "house", "cave"]:
				level_blocking += 1
		var world_data: Dictionary = level_data.get("world", {})
		var bounds: Dictionary = world_data.get("bounds", {})
		var bounds_min: Dictionary = bounds.get("min", {})
		var bounds_max: Dictionary = bounds.get("max", {})
		min_x = float(bounds_min.get("x", -40.0)) + 64.0
		max_x = float(bounds_max.get("x", 3810.0)) - 64.0
		ground = float(world_data.get("kill_plane_y", 750.0))

	var scene := load(LEVEL_SCENE) as PackedScene
	if scene == null:
		push_error("[scaling] не загрузилась сцена " + LEVEL_SCENE)
		quit(1)
		return

	var main := scene.instantiate()
	root.add_child(main)
	await process_frame
	await physics_frame
	await process_frame

	var world := main.get_node("World") as Node2D
	var probe_script := load(PROBE_SCRIPT) as Script
	var platform_scene := load(PLATFORM_SCENE) as PackedScene

	# Same LCG and ranges as `crates/sim/src/scenario.rs`.
	var rng := Lcg.new(_seed)
	var coin_min_y := ground - 650.0
	var coin_max_y := ground - 130.0
	for i in _memory:
		var probe := Node2D.new()
		probe.set_script(probe_script)
		probe.position = Vector2(
			rng.next_range(min_x, max_x),
			rng.next_range(coin_min_y, coin_max_y)
		)
		world.add_child(probe)

	var solid_min_y := ground - 950.0
	var solid_max_y := ground - 550.0
	for i in _solids:
		var platform := platform_scene.instantiate()
		platform.position = Vector2(
			rng.next_range(min_x, max_x),
			rng.next_range(solid_min_y, solid_max_y)
		)
		platform.size = Vector2(48.0, 16.0)
		world.add_child(platform)

	var player := main.get_node("World/Player") as CharacterBody2D
	var vision := player.get_node_or_null("Vision") as Node2D
	player.set("mouse_aim", false)
	if vision != null:
		player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)

	# Дать сцене собрать коллайдеры и память.
	for i in 30:
		await physics_frame

	var times: Array = []
	var start_us := Time.get_ticks_usec()
	var t0 := start_us
	for i in _ticks:
		await physics_frame
		var now := Time.get_ticks_usec()
		times.append(now - t0)
		t0 = now

	var total_us := Time.get_ticks_usec() - start_us
	var total_ms := float(total_us) / 1000.0
	times.sort()
	var p50 := _percentile_ms(times, 0.50)
	var p95 := _percentile_ms(times, 0.95)
	var max_ms := 0.0 if times.is_empty() else float(times[-1]) / 1000.0
	var mean_ms := 0.0
	if not times.is_empty():
		for sample in times:
			mean_ms += float(sample)
		mean_ms = mean_ms / 1000.0 / float(times.size())
	var ticks_per_sec := 0.0 if total_ms <= 0.0 else float(_ticks) / (total_ms / 1000.0)

	var memory_node := main.get_node_or_null("Memory/FogMemory")
	var fog_entries := 0
	var seen_cells := 0
	if memory_node != null:
		fog_entries = (memory_node.call("get_memory_entries") as Array).size()
		var seen: Dictionary = memory_node.call("get_seen_stats")
		seen_cells = int(seen.get("revealed", 0))

	var trace := {
		"engine": "godot",
		"mode": "scaling",
		"scenario": "scaling-%d-%d" % [_memory, _solids],
		"level": LEVEL_JSON,
		"level_name": level_name,
		"entities": level_entities + _memory + _solids,
		"coins": level_coins + _memory,
		"blocking": level_blocking + _solids,
		"synthetic": {
			"memory": _memory,
			"solids": _solids,
			"seed": _seed,
		},
		"memory": {
			"entries": fog_entries,
			"seen_cells": seen_cells,
		},
		"warmup": 30,
		"tick_rate": 60,
		"tick_ms_mean": mean_ms,
		"total_ms": total_ms,
		"static_memory_kb": int(OS.get_static_memory_usage() / 1024),
		# Legacy flat fields kept for older tooling.
		"memory_probes": _memory,
		"synthetic_solids": _solids,
		"ticks": _ticks,
		"seed": _seed,
		"fog_entries": fog_entries,
		"seen_cells": seen_cells,
		"tick_ms_p50": p50,
		"tick_ms_p95": p95,
		"tick_ms_max": max_ms,
		"ticks_per_sec": ticks_per_sec,
	}

	var file := FileAccess.open(_out, FileAccess.WRITE)
	if file == null:
		push_error("[scaling] не удалось записать " + _out)
		quit(1)
		return
	file.store_string(JSON.stringify(trace))
	file.close()

	print("[scaling] memory=%d solids=%d entries=%d p50=%.3f ms p95=%.3f ms → %s" % [
		_memory, _solids, fog_entries, p50, p95,
		ProjectSettings.globalize_path(_out),
	])
	quit(0)


func _read_json(path: String) -> Variant:
	if not FileAccess.file_exists(path):
		return null
	return JSON.parse_string(FileAccess.get_file_as_string(path))


func _percentile_ms(sorted: Array, p: float) -> float:
	if sorted.is_empty():
		return 0.0
	var index := int(round(float(sorted.size() - 1) * p))
	return float(sorted[index]) / 1000.0

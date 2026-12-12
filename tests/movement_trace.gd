extends SceneTree

## Снимает траекторию реального игрока из `scenes/main.tscn` по общему
## replay-файлу, чтобы сравнить её с Rust-симуляцией.
##
## Запуск:
##   godot --headless --path . --script tests/movement_trace.gd -- \
##     --replay res://levels/replays/jump_right.json --out /tmp/godot_trace.json
##
## Затем:
##   cargo run -p sky-bench --bin trace_diff -- /tmp/rust_trace.json /tmp/godot_trace.json

const DEFAULT_REPLAY := "res://levels/replays/jump_right.json"
const DEFAULT_OUT := "user://movement_trace_godot.json"
const LEVEL_JSON := "res://levels/level1.json"
const LEVEL_SCENE := "res://scenes/main.tscn"

var _replay_path := DEFAULT_REPLAY
var _out_path := DEFAULT_OUT
## Текущее состояние действий, чтобы action_press вызывался только на переходе.
var _pressed := {}


func _initialize() -> void:
	_parse_args()
	_run.call_deferred()


func _parse_args() -> void:
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		match args[i]:
			"--replay":
				i += 1
				if i < args.size():
					_replay_path = args[i]
			"--out":
				i += 1
				if i < args.size():
					_out_path = args[i]
		i += 1


func _run() -> void:
	# Один физический тик на итерацию, чтобы кадры трассы совпадали 1:1.
	Engine.physics_ticks_per_second = 60
	Engine.max_physics_steps_per_frame = 1

	var replay: Variant = _read_json(_replay_path)
	if replay == null:
		push_error("[trace] не загрузился replay: " + _replay_path)
		quit(1)
		return

	var level_data: Variant = _read_json(LEVEL_JSON)
	if level_data == null:
		push_error("[trace] не загрузился " + LEVEL_JSON)
		quit(1)
		return

	var scene := load(LEVEL_SCENE) as PackedScene
	if scene == null:
		push_error("[trace] не загрузилась сцена " + LEVEL_SCENE)
		quit(1)
		return

	var main := scene.instantiate()
	root.add_child(main)
	await process_frame
	await physics_frame
	await process_frame

	var player := main.get_node("World/Player") as CharacterBody2D
	var vision := player.get_node_or_null("Vision") as Node2D
	# Прицел не влияет на движение, но убираем зависимость от курсора.
	player.set("mouse_aim", false)
	if vision != null:
		player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)
	player.call("set_controls_enabled", true)

	_release_all()
	var spawn := Vector2(
		float(level_data["player_spawn"]["x"]),
		float(level_data["player_spawn"]["y"])
	)
	player.call("respawn", spawn)

	# Один неиндексируемый тик: коллайдер включается deferred, и Rust тоже
	# делает один холостой тик после спавна.
	await physics_frame
	await process_frame

	var frames: Array = []
	var cursor := 0
	var current: Dictionary = { "move_x": 0.0, "jump": false }
	var replay_frames: Array = replay.get("frames", [])
	var total := int(replay.get("ticks", 0))
	if total <= 0 and not replay_frames.is_empty():
		total = int(replay_frames[-1].get("tick", 0)) + 1

	for tick in range(total):
		while cursor < replay_frames.size() and int(replay_frames[cursor].get("tick", 0)) <= tick:
			current = replay_frames[cursor]
			cursor += 1

		_apply_input(current)
		await physics_frame
		await process_frame

		frames.append({
			"tick": tick,
			"x": player.global_position.x,
			"y": player.global_position.y,
			"vx": player.velocity.x,
			"vy": player.velocity.y,
			"grounded": player.is_on_floor(),
			"alive": bool(player.call("is_alive")),
		})

	_release_all()

	var trace := {
		"engine": "godot",
		"level": String(level_data.get("name", "level1_night_hills")),
		"replay": _replay_path,
		"tick_rate": 60,
		"frames": frames,
		"summary": _summarize(frames),
	}

	var file := FileAccess.open(_out_path, FileAccess.WRITE)
	if file == null:
		push_error("[trace] не удалось записать " + _out_path)
		quit(1)
		return
	file.store_string(JSON.stringify(trace))
	file.close()

	print("[trace] записано %d кадров: %s" % [
		frames.size(), ProjectSettings.globalize_path(_out_path)
	])
	quit(0)


func _read_json(path: String) -> Variant:
	if not FileAccess.file_exists(path):
		return null
	return JSON.parse_string(FileAccess.get_file_as_string(path))


func _apply_input(current: Dictionary) -> void:
	var move_x := float(current.get("move_x", 0.0))
	_set_action("move_right", move_x > 0.01)
	_set_action("move_left", move_x < -0.01)
	_set_action("jump", bool(current.get("jump", false)))


func _set_action(action: String, pressed: bool) -> void:
	var was_pressed := bool(_pressed.get(action, false))
	if pressed and not was_pressed:
		Input.action_press(action)
		_pressed[action] = true
	elif not pressed and was_pressed:
		Input.action_release(action)
		_pressed[action] = false


func _release_all() -> void:
	for action in [
		"move_left", "move_right", "jump", "shoot",
		"toggle_torch", "weapon_slot_1", "weapon_slot_2", "restart",
	]:
		Input.action_release(action)
		_pressed[action] = false


func _summarize(frames: Array) -> Dictionary:
	if frames.is_empty():
		return {}

	var first: Dictionary = frames[0]
	var last: Dictionary = frames[-1]

	var jump_tick := -1
	for f in frames:
		if float(f["vy"]) < -1.0:
			jump_tick = int(f["tick"])
			break

	var landed_tick := -1
	if jump_tick >= 0:
		for f in frames:
			if int(f["tick"]) > jump_tick and bool(f["grounded"]):
				landed_tick = int(f["tick"])
				break

	var from_tick := 0
	var to_tick := frames.size() - 1
	if jump_tick >= 0:
		from_tick = jump_tick
		if landed_tick >= 0:
			to_tick = landed_tick

	var apex_y := INF
	var apex_tick := -1
	for i in range(from_tick, to_tick + 1):
		var f: Dictionary = frames[i]
		if float(f["y"]) < apex_y:
			apex_y = float(f["y"])
			apex_tick = int(f["tick"])

	var max_speed := 0.0
	var died_tick := -1
	for f in frames:
		var vx := float(f["vx"])
		var vy := float(f["vy"])
		max_speed = maxf(max_speed, sqrt(vx * vx + vy * vy))
		if died_tick < 0 and not bool(f["alive"]):
			died_tick = int(f["tick"])

	var apex_height: Variant = null
	var air_time: Variant = null
	var distance: Variant = null
	if jump_tick >= 0:
		apex_height = float(frames[jump_tick]["y"]) - apex_y
		if landed_tick >= 0:
			air_time = landed_tick - jump_tick
			distance = float(frames[landed_tick]["x"]) - float(frames[jump_tick]["x"])

	return {
		"start_x": float(first["x"]),
		"start_y": float(first["y"]),
		"final_x": float(last["x"]),
		"final_y": float(last["y"]),
		"jump_tick": null if jump_tick < 0 else jump_tick,
		"landed_tick": null if landed_tick < 0 else landed_tick,
		"apex_tick": null if apex_tick < 0 else apex_tick,
		"apex_y": null if apex_tick < 0 else apex_y,
		"apex_height": apex_height,
		"air_time_ticks": air_time,
		"horizontal_distance": distance,
		"max_speed": max_speed,
		"died_tick": null if died_tick < 0 else died_tick,
	}

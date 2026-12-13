extends SceneTree

## Поведение подземной пещеры между ямами, капели и холодной луны.
## Каждая функция называется по пункту истории.
##
## Запуск:
##   tools/godot/godot --headless --path . --script tests/pit_cave_test.gd

const LEVEL_SCENE := "res://scenes/main.tscn"
const DRIP_SCRIPT := preload("res://scripts/drip.gd")

var _failures: Array[String] = []


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	await _test_falling_into_the_first_pit_puts_the_player_in_the_cave_and_keeps_them_alive()
	await _test_falling_into_the_second_pit_puts_the_player_in_the_cave_and_keeps_them_alive()
	await _test_walking_through_the_cave_from_the_first_pit_to_the_second_lets_the_player_leave_through_the_second_pit()
	await _test_walking_through_the_cave_from_the_second_pit_to_the_first_lets_the_player_leave_through_the_first_pit()
	await _test_drips_fall_from_the_cave_ceiling_periodically()
	await _test_the_drip_sound_is_audible_next_to_the_drip()
	await _test_the_drip_sound_is_silent_far_from_the_drip()
	await _test_the_drip_sound_gets_quieter_with_distance()
	await _test_the_moon_in_the_sky_is_cold_not_a_warm_sun()
	await _test_the_moon_is_visible_only_inside_the_vision_cone()
	await _test_the_moon_is_not_visible_from_the_depth_of_the_cave()
	await _test_moonlight_is_weak_and_cold_and_does_not_light_the_cave_depth()
	await _test_moonlight_does_not_make_visible_what_is_outside_the_vision_cone()

	if _failures.is_empty():
		print("[pit_cave] OK: пещера, капель, звук и холодная луна работают")
		quit(0)
	else:
		print("[pit_cave] FAILED (%d):" % _failures.size())
		for failure in _failures:
			print("  - " + failure)
		quit(1)


func _test_falling_into_the_first_pit_puts_the_player_in_the_cave_and_keeps_them_alive() -> void:
	var level := await _load_level()
	var player := _player(level)
	player.call("respawn", Vector2(850.0, 600.0))

	var reached_cave := false
	for i in 240:
		await physics_frame
		if player.global_position.y > 780.0:
			reached_cave = true
			break

	_check(player.call("is_alive"), "игрок погиб, упав в первую яму")
	_check(reached_cave, "игрок не долетел до пещеры из первой ямы")
	_check(player.global_position.y > 690.0 and player.global_position.y < 880.0,
		"игрок не в пещере после падения в первую яму: y=%s" % player.global_position.y)
	_check(player.global_position.x > 760.0 and player.global_position.x < 1640.0,
		"игрок вне пещеры после падения в первую яму: x=%s" % player.global_position.x)

	await _unload_level(level)


func _test_falling_into_the_second_pit_puts_the_player_in_the_cave_and_keeps_them_alive() -> void:
	var level := await _load_level()
	var player := _player(level)
	player.call("respawn", Vector2(1500.0, 600.0))

	var reached_cave := false
	for i in 240:
		await physics_frame
		if player.global_position.y > 780.0:
			reached_cave = true
			break

	_check(player.call("is_alive"), "игрок погиб, упав во вторую яму")
	_check(reached_cave, "игрок не долетел до пещеры из второй ямы")
	_check(player.global_position.y > 690.0 and player.global_position.y < 880.0,
		"игрок не в пещере после падения во вторую яму: y=%s" % player.global_position.y)
	_check(player.global_position.x > 760.0 and player.global_position.x < 1640.0,
		"игрок вне пещеры после падения во вторую яму: x=%s" % player.global_position.x)

	await _unload_level(level)


func _test_walking_through_the_cave_from_the_first_pit_to_the_second_lets_the_player_leave_through_the_second_pit() -> void:
	var level := await _load_level()
	var escaped := await _walk_and_climb(level, 1.0, 1520.0, true)

	_check(escaped, "игрок не выбрался из второй ямы, пройдя пещеру слева направо")

	await _unload_level(level)


func _test_walking_through_the_cave_from_the_second_pit_to_the_first_lets_the_player_leave_through_the_first_pit() -> void:
	var level := await _load_level()
	var escaped := await _walk_and_climb(level, -1.0, 840.0, false)

	_check(escaped, "игрок не выбрался из первой ямы, пройдя пещеру справа налево")

	await _unload_level(level)


func _test_drips_fall_from_the_cave_ceiling_periodically() -> void:
	var level := await _load_level()
	var drips := get_nodes_in_group("drips")
	_check(drips.size() == 3, "в пещере должно быть три капли, найдено %d" % drips.size())

	for drip in drips:
		_check(drip.visible, "капля невидима в пещере")
		var source: Vector2 = drip.global_position
		var landing: Vector2 = drip.call("get_landing_position")
		_check(source.y < landing.y, "капля падает не вниз")
		_check(source.y >= 688.0 and source.y <= 692.0, "капля начинается не у потолка пещеры")
		_check(landing.y >= 838.0 and landing.y <= 842.0, "капля не долетает до пола пещеры")

	var drip: Node2D = drips[0]
	drip.set_process(false)
	var period: float = drip.get("period")
	var previous: float = drip.call("get_progress")
	var wrapped := false
	for i in int(ceil(period * 60.0)) + 4:
		drip.call("_process", 1.0 / 60.0)
		var progress: float = drip.call("get_progress")
		if progress < previous:
			wrapped = true
		previous = progress

	_check(wrapped, "капля не падает периодически с потолка")

	await _unload_level(level)


func _test_the_drip_sound_is_audible_next_to_the_drip() -> void:
	var level := await _load_level()
	var player := _player(level)
	var drip := _first_drip(level)
	drip.set_process(false)
	player.call("respawn", drip.call("get_landing_position"))

	drip.call("_process", float(drip.get("period")))

	var gain: float = drip.call("get_last_audio_gain")
	_check(gain > 0.9, "рядом с капелью звук не слышен: gain=%s" % gain)
	var audio: AudioStreamPlayer = drip.call("get_audio_player")
	_check(audio != null and audio.stream is AudioStreamWAV, "у капли нет синтезированного звука")
	if audio != null and audio.stream is AudioStreamWAV:
		var stream := audio.stream as AudioStreamWAV
		_check(stream.data.size() > 0, "синтезированный звук капли пустой")
		_check(stream.resource_path.is_empty(), "звук капли должен синтезироваться, а не читаться из файла")

	await _unload_level(level)


func _test_the_drip_sound_is_silent_far_from_the_drip() -> void:
	var level := await _load_level()
	var player := _player(level)
	var drip := _first_drip(level)
	drip.set_process(false)
	player.call("respawn", drip.call("get_landing_position") + Vector2(400.0, 0.0))

	drip.call("_process", float(drip.get("period")))

	var gain: float = drip.call("get_last_audio_gain")
	_check(is_zero_approx(gain), "звук капли слышен слишком далеко: gain=%s" % gain)
	var audio: AudioStreamPlayer = drip.call("get_audio_player")
	_check(audio != null and not audio.playing, "далёкая капля всё равно проигрывает звук")

	await _unload_level(level)


func _test_the_drip_sound_gets_quieter_with_distance() -> void:
	var near := DRIP_SCRIPT.gain_at(50.0, 300.0)
	var middle := DRIP_SCRIPT.gain_at(150.0, 300.0)
	var far := DRIP_SCRIPT.gain_at(250.0, 300.0)

	_check(near > middle, "звук капли не затихает при отдалении: %s <= %s" % [near, middle])
	_check(middle > far, "звук капли не затихает у границы слышимости: %s <= %s" % [middle, far])


func _test_the_moon_in_the_sky_is_cold_not_a_warm_sun() -> void:
	var level := await _load_level()
	var moon := level.get_node_or_null("Backdrop/MoonLayer/Moon") as Node2D
	_check(moon != null, "в небе нет холодной луны вместо солнца")
	if moon != null:
		var color: Color = moon.call("get_moon_color")
		_check(color.b > color.r, "луна не холодная: %s" % color)
		_check(color.b >= color.g, "у луны должен доминировать синий: %s" % color)
		_check(color.r < 0.9, "луна выглядит как тёплый солнечный диск: %s" % color)

	await _unload_level(level)


func _test_the_moon_is_visible_only_inside_the_vision_cone() -> void:
	var level := await _load_level()
	var moon := level.get_node_or_null("Backdrop/MoonLayer/Moon")
	var overlay := level.get_node_or_null("VisionMask/Overlay") as ColorRect
	var mask_layer := level.get_node_or_null("VisionMask") as CanvasLayer
	var sky_layer := level.get_node_or_null("Sky") as CanvasLayer
	var backdrop_layer := level.get_node_or_null("Backdrop") as CanvasLayer

	_check(moon != null, "в небе нет луны")
	_check(mask_layer != null and sky_layer != null and backdrop_layer != null,
		"нет слоёв неба или маски зрения")
	if mask_layer != null and sky_layer != null and backdrop_layer != null:
		_check(mask_layer.layer > sky_layer.layer and mask_layer.layer > backdrop_layer.layer,
			"маска зрения не закрывает небо с луной")
	_check(overlay != null and overlay.visible, "маска зрения не включена")
	if overlay != null:
		var material := overlay.material as ShaderMaterial
		_check(material != null and is_equal_approx(float(material.get_shader_parameter("active")), 1.0),
			"маска зрения не ограничивает видимость конусом")

	await _unload_level(level)


func _test_the_moon_is_not_visible_from_the_depth_of_the_cave() -> void:
	var level := await _load_level()
	var player := _player(level)
	var moon := level.get_node_or_null("Backdrop/MoonLayer/Moon") as Node2D

	player.call("respawn", Vector2(1200.0, 825.0))
	await process_frame
	await process_frame
	_check(moon != null and not moon.visible, "луна видна из глубины пещеры")

	player.call("respawn", Vector2(120.0, 600.0))
	await process_frame
	await process_frame
	_check(moon != null and moon.visible, "луна пропала на поверхности")

	await _unload_level(level)


func _test_moonlight_is_weak_and_cold_and_does_not_light_the_cave_depth() -> void:
	var level := await _load_level()
	var player := _player(level)
	var light := level.get_node_or_null("World/MoonLight") as DirectionalLight2D

	_check(light != null, "в небе нет лунного света")
	if light != null:
		_check(light.color.b > light.color.r, "лунный свет не холодный: %s" % light.color)
		_check(light.energy <= 0.12, "лунный свет слишком яркий: %s" % light.energy)

		player.call("respawn", Vector2(1200.0, 825.0))
		await physics_frame
		await physics_frame
		_check(not light.visible, "лунный свет освещает глубину пещеры")

		player.call("respawn", Vector2(120.0, 600.0))
		await physics_frame
		await physics_frame
		_check(light.visible, "лунный свет пропал на поверхности")

	await _unload_level(level)


func _test_moonlight_does_not_make_visible_what_is_outside_the_vision_cone() -> void:
	var level := await _load_level()
	var overlay := level.get_node_or_null("VisionMask/Overlay") as ColorRect
	var mask_layer := level.get_node_or_null("VisionMask") as CanvasLayer
	var light := level.get_node_or_null("World/MoonLight")

	_check(light != null, "в небе нет лунного света")
	_check(mask_layer != null and mask_layer.layer > 0,
		"маска зрения не лежит поверх мира с лунным светом")
	_check(overlay != null and overlay.visible, "маска зрения не затемняет мир вне конуса")
	if overlay != null:
		var material := overlay.material as ShaderMaterial
		_check(material != null and is_equal_approx(float(material.get_shader_parameter("active")), 1.0),
			"маска зрения не активна, поэтому лунный свет виден вне конуса")

	await _unload_level(level)


func _walk_and_climb(level: Node, direction: float, jump_line: float, moving_right: bool) -> bool:
	var player := _player(level)
	var start := Vector2(850.0, 825.0) if moving_right else Vector2(1500.0, 825.0)
	player.call("respawn", start)

	_set_action("move_right", moving_right)
	_set_action("move_left", not moving_right)

	var jump_hold := 0
	for i in 2400:
		var near_exit := player.global_position.x > jump_line if moving_right else player.global_position.x < jump_line
		if player.is_on_floor() and near_exit and jump_hold == 0:
			jump_hold = 24

		_set_action("jump", jump_hold > 0)
		jump_hold = maxi(jump_hold - 1, 0)

		await physics_frame

		if not bool(player.call("is_alive")):
			return false
		var x := player.global_position.x
		var y := player.global_position.y
		if moving_right and x > 1640.0 and y < 650.0:
			return true
		if not moving_right and x < 760.0 and y < 650.0:
			return true

	return false


func _load_level() -> Node:
	var scene := load(LEVEL_SCENE) as PackedScene
	var level := scene.instantiate()
	root.add_child(level)
	await process_frame
	await physics_frame
	await process_frame

	var player := _player(level)
	player.set("mouse_aim", false)
	var vision := player.get_node_or_null("Vision") as Node2D
	if vision != null:
		player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)

	_release_actions()
	return level


func _unload_level(level: Node) -> void:
	_release_actions()
	level.queue_free()
	await process_frame
	await process_frame


func _player(level: Node) -> CharacterBody2D:
	return level.get_node("World/Player") as CharacterBody2D


func _first_drip(level: Node) -> Node2D:
	var drips := get_nodes_in_group("drips")
	if drips.is_empty():
		_fail("в пещере нет капели")
		return level.get_node("World/Drip1") as Node2D
	return drips[0] as Node2D


func _set_action(action: String, pressed: bool) -> void:
	if pressed:
		Input.action_press(action)
	else:
		Input.action_release(action)


func _release_actions() -> void:
	for action in ["move_left", "move_right", "jump"]:
		Input.action_release(action)


func _check(condition: bool, message: String) -> void:
	if not condition:
		_fail(message)


func _fail(message: String) -> void:
	_failures.append(message)
	push_error("[pit_cave] " + message)

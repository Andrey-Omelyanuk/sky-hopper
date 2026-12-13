extends SceneTree

## Поведение общего формата уровней, меню и редактора.
## Каждая функция названа по пункту истории.
##
## Запуск:
##   tools/godot/godot --headless --path . --script tests/level_editor_test.gd

const LevelDataScript = preload("res://scripts/level_data.gd")
const MENU_SCENE := "res://scenes/menu.tscn"
const EDITOR_SCENE := "res://scenes/level_editor.tscn"
const LEVEL1 := "res://levels/level1.json"
const TMP_LEVEL := "user://level_editor_test.json"

var _failures: Array[String] = []


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	_reset_game_state()
	await _test_the_menu_has_an_edit_button_next_to_every_level()
	await _test_play_starts_the_selected_level()
	await _test_edit_opens_the_editor_for_the_selected_level()
	await _test_all_versions_show_the_same_level_list()
	await _test_all_versions_load_the_level_from_the_shared_json()
	await _test_the_editor_shows_every_level_object()
	await _test_the_selected_object_moves_with_the_mouse()
	await _test_the_selected_platform_resizes_by_dragging()
	await _test_a_deleted_object_disappears_from_the_editor()
	await _test_a_new_palette_object_appears_at_the_click_point()
	await _test_the_player_spawn_moves()
	await _test_saving_writes_changes_to_the_shared_json()
	await _test_a_save_in_one_run_is_visible_on_the_next_run()
	await _test_unsaved_changes_do_not_reach_the_file()
	await _test_the_editor_can_play_the_level()
	await _test_the_editor_can_return_to_the_menu()
	await _test_saving_keeps_the_house_caves_and_drips_unchanged()
	await _test_the_shared_file_provides_the_underground_cave()
	await _test_the_shared_file_provides_falling_drips()
	await _test_the_shared_file_provides_drip_audio()
	await _test_the_shared_file_provides_the_moon()

	if _failures.is_empty():
		print("[level_editor] OK: меню, общий JSON и редактор работают")
		quit(0)
	else:
		print("[level_editor] FAILED (%d):" % _failures.size())
		for failure in _failures:
			print("  - " + failure)
		quit(1)


func _test_the_menu_has_an_edit_button_next_to_every_level() -> void:
	var menu := await _load_menu()
	var entries: Array = LevelDataScript.load_manifest()
	for index in entries.size():
		var play := menu.get_node_or_null("Center/Panel/Box/Level%d" % (index + 1)) as Button
		var edit := menu.get_node_or_null("Center/Panel/Box/Edit%d" % (index + 1)) as Button
		_check(play != null, "в меню нет кнопки Играть для уровня %d" % (index + 1))
		_check(edit != null, "в меню нет кнопки Редактировать для уровня %d" % (index + 1))
		if edit != null:
			_check(edit.text.contains("Редактировать"), "кнопка рядом с уровнем не называется Редактировать")
			_check(not edit.pressed.get_connections().is_empty(), "кнопка Редактировать не подключена")
	await _unload(menu)


func _test_play_starts_the_selected_level() -> void:
	var menu := await _load_menu()
	var scene: String = menu.call("play_level", 1, false)
	_check(scene == "res://scenes/level2.tscn", "Играть не запускает выбранный уровень: %s" % scene)
	var state := _state()
	_check(String(state.get("pending_level_file")).ends_with("level2.json"),
		"выбранный уровень не передан сцене игры")
	await _unload(menu)


func _test_edit_opens_the_editor_for_the_selected_level() -> void:
	var menu := await _load_menu()
	var scene: String = menu.call("edit_level", 1, false)
	_check(scene == EDITOR_SCENE, "Редактировать не открывает редактор: %s" % scene)
	var state := _state()
	_check(String(state.get("editor_level_file")).ends_with("level2.json"),
		"редактор не получил выбранный уровень")
	await _unload(menu)


func _test_all_versions_show_the_same_level_list() -> void:
	var entries: Array = LevelDataScript.load_manifest()
	_check(entries.size() == 2, "общий список должен содержать два уровня, найдено %d" % entries.size())
	if entries.size() == 2:
		_check(String(entries[0].get("file", "")) == "level1.json", "первый уровень списка не level1.json")
		_check(String(entries[1].get("file", "")) == "level2.json", "второй уровень списка не level2.json")
		_check(String(entries[0].get("scene", "")).ends_with("main.tscn"), "у level1 нет общей сцены")
		_check(String(entries[1].get("scene", "")).ends_with("level2.tscn"), "у level2 нет общей сцены")
	for entry in entries:
		_check(FileAccess.file_exists(LevelDataScript.level_path(entry)), "нет файла уровня " + LevelDataScript.level_path(entry))


func _test_all_versions_load_the_level_from_the_shared_json() -> void:
	var data = LevelDataScript.load_file(LEVEL1)
	_check(data != null, "общий JSON не загрузился")
	var level := await _load_level("res://scenes/main.tscn")
	var world := level.get_node("World")
	_check(world.get_node_or_null("House") != null, "дом не создан из общего JSON")
	_check(world.get_node_or_null("Cave") != null, "пещера не создана из общего JSON")
	_check(world.get_node_or_null("Goal") != null, "финиш не создан из общего JSON")
	var goal := world.get_node_or_null("Goal") as Node2D
	var json_goal := _entity_named(data.entities, "Goal")
	_check(goal != null and json_goal.size() > 0, "в JSON нет Goal")
	if goal != null and json_goal.size() > 0:
		_check(goal.position.distance_to(LevelDataScript.entity_pos(json_goal)) < 1.0,
			"финиш в сцене не совпадает с JSON")
	var ground := world.get_node_or_null("Ground1") as Node2D
	var json_ground := _entity_named(data.entities, "Ground1")
	_check(ground != null and ground.position.distance_to(LevelDataScript.entity_pos(json_ground)) < 1.0,
		"платформа в сцене не совпадает с JSON")
	await _unload(level)


func _test_the_editor_shows_every_level_object() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var data = LevelDataScript.load_file(TMP_LEVEL)
	_check(editor.call("get_entities").size() == data.entities.size(),
		"редактор показывает не все объекты: %d из %d" % [editor.call("get_entities").size(), data.entities.size()])
	await _unload(editor)


func _test_the_selected_object_moves_with_the_mouse() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var start := Vector2(380.0, 664.0)
	var index: int = editor.call("select_at", start)
	_check(index >= 0, "объект под мышью не выбран")
	editor.call("begin_drag", start)
	editor.call("drag_to", start + Vector2(45.0, 20.0))
	editor.call("end_drag")
	var entity: Dictionary = editor.call("get_selected_entity")
	_check(LevelDataScript.entity_pos(entity).distance_to(start + Vector2(45.0, 20.0)) < 1.0,
		"выбранный объект не переместился мышью")
	await _unload(editor)


func _test_the_selected_platform_resizes_by_dragging() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var center := Vector2(380.0, 664.0)
	editor.call("select_at", center)
	var before: Dictionary = editor.call("get_selected_entity")
	var old_size := LevelDataScript.entity_size(before)
	var handle := center + old_size * 0.5
	editor.call("begin_drag", handle)
	editor.call("drag_to", handle + Vector2(50.0, 12.0))
	editor.call("end_drag")
	var after: Dictionary = editor.call("get_selected_entity")
	var new_size := LevelDataScript.entity_size(after)
	_check(new_size.x > old_size.x and new_size.y > old_size.y,
		"размер платформы не изменился перетаскиванием: %s -> %s" % [old_size, new_size])
	await _unload(editor)


func _test_a_deleted_object_disappears_from_the_editor() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var before: int = editor.call("get_entities").size()
	var coin_index: int = editor.call("select_at", Vector2(250.0, 605.0))
	_check(coin_index >= 0, "монета не выбрана для удаления")
	var removed: bool = editor.call("delete_selected")
	_check(removed, "объект не удалился")
	_check(editor.call("get_entities").size() == before - 1, "удалённый объект остался в редакторе")
	await _unload(editor)


func _test_a_new_palette_object_appears_at_the_click_point() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var before: int = editor.call("get_entities").size()
	var point := Vector2(100.0, 120.0)
	var index: int = editor.call("add_entity_at", "coin", point)
	_check(index >= 0, "объект из палитры не добавился")
	_check(editor.call("get_entities").size() == before + 1, "новый объект не появился")
	var entity: Dictionary = editor.call("get_selected_entity")
	_check(LevelDataScript.entity_pos(entity).distance_to(point) < 0.1, "новый объект появился не в точке клика")
	await _unload(editor)


func _test_the_player_spawn_moves() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var point := Vector2(640.0, 500.0)
	editor.call("move_spawn", point)
	_check((editor.call("get_spawn") as Vector2).distance_to(point) < 0.1, "точка старта не переместилась")
	await _unload(editor)


func _test_saving_writes_changes_to_the_shared_json() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var start := Vector2(380.0, 664.0)
	editor.call("select_at", start)
	editor.call("move_selected", start + Vector2(30.0, 0.0))
	_check(editor.call("save_level"), "сохранение не удалось")
	var reloaded = LevelDataScript.load_file(TMP_LEVEL)
	var ground := _entity_named(reloaded.entities, "Ground1")
	_check(LevelDataScript.entity_pos(ground).distance_to(start + Vector2(30.0, 0.0)) < 0.1,
		"сохранение не записало изменение в JSON")
	await _unload(editor)


func _test_a_save_in_one_run_is_visible_on_the_next_run() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	editor.call("move_spawn", Vector2(700.0, 520.0))
	_check(editor.call("save_level"), "сохранение не удалось")
	await _unload(editor)

	var second = LevelDataScript.load_file(TMP_LEVEL)
	_check(second.player_spawn.distance_to(Vector2(700.0, 520.0)) < 0.1,
		"следующий запуск не видит сохранённую точку старта")


func _test_unsaved_changes_do_not_reach_the_file() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var start := Vector2(380.0, 664.0)
	editor.call("select_at", start)
	editor.call("move_selected", start + Vector2(80.0, 0.0))
	# Не сохраняем.
	var from_file = LevelDataScript.load_file(TMP_LEVEL)
	var ground := _entity_named(from_file.entities, "Ground1")
	_check(LevelDataScript.entity_pos(ground).distance_to(start) < 0.1,
		"несохранённое изменение попало в файл")
	await _unload(editor)


func _test_the_editor_can_play_the_level() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var scene: String = editor.call("play_level", false)
	_check(scene == "res://scenes/main.tscn", "редактор запустил не ту сцену: %s" % scene)
	var state := _state()
	_check(String(state.get("pending_level_file")) == TMP_LEVEL, "редактор не передал уровень игре")
	await _unload(editor)


func _test_the_editor_can_return_to_the_menu() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var editor := await _load_editor(TMP_LEVEL)
	var scene: String = editor.call("back_to_menu", false)
	_check(scene == MENU_SCENE, "редактор вернул не в меню: %s" % scene)
	await _unload(editor)


func _test_saving_keeps_the_house_caves_and_drips_unchanged() -> void:
	_copy_level(LEVEL1, TMP_LEVEL)
	var before = LevelDataScript.load_file(TMP_LEVEL)
	var preserved_before := _preserved_json(before.entities)

	var editor := await _load_editor(TMP_LEVEL)
	var start := Vector2(380.0, 664.0)
	editor.call("select_at", start)
	editor.call("move_selected", start + Vector2(10.0, 0.0))
	_check(editor.call("save_level"), "сохранение не удалось")
	await _unload(editor)

	var after = LevelDataScript.load_file(TMP_LEVEL)
	var preserved_after := _preserved_json(after.entities)
	_check(preserved_before == preserved_after,
		"дом, пещеры или источники капели изменились при сохранении")


func _test_the_shared_file_provides_the_underground_cave() -> void:
	var data = LevelDataScript.load_file(LEVEL1)
	var tunnel := _entity_named(data.entities, "PitCave")
	_check(tunnel.size() > 0, "в общем JSON нет подземной пещеры")
	var level := await _load_level("res://scenes/main.tscn")
	var node := level.get_node_or_null("World/PitCave") as Node2D
	_check(node != null, "из общего JSON не создана подземная пещера")
	if node != null:
		_check(node.position.distance_to(LevelDataScript.entity_pos(tunnel)) < 1.0,
			"пещера создана не в точке из JSON")
	await _unload(level)


func _test_the_shared_file_provides_falling_drips() -> void:
	var data = LevelDataScript.load_file(LEVEL1)
	var level := await _load_level("res://scenes/main.tscn")
	var drips := get_nodes_in_group("drips")
	_check(drips.size() == 3, "из общего JSON создано не три капли: %d" % drips.size())
	for index in drips.size():
		var drip: Node2D = drips[index]
		var source := drip.global_position
		var json_drip := _entity_named(data.entities, "Drip%d" % (index + 1))
		_check(json_drip.size() > 0, "в JSON нет Drip%d" % (index + 1))
		if json_drip.size() > 0:
			_check(source.distance_to(LevelDataScript.entity_pos(json_drip)) < 1.0,
				"капля создана не в точке из JSON")
	await _unload(level)


func _test_the_shared_file_provides_drip_audio() -> void:
	var level := await _load_level("res://scenes/main.tscn")
	var drips := get_nodes_in_group("drips")
	_check(drips.size() > 0, "в пещере нет капели")
	if drips.size() > 0:
		var audio: AudioStreamPlayer = drips[0].call("get_audio_player")
		_check(audio != null and audio.stream is AudioStreamWAV, "у капли из JSON нет синтезированного звука")
	await _unload(level)


func _test_the_shared_file_provides_the_moon() -> void:
	var level := await _load_level("res://scenes/main.tscn")
	var moon := level.get_node_or_null("Backdrop/MoonLayer/Moon") as Node2D
	_check(moon != null, "из общего JSON не видна луна")
	if moon != null:
		var color: Color = moon.call("get_moon_color")
		_check(color.b > color.r, "луна из общего файла не холодная")
	await _unload(level)


func _load_menu() -> Node:
	_reset_game_state()
	var scene := load(MENU_SCENE) as PackedScene
	var menu := scene.instantiate()
	root.add_child(menu)
	await process_frame
	await process_frame
	return menu


func _load_editor(path: String) -> Node:
	_reset_game_state()
	var scene := load(EDITOR_SCENE) as PackedScene
	var editor := scene.instantiate()
	root.add_child(editor)
	await process_frame
	await process_frame
	editor.call("load_level", path)
	await process_frame
	return editor


func _load_level(path: String) -> Node:
	_reset_game_state()
	var scene := load(path) as PackedScene
	var level := scene.instantiate()
	root.add_child(level)
	await process_frame
	await physics_frame
	await process_frame
	return level


func _unload(node: Node) -> void:
	node.queue_free()
	await process_frame
	await process_frame


func _copy_level(source: String, destination: String) -> void:
	var text := FileAccess.get_file_as_string(source)
	var file := FileAccess.open(destination, FileAccess.WRITE)
	file.store_string(text)
	file.close()


func _entity_named(entities: Array, entity_name: String) -> Dictionary:
	for entity in entities:
		if entity is Dictionary and String(entity.get("name", "")) == entity_name:
			return entity
	return {}


func _preserved_json(entities: Array) -> String:
	var preserved: Array = []
	for entity in entities:
		if entity is Dictionary and LevelDataScript.is_preserved_kind(String(entity.get("kind", ""))):
			preserved.append(JSON.stringify(entity))
	return "\n".join(preserved)


func _reset_game_state() -> void:
	var state := _state()
	if state != null:
		state.call("reset")


func _state() -> Node:
	return root.get_node_or_null("GameState")


func _check(condition: bool, message: String) -> void:
	if not condition:
		_fail(message)


func _fail(message: String) -> void:
	_failures.append(message)
	push_error("[level_editor] " + message)

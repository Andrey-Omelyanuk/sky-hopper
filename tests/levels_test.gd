extends SceneTree

## Проверяет стартовое меню и второй уровень-пещеру.
##
## Запуск:
##   godot --headless --path . --script tests/levels_test.gd

var _failures: Array[String] = []


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	await _test_menu()
	await _test_level("res://scenes/main.tscn", 1)
	await _test_level("res://scenes/level2.tscn", 6)

	if _failures.is_empty():
		print("[levels] OK: меню выбора уровня и оба уровня загружаются")
		quit(0)
	else:
		print("[levels] FAILED (%d):" % _failures.size())
		for failure in _failures:
			print("  - " + failure)
		quit(1)


func _test_menu() -> void:
	if String(ProjectSettings.get_setting("application/run/main_scene")) != "res://scenes/menu.tscn":
		_fail("main scene должен быть меню выбора уровня")

	var scene := load("res://scenes/menu.tscn") as PackedScene
	if scene == null:
		_fail("menu.tscn не загрузился")
		return

	var menu := scene.instantiate()
	root.add_child(menu)
	await process_frame
	await process_frame

	var level1 := menu.get_node_or_null("Center/Panel/Box/Level1") as Button
	var level2 := menu.get_node_or_null("Center/Panel/Box/Level2") as Button
	if level1 == null or level2 == null:
		_fail("в меню нет кнопок выбора уровней")
	elif level1.pressed.get_connections().is_empty() or level2.pressed.get_connections().is_empty():
		_fail("кнопки уровней не подключены")
	elif not level1.text.contains("1") or not level2.text.contains("2"):
		_fail("кнопки меню не подписаны номерами уровней")

	menu.queue_free()
	await process_frame


func _test_level(path: String, expected_caves: int) -> void:
	var scene := load(path) as PackedScene
	if scene == null:
		_fail(path + " не загрузился")
		return

	var level := scene.instantiate()
	root.add_child(level)
	await process_frame
	await physics_frame
	await process_frame

	var player := level.get_node_or_null("World/Player")
	if player == null:
		_fail(path + ": нет World/Player")
	var goal := level.get_node_or_null("World/Goal")
	if goal == null:
		_fail(path + ": нет World/Goal")
	for hud_path in ["HUD/Root/Coins", "HUD/Root/Deaths", "HUD/WinPanel/Center/Panel/Box/Again"]:
		if level.get_node_or_null(hud_path) == null:
			_fail(path + ": нет " + hud_path)

	if get_nodes_in_group("coins").size() == 0:
		_fail(path + ": на уровне нет монет")

	var cave_count := 0
	for child in level.get_node("World").get_children():
		if child.scene_file_path == "res://scenes/cave.tscn":
			cave_count += 1
	if cave_count != expected_caves:
		_fail("%s: ожидалось пещерных секций %d, найдено %d" % [path, expected_caves, cave_count])

	if path.ends_with("level2.tscn"):
		for outdoor in ["Sky", "Backdrop", "House"]:
			if level.get_node_or_null(outdoor) != null:
				_fail("level2.tscn не должен содержать наружную часть: " + outdoor)
		if level.get_node_or_null("CaveBackdrop") == null:
			_fail("level2.tscn: нет фона пещеры")

	level.queue_free()
	await process_frame


func _fail(message: String) -> void:
	_failures.append(message)
	push_error("[levels] " + message)

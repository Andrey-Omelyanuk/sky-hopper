extends Control

## Стартовое меню. Список уровней читается из общего `levels/index.json`,
## поэтому Godot- и Rust-версия показывают одни и те же уровни.

const LevelData = preload("res://scripts/level_data.gd")

const EDITOR_SCENE := "res://scenes/level_editor.tscn"
const MENU_SCENE := "res://scenes/menu.tscn"

var _entries: Array = []

@onready var box: VBoxContainer = $Center/Panel/Box
@onready var title: Label = $Center/Panel/Box/Title
@onready var subtitle: Label = $Center/Panel/Box/Subtitle
@onready var hint: Label = $Center/Panel/Box/Hint


func _ready() -> void:
	_entries = LevelData.load_manifest()
	hint.text = "1 / 2 — быстрый выбор     Enter — играть     Редактировать — открыть редактор"
	_build_level_rows()

	var first := box.get_node_or_null("Level1") as Button
	if first != null:
		first.grab_focus()


func _build_level_rows() -> void:
	var play_template := box.get_node_or_null("Level1") as Button
	var play_styles := {}
	if play_template != null:
		for style_name in ["normal", "hover", "pressed", "focus"]:
			play_styles[style_name] = play_template.get_theme_stylebox(style_name)

	for child in box.get_children():
		if child == title or child == subtitle or child == hint:
			continue
		box.remove_child(child)
		child.queue_free()

	var insert_at := subtitle.get_index() + 1
	for index in _entries.size():
		var entry: Dictionary = _entries[index]
		var number := index + 1

		var play := Button.new()
		play.name = "Level%d" % number
		play.text = String(entry.get("title", "Уровень %d" % number))
		play.custom_minimum_size = Vector2(480.0, 64.0)
		play.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		play.add_theme_font_size_override("font_size", 24)
		play.add_theme_color_override("font_color", Color(0.051, 0.09, 0.125, 1.0))
		play.add_theme_color_override("font_hover_color", Color(0.051, 0.09, 0.125, 1.0))
		play.add_theme_color_override("font_pressed_color", Color(0.949, 0.976, 1.0, 1.0))
		for style_name in play_styles:
			if play_styles[style_name] != null:
				play.add_theme_stylebox_override(style_name, play_styles[style_name])
		play.pressed.connect(_start_level.bind(index))
		box.add_child(play)
		box.move_child(play, insert_at)
		insert_at += 1

		var edit := Button.new()
		edit.name = "Edit%d" % number
		edit.text = "Редактировать"
		edit.custom_minimum_size = Vector2(480.0, 44.0)
		edit.add_theme_font_size_override("font_size", 18)
		edit.add_theme_stylebox_override("normal", _flat_style(Color(0.13, 0.2, 0.29, 1.0)))
		edit.add_theme_stylebox_override("hover", _flat_style(Color(0.18, 0.27, 0.38, 1.0)))
		edit.add_theme_stylebox_override("pressed", _flat_style(Color(0.09, 0.14, 0.22, 1.0)))
		edit.pressed.connect(_edit_level.bind(index))
		box.add_child(edit)
		box.move_child(edit, insert_at)
		insert_at += 1

		var info := Label.new()
		info.name = "Level%dInfo" % number
		info.text = String(entry.get("subtitle", ""))
		info.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		info.add_theme_color_override("font_color", Color(0.741, 0.851, 0.949, 0.8))
		info.add_theme_font_size_override("font_size", 16)
		box.add_child(info)
		box.move_child(info, insert_at)
		insert_at += 1

		var spacer := Control.new()
		spacer.name = "Spacer%d" % number
		spacer.custom_minimum_size = Vector2(0.0, 10.0)
		spacer.mouse_filter = Control.MOUSE_FILTER_IGNORE
		box.add_child(spacer)
		box.move_child(spacer, insert_at)
		insert_at += 1

	box.move_child(hint, box.get_child_count() - 1)


func _flat_style(color: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = color
	style.corner_radius_top_left = 14
	style.corner_radius_top_right = 14
	style.corner_radius_bottom_left = 14
	style.corner_radius_bottom_right = 14
	style.content_margin_left = 18.0
	style.content_margin_right = 18.0
	style.content_margin_top = 14.0
	style.content_margin_bottom = 14.0
	return style


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("weapon_slot_1"):
		play_level(0)
		get_viewport().set_input_as_handled()
	elif event.is_action_pressed("weapon_slot_2"):
		play_level(1)
		get_viewport().set_input_as_handled()


func get_level_entries() -> Array:
	return _entries.duplicate(true)


func get_play_scene(index: int) -> String:
	if index < 0 or index >= _entries.size():
		return ""
	var entry: Dictionary = _entries[index]
	return String(entry.get("scene", LevelData.scene_for_level(LevelData.level_path(entry))))


func get_edit_scene(_index: int) -> String:
	return EDITOR_SCENE


## Запускает выбранный уровень. `change_scene = false` удобно для тестов.
func play_level(index: int, change_scene := true) -> String:
	if index < 0 or index >= _entries.size():
		return ""
	var entry: Dictionary = _entries[index]
	var path: String = LevelData.level_path(entry)
	var scene: String = String(entry.get("scene", LevelData.scene_for_level(path)))
	var state := get_node_or_null("/root/GameState")
	if state != null:
		state.set("pending_level_file", path)
	if change_scene:
		get_tree().change_scene_to_file(scene)
	return scene


## Открывает редактор выбранного уровня. `change_scene = false` — для тестов.
func edit_level(index: int, change_scene := true) -> String:
	if index < 0 or index >= _entries.size():
		return ""
	var entry: Dictionary = _entries[index]
	var state := get_node_or_null("/root/GameState")
	if state != null:
		state.set("editor_level_file", LevelData.level_path(entry))
	if change_scene:
		get_tree().change_scene_to_file(EDITOR_SCENE)
	return EDITOR_SCENE


func _start_level(index: int) -> void:
	play_level(index)


func _edit_level(index: int) -> void:
	edit_level(index)

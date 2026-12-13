extends Node2D

## Редактор общего JSON-уровня. Показывает все объекты, даёт двигать и
## удалять их, менять размер платформ, ставить новые объекты из палитры,
## двигать точку старта и сохранять всё в тот же файл, который читает
## Rust-версия.

signal changed

const LevelData = preload("res://scripts/level_data.gd")

const MENU_SCENE := "res://scenes/menu.tscn"

const BG_COLOR := Color(0.035, 0.045, 0.06, 1.0)
const GRID_COLOR := Color(0.12, 0.16, 0.22, 0.55)
const PLATFORM_COLOR := Color(0.2, 0.255, 0.361, 1.0)
const PLATFORM_TOP := Color(0.482, 0.847, 0.561, 1.0)
const ROCK_COLOR := Color(0.169, 0.149, 0.133, 1.0)
const ROCK_TOP := Color(0.302, 0.263, 0.227, 1.0)
const HOUSE_COLOR := Color(0.35, 0.25, 0.19, 0.85)
const CAVE_COLOR := Color(0.17, 0.15, 0.13, 0.85)
const COIN_COLOR := Color(1.0, 0.792, 0.322, 1.0)
const SPIKE_COLOR := Color(1.0, 0.365, 0.451, 1.0)
const GOAL_COLOR := Color(1.0, 0.459, 0.4, 1.0)
const SPIDER_COLOR := Color(0.5, 0.36, 0.55, 1.0)
const DRIP_COLOR := Color(0.55, 0.8, 1.0, 0.85)
const PRESERVED_COLOR := Color(0.55, 0.6, 0.65, 0.9)
const SELECT_COLOR := Color(1.0, 0.85, 0.35, 1.0)
const SPAWN_COLOR := Color(0.35, 0.95, 1.0, 1.0)

const PALETTE_KINDS := ["platform", "coin", "spike", "goal"]
const PALETTE_LABELS := {
	"platform": "Платформа",
	"coin": "Монета",
	"spike": "Шипы",
	"goal": "Финиш",
}

var level: LevelData
var current_level_path := ""
var selected_index := -1
var selected_spawn := false
var palette_kind := ""

var _drag_mode := ""
var _drag_offset := Vector2.ZERO
var _resize_start_size := Vector2.ZERO
var _resize_start_handle := Vector2.ZERO

var _camera: Camera2D
var _title_label: Label
var _status_label: Label
var _palette_buttons := {}


func _ready() -> void:
	var initial_path := _initial_level_path()
	if not load_level(initial_path):
		load_level("res://levels/level1.json")
	_build_ui()


func _initial_level_path() -> String:
	var state := get_node_or_null("/root/GameState")
	if state != null:
		var stored := String(state.get("editor_level_file"))
		if not stored.is_empty():
			return stored
	return "res://levels/level1.json"


func load_level(path: String) -> bool:
	var loaded := LevelData.load_file(path)
	if loaded == null:
		return false
	level = loaded
	current_level_path = path
	selected_index = -1
	selected_spawn = false
	_drag_mode = ""
	_setup_camera()
	_update_title()
	queue_redraw()
	return true


func _setup_camera() -> void:
	if _camera != null and is_instance_valid(_camera):
		_camera.queue_free()

	var bounds := level.world.get("bounds", {}) as Dictionary
	var min_point := LevelData.point_value(bounds.get("min", {}), Vector2(-100.0, -300.0))
	var max_point := LevelData.point_value(bounds.get("max", {}), Vector2(3900.0, 900.0))
	var span := max_point - min_point

	_camera = Camera2D.new()
	_camera.name = "Camera2D"
	add_child(_camera)
	_camera.position = (min_point + max_point) * 0.5
	var zoom_x := 1280.0 / maxf(span.x, 1.0)
	var zoom_y := 720.0 / maxf(span.y, 1.0)
	var zoom := clampf(minf(zoom_x, zoom_y) * 0.9, 0.1, 2.0)
	_camera.zoom = Vector2(zoom, zoom)
	_camera.limit_left = int(min_point.x) - 200
	_camera.limit_top = int(min_point.y) - 200
	_camera.limit_right = int(max_point.x) + 200
	_camera.limit_bottom = int(max_point.y) + 200
	_camera.make_current()


func _build_ui() -> void:
	var layer := CanvasLayer.new()
	layer.name = "UI"
	add_child(layer)

	var root := Control.new()
	root.name = "Root"
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	layer.add_child(root)

	var bar := HBoxContainer.new()
	bar.name = "Bar"
	bar.position = Vector2(16.0, 12.0)
	bar.add_theme_constant_override("separation", 8)
	root.add_child(bar)

	_title_label = Label.new()
	_title_label.name = "Title"
	_title_label.custom_minimum_size = Vector2(520.0, 36.0)
	bar.add_child(_title_label)

	var save_button := Button.new()
	save_button.name = "Save"
	save_button.text = "Сохранить"
	save_button.pressed.connect(_on_save_pressed)
	bar.add_child(save_button)

	var play_button := Button.new()
	play_button.name = "Play"
	play_button.text = "Играть"
	play_button.pressed.connect(_on_play_pressed)
	bar.add_child(play_button)

	var menu_button := Button.new()
	menu_button.name = "Menu"
	menu_button.text = "В меню"
	menu_button.pressed.connect(_on_menu_pressed)
	bar.add_child(menu_button)

	var palette := VBoxContainer.new()
	palette.name = "Palette"
	palette.position = Vector2(16.0, 70.0)
	palette.add_theme_constant_override("separation", 6)
	root.add_child(palette)

	for kind in PALETTE_KINDS:
		var button := Button.new()
		button.name = String(kind).capitalize().replace(" ", "")
		button.text = String(PALETTE_LABELS[kind])
		button.toggle_mode = true
		button.pressed.connect(_select_palette.bind(kind))
		palette.add_child(button)
		_palette_buttons[kind] = button

	_status_label = Label.new()
	_status_label.name = "Status"
	_status_label.position = Vector2(16.0, 690.0)
	_status_label.add_theme_color_override("font_color", Color(0.85, 0.92, 1.0, 0.9))
	root.add_child(_status_label)

	_update_title()
	_set_status("ЛКМ — выбрать/двигать, ПКМ — удалить, S — сохранить")


func _update_title() -> void:
	if _title_label == null:
		return
	if level == null:
		_title_label.text = "Редактор: нет уровня"
	else:
		_title_label.text = "Редактор: %s" % level.name


func _set_status(text: String) -> void:
	if _status_label != null:
		_status_label.text = text


func _select_palette(kind: String) -> void:
	palette_kind = kind
	for key in _palette_buttons:
		var button: Button = _palette_buttons[key]
		button.button_pressed = key == kind
	_set_status("Палитра: %s — клик по пустому месту поставит объект" % PALETTE_LABELS.get(kind, kind))


func _on_save_pressed() -> void:
	save_level()


func _on_play_pressed() -> void:
	play_level()


func _on_menu_pressed() -> void:
	back_to_menu()


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_LEFT:
			if event.pressed:
				begin_drag(get_global_mouse_position())
			else:
				end_drag()
			get_viewport().set_input_as_handled()
		elif event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
			delete_selected()
			get_viewport().set_input_as_handled()
		return

	if event is InputEventMouseMotion:
		if not _drag_mode.is_empty():
			drag_to(get_global_mouse_position())
		return

	if event is InputEventKey and event.pressed and not event.echo:
		match event.keycode:
			KEY_DELETE, KEY_BACKSPACE:
				delete_selected()
			KEY_S:
				save_level()
			KEY_P, KEY_ENTER, KEY_KP_ENTER:
				play_level()
			KEY_ESCAPE:
				back_to_menu()
			KEY_1:
				_select_palette("platform")
			KEY_2:
				_select_palette("coin")
			KEY_3:
				_select_palette("spike")
			KEY_4:
				_select_palette("goal")


## Начинает перетаскивание точки старта, выбранной платформы или объекта.
func begin_drag(world_point: Vector2) -> void:
	if level == null:
		return
	if world_point.distance_to(level.player_spawn) <= 24.0:
		selected_spawn = true
		selected_index = -1
		_drag_mode = "spawn"
		queue_redraw()
		return

	if selected_index >= 0 and selected_index < level.entities.size():
		var selected: Dictionary = level.entities[selected_index]
		var kind := String(selected.get("kind", ""))
		if ["platform", "wall", "kill_zone"].has(kind):
			var handle := LevelData.entity_pos(selected) + LevelData.entity_size(selected) * 0.5
			if world_point.distance_to(handle) <= 22.0:
				_drag_mode = "resize"
				_resize_start_size = LevelData.entity_size(selected)
				_resize_start_handle = handle
				return

	var index := level.entity_at(world_point)
	if index >= 0:
		selected_index = index
		selected_spawn = false
		var entity: Dictionary = level.entities[index]
		if LevelData.is_editable_kind(String(entity.get("kind", ""))):
			_drag_mode = "move"
			_drag_offset = LevelData.entity_pos(entity) - world_point
		else:
			_drag_mode = ""
			_set_status("Этот объект нельзя редактировать")
		queue_redraw()
		return

	if not palette_kind.is_empty():
		var added := add_entity_at(palette_kind, world_point)
		if added >= 0:
			_drag_mode = "move"
			_drag_offset = Vector2.ZERO
		return

	selected_index = -1
	selected_spawn = false
	_drag_mode = ""
	queue_redraw()


func drag_to(world_point: Vector2) -> void:
	if level == null:
		return
	match _drag_mode:
		"spawn":
			move_spawn(world_point)
		"move":
			move_selected(world_point + _drag_offset)
		"resize":
			var delta := world_point - _resize_start_handle
			resize_selected(_resize_start_size + delta * 2.0)
		_:
			return
	queue_redraw()


func end_drag() -> void:
	_drag_mode = ""


func select_at(world_point: Vector2) -> int:
	if level == null:
		return -1
	selected_index = level.entity_at(world_point)
	selected_spawn = false
	queue_redraw()
	return selected_index


func move_selected(world_point: Vector2) -> bool:
	if level == null:
		return false
	var moved := level.set_entity_position(selected_index, world_point)
	if moved:
		changed.emit()
		queue_redraw()
	return moved


func resize_selected(new_size: Vector2) -> bool:
	if level == null:
		return false
	var resized := level.set_entity_size(selected_index, new_size)
	if resized:
		changed.emit()
		queue_redraw()
	return resized


func delete_selected() -> bool:
	if level == null:
		return false
	var removed := level.remove_entity(selected_index)
	if removed:
		selected_index = -1
		changed.emit()
		queue_redraw()
		_set_status("Объект удалён")
	return removed


func add_entity_at(kind: String, world_point: Vector2) -> int:
	if level == null:
		return -1
	var index := level.add_entity(kind, world_point)
	if index >= 0:
		selected_index = index
		selected_spawn = false
		_set_status("Добавлен: %s" % PALETTE_LABELS.get(kind, kind))
		changed.emit()
		queue_redraw()
	return index


func move_spawn(world_point: Vector2) -> void:
	if level == null:
		return
	level.move_spawn(world_point)
	changed.emit()
	queue_redraw()


func save_level(path := "") -> bool:
	if level == null:
		return false
	var target := path if not path.is_empty() else current_level_path
	var saved := level.save(target)
	if saved:
		current_level_path = target
		_set_status("Сохранено: %s" % target)
		changed.emit()
	return saved


## Запускает уровень. По умолчанию меняет сцену; тесты передают false.
func play_level(change_scene := true) -> String:
	var scene := LevelData.scene_for_level(current_level_path)
	var state := get_node_or_null("/root/GameState")
	if state != null:
		state.set("pending_level_file", current_level_path)
		state.set("editor_level_file", current_level_path)
	if change_scene:
		get_tree().change_scene_to_file(scene)
	return scene


## Возвращает в меню. По умолчанию меняет сцену; тесты передают false.
func back_to_menu(change_scene := true) -> String:
	var state := get_node_or_null("/root/GameState")
	if state != null:
		state.set("editor_level_file", current_level_path)
	if change_scene:
		get_tree().change_scene_to_file(MENU_SCENE)
	return MENU_SCENE


func get_entities() -> Array:
	return level.entities if level != null else []


func get_spawn() -> Vector2:
	return level.player_spawn if level != null else Vector2.ZERO


func get_selected_index() -> int:
	return selected_index


func get_selected_entity() -> Dictionary:
	if level == null or selected_index < 0 or selected_index >= level.entities.size():
		return {}
	return level.entities[selected_index]


func get_current_level_path() -> String:
	return current_level_path


func _draw() -> void:
	if level == null:
		return

	var bounds := level.world.get("bounds", {}) as Dictionary
	var min_point := LevelData.point_value(bounds.get("min", {}), Vector2(-100.0, -300.0))
	var max_point := LevelData.point_value(bounds.get("max", {}), Vector2(3900.0, 900.0))
	draw_rect(Rect2(min_point, max_point - min_point), BG_COLOR)

	var grid_step := 100.0
	var x := floorf(min_point.x / grid_step) * grid_step
	while x <= max_point.x:
		draw_line(Vector2(x, min_point.y), Vector2(x, max_point.y), GRID_COLOR, 1.0)
		x += grid_step
	var y := floorf(min_point.y / grid_step) * grid_step
	while y <= max_point.y:
		draw_line(Vector2(min_point.x, y), Vector2(max_point.x, y), GRID_COLOR, 1.0)
		y += grid_step

	for entity in level.entities:
		if entity is Dictionary:
			_draw_entity(entity)

	_draw_spawn()

	if selected_index >= 0 and selected_index < level.entities.size():
		var selected: Dictionary = level.entities[selected_index]
		var rect := LevelData.entity_rect(selected).grow(5.0)
		draw_rect(rect, SELECT_COLOR, false, 3.0)
		if ["platform", "wall", "kill_zone"].has(String(selected.get("kind", ""))):
			var handle := LevelData.entity_pos(selected) + LevelData.entity_size(selected) * 0.5
			draw_circle(handle, 9.0, SELECT_COLOR)


func _draw_entity(entity: Dictionary) -> void:
	var kind := String(entity.get("kind", ""))
	var rect := LevelData.entity_rect(entity)
	var center := LevelData.entity_pos(entity)

	match kind:
		"platform":
			draw_rect(rect, ROCK_COLOR if rect.position.y > 600.0 else PLATFORM_COLOR)
			var top_height := minf(5.0, rect.size.y)
			draw_rect(Rect2(rect.position, Vector2(rect.size.x, top_height)), ROCK_TOP if rect.position.y > 600.0 else PLATFORM_TOP)
		"wall":
			draw_rect(rect, Color(0.12, 0.13, 0.16, 1.0))
		"kill_zone":
			draw_rect(rect, Color(1.0, 0.2, 0.25, 0.08))
			draw_rect(rect, Color(1.0, 0.2, 0.25, 0.7), false, 2.0)
		"house":
			draw_rect(rect, HOUSE_COLOR)
			draw_rect(rect, PRESERVED_COLOR, false, 2.0)
			draw_colored_polygon(PackedVector2Array([
				rect.position + Vector2(-10.0, 0.0),
				Vector2(center.x, rect.position.y - 60.0),
				Vector2(rect.end.x + 10.0, rect.position.y),
			]), Color(0.3, 0.2, 0.24, 0.9))
		"cave":
			draw_rect(rect, CAVE_COLOR)
			draw_rect(rect, PRESERVED_COLOR, false, 2.0)
		"cave_tunnel":
			draw_rect(rect, Color(0.075, 0.068, 0.064, 1.0))
			draw_rect(rect, PRESERVED_COLOR, false, 2.0)
		"coin":
			draw_circle(center, 9.0, COIN_COLOR)
			draw_circle(center, 4.0, Color(1.0, 0.941, 0.722, 1.0))
		"spike":
			var step := 16.0
			for i in 3:
				var x0 := center.x - 24.0 + step * float(i)
				draw_colored_polygon(PackedVector2Array([
					Vector2(x0, center.y + 8.0),
					Vector2(x0 + step * 0.5, center.y - 10.0),
					Vector2(x0 + step, center.y + 8.0),
				]), SPIKE_COLOR)
		"goal":
			draw_line(center + Vector2(0.0, -112.0), center, Color(0.9, 0.94, 1.0, 1.0), 3.0)
			draw_colored_polygon(PackedVector2Array([
				center + Vector2(2.0, -110.0),
				center + Vector2(60.0, -94.0),
				center + Vector2(2.0, -78.0),
			]), GOAL_COLOR)
		"spider":
			draw_circle(center, 11.0, SPIDER_COLOR)
			draw_circle(center + Vector2(-4.0, 5.0), 2.0, Color(1.0, 0.365, 0.451, 1.0))
			draw_circle(center + Vector2(4.0, 5.0), 2.0, Color(1.0, 0.365, 0.451, 1.0))
		"drip":
			var landing := center + Vector2(0.0, float(entity.get("fall", 150.0)))
			draw_line(center, landing, DRIP_COLOR, 1.0)
			draw_circle(center + (landing - center) * 0.5, 3.0, DRIP_COLOR)
		_:
			draw_rect(rect, Color(0.7, 0.7, 0.7, 0.5))


func _draw_spawn() -> void:
	if level == null:
		return
	var point := level.player_spawn
	draw_circle(point, 13.0, Color(SPAWN_COLOR.r, SPAWN_COLOR.g, SPAWN_COLOR.b, 0.25))
	draw_arc(point, 13.0, 0.0, TAU, 24, SPAWN_COLOR, 2.0)
	draw_colored_polygon(PackedVector2Array([
		point + Vector2(0.0, -16.0),
		point + Vector2(7.0, -5.0),
		point + Vector2(-7.0, -5.0),
	]), SPAWN_COLOR)

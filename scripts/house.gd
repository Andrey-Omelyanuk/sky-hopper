@tool
extends Node2D

## Дом, в который можно войти: проёмы открыты слева и справа.
## Внутри нарисованы задняя стена с деревянной обшивкой, окно,
## картина, коврик и тёплый фонарь. Коллайдеры и свет создаются
## по экспортируемым размерам, поэтому дом легко двигать и масштабировать.

@export var width := 560.0:
	set(value):
		width = maxf(value, 240.0)
		_rebuild()

@export var height := 260.0:
	set(value):
		height = maxf(value, 170.0)
		_rebuild()

@export var wall_thickness := 24.0:
	set(value):
		wall_thickness = clampf(value, 10.0, 60.0)
		_rebuild()

@export var door_height := 150.0:
	set(value):
		door_height = maxf(value, 90.0)
		_rebuild()

const WALL_COLOR := Color("#5a4030")
const WALL_DARK := Color("#432e22")
const WALL_LIGHT := Color("#6d503c")
const BACK_COLOR := Color("#3a2a21")
const BACK_LINE := Color(0.22, 0.15, 0.11, 0.8)
const TRIM_COLOR := Color("#8a6447")
const ROOF_COLOR := Color("#412a2f")
const ROOF_LIGHT := Color("#573840")

var _lantern: PointLight2D


func _ready() -> void:
	add_to_group("fog_memory")
	_rebuild()


## Снимок дома для памяти персонажа. Дом непроходим, поэтому запомненный
## силуэт стен и крыши остаётся серым даже вне поля зрения.
func get_memory_snapshot() -> Dictionary:
	if not is_inside_tree():
		return {}

	var t := wall_thickness
	var door := minf(door_height, height - 40.0)
	var top := -height
	var inner_left := -width * 0.5 + t
	var inner_right := width * 0.5 - t

	var shapes: Array = [
		{"type": "rect", "rect": _memory_rect(Rect2(-width * 0.5, top, t, height - door))},
		{"type": "rect", "rect": _memory_rect(Rect2(width * 0.5 - t, top, t, height - door))},
		{"type": "rect", "rect": _memory_rect(Rect2(-width * 0.5 - t, top - t, width + t * 2.0, t))},
		{"type": "rect", "rect": _memory_rect(Rect2(inner_left, top, inner_right - inner_left, height))},
		{"type": "rect", "rect": _memory_rect(Rect2(-width * 0.5 - t, 0.0, width + t * 2.0, 8.0))},
	]

	var half := width * 0.5 + t + 16.0
	var roof_base := top - t
	var peak := roof_base - 74.0
	shapes.append({
		"type": "polygon",
		"points": PackedVector2Array([
			_memory_point(Vector2(-half, roof_base)),
			_memory_point(Vector2(0.0, peak)),
			_memory_point(Vector2(half, roof_base)),
		]),
	})

	var samples := PackedVector2Array([
		_memory_point(Vector2(inner_left, -height * 0.5)),
		_memory_point(Vector2(inner_right, -height * 0.5)),
		_memory_point(Vector2(0.0, -height * 0.5)),
		_memory_point(Vector2(-width * 0.5 - t * 0.5, -height * 0.5)),
		_memory_point(Vector2(width * 0.5 + t * 0.5, -height * 0.5)),
		_memory_point(Vector2(0.0, top - t)),
	])

	return {
		"anchor": _memory_point(Vector2(0.0, -height * 0.5)),
		"samples": samples,
		"shapes": shapes,
		"blocking": true,
		"unique": true,
		"permanent": true,
		"kind": &"house",
	}


func _memory_point(local: Vector2) -> Vector2:
	return global_transform * local


func _memory_rect(local_rect: Rect2) -> Rect2:
	var result := Rect2(_memory_point(local_rect.position), Vector2.ZERO)
	result = result.expand(_memory_point(local_rect.end))
	result = result.expand(_memory_point(Vector2(local_rect.position.x, local_rect.end.y)))
	result = result.expand(_memory_point(Vector2(local_rect.end.x, local_rect.position.y)))
	return result


func _rebuild() -> void:
	if not is_inside_tree():
		return

	_build_solid()
	_build_lantern()
	queue_redraw()


func _build_solid() -> void:
	var old := get_node_or_null("Solid")
	if old != null:
		old.free()

	var solid := StaticBody2D.new()
	solid.name = "Solid"
	solid.collision_layer = 1
	solid.collision_mask = 0
	add_child(solid)

	var t := wall_thickness
	var door := minf(door_height, height - 40.0)
	var wall_height := height - door
	var wall_center_y := -(height + door) * 0.5

	# Стены над проёмами и потолок. Пол — это земля уровня.
	_add_box(solid, Vector2(-width * 0.5 + t * 0.5, wall_center_y), Vector2(t, wall_height))
	_add_box(solid, Vector2(width * 0.5 - t * 0.5, wall_center_y), Vector2(t, wall_height))
	_add_box(solid, Vector2(0.0, -height - t * 0.5), Vector2(width + t * 2.0, t))


func _add_box(parent: Node2D, center: Vector2, box_size: Vector2) -> void:
	var rect := RectangleShape2D.new()
	rect.size = box_size

	var shape := CollisionShape2D.new()
	shape.shape = rect
	shape.position = center
	parent.add_child(shape)

	var occluder := LightOccluder2D.new()
	var polygon := OccluderPolygon2D.new()
	var inner := Vector2(maxf(box_size.x * 0.5 - 3.0, 1.0), maxf(box_size.y * 0.5 - 3.0, 1.0))
	polygon.polygon = PackedVector2Array([
		Vector2(-inner.x, -inner.y),
		Vector2(inner.x, -inner.y),
		Vector2(inner.x, inner.y),
		Vector2(-inner.x, inner.y),
	])
	occluder.occluder = polygon
	occluder.occluder_light_mask = 1
	occluder.position = center
	parent.add_child(occluder)


func _build_lantern() -> void:
	if _lantern != null and is_instance_valid(_lantern):
		_lantern.free()
	_lantern = null

	var light := PointLight2D.new()
	light.name = "LanternLight"
	light.texture = preload("res://resources/light_radial.tres")
	light.color = Color(1.0, 0.74, 0.42)
	light.energy = 0.9
	light.texture_scale = 2.0
	light.position = Vector2(0.0, -height + 70.0)
	light.shadow_enabled = true
	light.shadow_filter = 1
	light.shadow_filter_smooth = 2.0
	add_child(light)
	_lantern = light


func _draw() -> void:
	var t := wall_thickness
	var door := minf(door_height, height - 40.0)
	var inner_left := -width * 0.5 + t
	var inner_right := width * 0.5 - t
	var top := -height

	# Задняя стена комнаты.
	draw_rect(Rect2(inner_left, top, inner_right - inner_left, height), BACK_COLOR)

	# Пол-фундамент: перекрывает травяную кромку земли внутри дома.
	draw_rect(Rect2(-width * 0.5 - t, 0.0, width + t * 2.0, 8.0), WALL_DARK)
	draw_rect(Rect2(inner_left, -1.0, inner_right - inner_left, 3.0), BACK_COLOR.darkened(0.1))

	# Горизонтальные доски обшивки.
	var y := top + 24.0
	while y < -2.0:
		draw_line(Vector2(inner_left, y), Vector2(inner_right, y), BACK_LINE, 2.0)
		y += 26.0

	# Вертикальные стойки каркаса.
	var stud := inner_left + 84.0
	while stud < inner_right - 8.0:
		draw_line(Vector2(stud, top), Vector2(stud, -6.0), Color(0.2, 0.14, 0.1, 0.55), 3.0)
		stud += 96.0

	# Плинтус.
	draw_rect(Rect2(inner_left, -16.0, inner_right - inner_left, 16.0), BACK_COLOR.darkened(0.25))

	_draw_window(Vector2(width * 0.22, top + 74.0))
	_draw_picture(Vector2(-width * 0.24, top + 70.0))

	# Дорожка на полу.
	draw_rect(Rect2(-96.0, -8.0, 192.0, 8.0), Color("#7a3b3b"))
	draw_rect(Rect2(-80.0, -10.0, 160.0, 4.0), Color("#8f4949"))

	# Наружные стены и потолок.
	draw_rect(Rect2(-width * 0.5, top, t, height - door), WALL_COLOR)
	draw_rect(Rect2(width * 0.5 - t, top, t, height - door), WALL_COLOR)
	draw_rect(Rect2(-width * 0.5 - t, top - t, width + t * 2.0, t), WALL_COLOR)

	# Светлые кромки.
	draw_rect(Rect2(inner_left - 2.0, top, 2.0, height - door), WALL_LIGHT)
	draw_rect(Rect2(inner_right, top, 2.0, height - door), WALL_LIGHT)
	draw_rect(Rect2(-width * 0.5 - t, top - 2.0, width + t * 2.0, 2.0), WALL_LIGHT)

	# Наличники и косяки проёмов.
	draw_rect(Rect2(-width * 0.5, -door - 10.0, t, 10.0), TRIM_COLOR)
	draw_rect(Rect2(width * 0.5 - t, -door - 10.0, t, 10.0), TRIM_COLOR)
	draw_rect(Rect2(inner_left - 4.0, -door, 4.0, door), TRIM_COLOR)
	draw_rect(Rect2(inner_right, -door, 4.0, door), TRIM_COLOR)

	_draw_roof(top - t, t)
	_draw_lantern()


func _draw_window(center: Vector2) -> void:
	var frame := Rect2(center.x - 42.0, center.y - 38.0, 84.0, 76.0)
	draw_rect(frame.grow(4.0), TRIM_COLOR)
	draw_rect(frame, Color("#101b30"))
	draw_rect(Rect2(frame.position + Vector2(4.0, 4.0), frame.size - Vector2(8.0, 8.0)), Color("#1b2c4a"))

	var stars := [
		Vector2(-24.0, -18.0),
		Vector2(12.0, -24.0),
		Vector2(28.0, -6.0),
		Vector2(-8.0, 8.0),
		Vector2(20.0, 20.0),
	]
	for offset in stars:
		draw_circle(center + offset, 1.8, Color(0.9, 0.95, 1.0, 0.8))

	draw_line(Vector2(center.x, frame.position.y), Vector2(center.x, frame.end.y), TRIM_COLOR, 4.0)
	draw_line(Vector2(frame.position.x, center.y), Vector2(frame.end.x, center.y), TRIM_COLOR, 4.0)


func _draw_picture(center: Vector2) -> void:
	var frame := Rect2(center.x - 26.0, center.y - 20.0, 52.0, 40.0)
	draw_rect(frame.grow(4.0), TRIM_COLOR)
	draw_rect(frame, Color("#2b3b3f"))
	draw_colored_polygon(PackedVector2Array([
		Vector2(frame.position.x + 3.0, frame.end.y - 3.0),
		Vector2(center.x - 6.0, center.y - 8.0),
		Vector2(frame.end.x - 3.0, frame.end.y - 3.0),
	]), Color("#3f5f57"))
	draw_circle(Vector2(center.x + 10.0, center.y - 5.0), 5.0, Color("#d7a35b"))


func _draw_roof(base_y: float, t: float) -> void:
	var half := width * 0.5 + t + 16.0
	var peak := base_y - 74.0

	draw_colored_polygon(PackedVector2Array([
		Vector2(-half, base_y),
		Vector2(0.0, peak),
		Vector2(half, base_y),
	]), ROOF_COLOR)

	# Скаты и конёк.
	draw_line(Vector2(-half, base_y), Vector2(0.0, peak), ROOF_LIGHT, 3.0, true)
	draw_line(Vector2(half, base_y), Vector2(0.0, peak), ROOF_LIGHT, 3.0, true)
	draw_rect(Rect2(-half, base_y - 3.0, half * 2.0, 7.0), WALL_DARK)

	# Труба.
	draw_rect(Rect2(width * 0.26, peak + 14.0, 34.0, 60.0), WALL_DARK)
	draw_rect(Rect2(width * 0.26 - 4.0, peak + 10.0, 42.0, 10.0), WALL_COLOR)


func _draw_lantern() -> void:
	var p := Vector2(0.0, -height + 70.0)

	draw_line(Vector2(0.0, -height), p + Vector2(0.0, -14.0), Color(0.35, 0.3, 0.25), 2.0)
	draw_rect(Rect2(p.x - 8.0, p.y - 12.0, 16.0, 22.0), Color("#2a211b"))
	draw_rect(Rect2(p.x - 6.0, p.y - 10.0, 12.0, 16.0), Color(1.0, 0.78, 0.42, 0.9))
	draw_colored_polygon(PackedVector2Array([
		Vector2(p.x - 10.0, p.y - 12.0),
		Vector2(p.x, p.y - 18.0),
		Vector2(p.x + 10.0, p.y - 12.0),
	]), Color("#3a2d24"))

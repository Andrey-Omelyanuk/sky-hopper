@tool
extends Node2D

## Пещера-туннель: войти можно с обеих сторон.
## Задняя стена — скальная порода со слоями, сталактитами и
## светящимися кристаллами. Коллайдеры и свет строятся по размерам.

@export var width := 380.0:
	set(value):
		width = maxf(value, 240.0)
		_rebuild()

@export var height := 220.0:
	set(value):
		height = maxf(value, 150.0)
		_rebuild()

@export var wall_thickness := 30.0:
	set(value):
		wall_thickness = clampf(value, 12.0, 70.0)
		_rebuild()

@export var entrance_height := 160.0:
	set(value):
		entrance_height = maxf(value, 90.0)
		_rebuild()

@export var crystal_color := Color("#7fe8ff")

const ROCK_COLOR := Color("#2b2723")
const ROCK_DARK := Color("#1c1917")
const ROCK_LIGHT := Color("#3b3630")
const BACK_COLOR := Color("#171413")
const BACK_LINE := Color(0.13, 0.11, 0.1, 0.9)

var _crystal_light: PointLight2D


func _ready() -> void:
	add_to_group("fog_memory")
	_rebuild()


## Снимок пещеры для памяти персонажа: скалы непроходимы, поэтому их
## запомненный силуэт остаётся серым даже вне поля зрения.
func get_memory_snapshot() -> Dictionary:
	if not is_inside_tree():
		return {}

	var t := wall_thickness
	var entrance := minf(entrance_height, height - 50.0)
	var top := -height
	var inner_left := -width * 0.5 + t
	var inner_right := width * 0.5 - t

	var shapes: Array = [
		{"type": "rect", "rect": _memory_rect(Rect2(-width * 0.5, top, t, height - entrance))},
		{"type": "rect", "rect": _memory_rect(Rect2(width * 0.5 - t, top, t, height - entrance))},
		{"type": "rect", "rect": _memory_rect(Rect2(-width * 0.5, top - t, width, t))},
		{"type": "rect", "rect": _memory_rect(Rect2(inner_left, top, inner_right - inner_left, height))},
		{"type": "rect", "rect": _memory_rect(Rect2(-width * 0.5, 0.0, width, 8.0))},
	]

	var dome := PackedVector2Array()
	var dome_left := -width * 0.5 - 30.0
	var dome_right := width * 0.5 + 30.0
	dome.append(_memory_point(Vector2(dome_left, top + 2.0)))
	var steps := 18
	for i in steps + 1:
		var ratio := float(i) / float(steps)
		var x := lerpf(dome_left, dome_right, ratio)
		var hump := sin(ratio * PI) * 52.0
		var wobble := sin(float(i) * 2.3) * 6.0
		dome.append(_memory_point(Vector2(x, top - 4.0 - hump + wobble)))
	dome.append(_memory_point(Vector2(dome_right, top + 2.0)))
	shapes.append({"type": "polygon", "points": dome})

	var samples := PackedVector2Array([
		_memory_point(Vector2(inner_left, -height * 0.5)),
		_memory_point(Vector2(inner_right, -height * 0.5)),
		_memory_point(Vector2(0.0, -height * 0.5)),
		_memory_point(Vector2(-width * 0.5 + t * 0.5, -height * 0.5)),
		_memory_point(Vector2(width * 0.5 - t * 0.5, -height * 0.5)),
		_memory_point(Vector2(0.0, top - t)),
	])

	return {
		"anchor": _memory_point(Vector2(0.0, -height * 0.5)),
		"samples": samples,
		"shapes": shapes,
		"blocking": true,
		"unique": true,
		"permanent": true,
		"kind": &"cave",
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
	_build_crystal_light()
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
	var entrance := minf(entrance_height, height - 50.0)
	var wall_height := height - entrance
	var wall_center_y := -(height + entrance) * 0.5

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


func _build_crystal_light() -> void:
	if _crystal_light != null and is_instance_valid(_crystal_light):
		_crystal_light.free()
	_crystal_light = null

	var light := PointLight2D.new()
	light.name = "CrystalLight"
	light.texture = preload("res://resources/light_radial.tres")
	light.color = crystal_color
	light.energy = 0.55
	light.texture_scale = 0.9
	light.position = Vector2(width * 0.18, -20.0)
	light.shadow_enabled = false
	add_child(light)
	_crystal_light = light


func _draw() -> void:
	var t := wall_thickness
	var entrance := minf(entrance_height, height - 50.0)
	var inner_left := -width * 0.5 + t
	var inner_right := width * 0.5 - t
	var top := -height

	# Задняя стена пещеры.
	draw_rect(Rect2(inner_left, top, inner_right - inner_left, height), BACK_COLOR)

	# Каменный пол: перекрывает травяную кромку земли внутри пещеры.
	draw_rect(Rect2(-width * 0.5, 0.0, width, 8.0), ROCK_DARK)
	draw_rect(Rect2(inner_left, -1.0, inner_right - inner_left, 3.0), ROCK_COLOR.darkened(0.15))

	# Волнистые слои породы.
	var strata_y := top + 24.0
	while strata_y < -2.0:
		var points := PackedVector2Array()
		var x := inner_left
		while x <= inner_right + 0.1:
			points.append(Vector2(x, strata_y + sin(x * 0.05 + strata_y * 0.7) * 3.5))
			x += 18.0
		draw_polyline(points, BACK_LINE, 2.0, true)
		strata_y += 26.0

	# Скальные стены над проёмами и потолок.
	draw_rect(Rect2(-width * 0.5, top, t, height - entrance), ROCK_COLOR)
	draw_rect(Rect2(width * 0.5 - t, top, t, height - entrance), ROCK_COLOR)
	draw_rect(Rect2(-width * 0.5, top - t, width, t), ROCK_COLOR)

	_draw_dome(top)
	_draw_edges(inner_left, inner_right, entrance)
	_draw_stalactites(inner_left, inner_right, top)
	_draw_crystals(Vector2(width * 0.18, 0.0))

	# Светлые кромки у входа.
	draw_rect(Rect2(inner_left - 2.0, top, 2.0, height - entrance), ROCK_LIGHT)
	draw_rect(Rect2(inner_right, top, 2.0, height - entrance), ROCK_LIGHT)


func _draw_dome(top: float) -> void:
	var left := -width * 0.5 - 30.0
	var right := width * 0.5 + 30.0
	var dome := PackedVector2Array()
	dome.append(Vector2(left, top + 2.0))

	var steps := 18
	for i in steps + 1:
		var ratio := float(i) / float(steps)
		var x := lerpf(left, right, ratio)
		var hump := sin(ratio * PI) * 52.0
		var wobble := sin(float(i) * 2.3) * 6.0
		dome.append(Vector2(x, top - 4.0 - hump + wobble))

	dome.append(Vector2(right, top + 2.0))
	draw_colored_polygon(dome, ROCK_COLOR.darkened(0.08))

	# Пара трещин на куполе.
	draw_line(Vector2(-width * 0.16, top - 36.0), Vector2(-width * 0.05, top - 12.0), ROCK_DARK, 2.0, true)
	draw_line(Vector2(width * 0.2, top - 40.0), Vector2(width * 0.1, top - 16.0), ROCK_DARK, 2.0, true)


func _draw_edges(inner_left: float, inner_right: float, entrance: float) -> void:
	# Неровные зубцы по краям проёмов.
	var left_x := inner_left
	var right_x := inner_right
	for i in 4:
		var y := -entrance + 14.0 + float(i) * 24.0
		draw_colored_polygon(PackedVector2Array([
			Vector2(left_x, y),
			Vector2(left_x - 9.0, y + 12.0),
			Vector2(left_x, y + 24.0),
		]), ROCK_DARK)
		draw_colored_polygon(PackedVector2Array([
			Vector2(right_x, y),
			Vector2(right_x + 9.0, y + 12.0),
			Vector2(right_x, y + 24.0),
		]), ROCK_DARK)

	# Тёмный свод у входа.
	draw_line(Vector2(inner_left, -entrance), Vector2(inner_right, -entrance), ROCK_DARK, 4.0)


func _draw_stalactites(inner_left: float, inner_right: float, top: float) -> void:
	var span := inner_right - inner_left - 60.0
	for i in 7:
		var x := inner_left + 30.0 + span * float(i) / 6.0
		var length := 14.0 + fmod(float(i) * 11.0, 26.0)
		draw_colored_polygon(PackedVector2Array([
			Vector2(x - 7.0, top + 2.0),
			Vector2(x, top + length),
			Vector2(x + 7.0, top + 2.0),
		]), ROCK_LIGHT.darkened(0.3))

	# Сталагмиты у стен.
	for i in 2:
		var x := inner_left + 22.0 + float(i) * 26.0
		draw_colored_polygon(PackedVector2Array([
			Vector2(x - 8.0, 0.0),
			Vector2(x, -22.0 - float(i) * 8.0),
			Vector2(x + 8.0, 0.0),
		]), ROCK_LIGHT.darkened(0.2))


func _draw_crystals(origin: Vector2) -> void:
	draw_circle(origin - Vector2(0.0, 14.0), 34.0, Color(crystal_color.r, crystal_color.g, crystal_color.b, 0.16))

	draw_colored_polygon(PackedVector2Array([
		Vector2(origin.x - 12.0, origin.y),
		Vector2(origin.x - 5.0, origin.y - 26.0),
		Vector2(origin.x, origin.y),
	]), crystal_color.darkened(0.15))
	draw_colored_polygon(PackedVector2Array([
		Vector2(origin.x - 2.0, origin.y),
		Vector2(origin.x + 7.0, origin.y - 36.0),
		Vector2(origin.x + 13.0, origin.y),
	]), crystal_color)
	draw_colored_polygon(PackedVector2Array([
		Vector2(origin.x + 10.0, origin.y),
		Vector2(origin.x + 16.0, origin.y - 20.0),
		Vector2(origin.x + 21.0, origin.y),
	]), crystal_color.darkened(0.25))

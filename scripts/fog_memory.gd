extends Node2D

## Память персонажа (туман войны).
##
## Маска видимости (`scripts/vision_mask.gd`) прячет всё вне конуса зрения.
## Этот слой помнит то, что герой уже видел, и рисует поверх тьмы бледные
## серые силуэты. Непроходимые объекты (`blocking`) остаются в памяти навсегда,
## остальные хранят последнее увиденное состояние. Память стирается, когда
## герой снова смотрит на запомненное место и не находит там объект.
##
## Силуэты обрезаются накопительной маской видимости: большой объект
## запоминается только в тех местах, где герой действительно его видел.
## Накопленная маска хранится в текстуре и не сбрасывается, когда герой
## отворачивается, поэтому открытые части уровня остаются в памяти.
##
## Объект попадает в память, если он лежит в группе `fog_memory` и умеет
## отдавать снимок через `get_memory_snapshot()`. Формат снимка:
##   anchor    Vector2            — точка, по которой проверяется видимость
##   samples   PackedVector2Array — точки для проверки видимости (обычно контур)
##   shapes    Array[Dictionary]  — примитивы силуэта в мировых координатах
##   blocking  bool               — непроходимый объект (стены, платформы)
##   unique    bool               — различимый объект (по умолчанию true)
##   permanent bool               — не стирать память (по умолчанию = blocking)
##   kind      StringName         — вид для неразличимых объектов
##   enabled   bool               — false, если объект уже исчез (монета собрана)
##
## Различимые (`unique`) объекты при перемещении переносят свою память на новое
## место: если герой увидел персонажа в другом месте, на старом его точно нет.
## Неразличимые (`unique = false`) объекты оставляют старую память на месте:
## увидев «какого-то врага» в новом месте, герой не может утверждать, что это
## тот же самый. Такая память стирается только когда герой посмотрит на старое
## место и никого там не обнаружит.
##
## Форматы примитивов:
##   {"type": "rect", "rect": Rect2}
##   {"type": "polygon", "points": PackedVector2Array}
##   {"type": "circle", "center": Vector2, "radius": float}
##   {"type": "line", "from": Vector2, "to": Vector2, "width": float}
##   {"type": "segments", "points": PackedVector2Array}

const GROUP := "fog_memory"
const WORLD_LAYER := 1
## Лучи памяти такие же длинные, как у маски видимости.
const MAX_RANGE := 4096.0
## Небольшой запас вокруг экрана, чтобы не терять объекты на самой кромке.
const SCREEN_MARGIN := 48.0
## Два неразличимых объекта ближе этого расстояния считаются одним силуэтом.
const ANONYMOUS_SLOT_DISTANCE := 48.0
## Размер клетки накопительной маски видимости в мировых пикселях.
const SEEN_CELL_SIZE := 4.0
## Запас вокруг запоминаемых объектов для накопительной маски.
const SEEN_MARGIN := 128.0
## Ограничение размера текстуры маски по каждой стороне.
const SEEN_MAX_TEXTURE := 2048
## Сколько клеток одного объекта проверять за кадр при открытии его силуэта.
const REVEAL_BUDGET := 1500
## Сколько клеток seen-сетки проверять за одно обновление памяти. Сетка
## накопительная, поэтому бюджет не мешает ей со временем покрыть весь конус,
## зато стоимость одного обновления остаётся предсказуемой.
const SEEN_SCAN_BUDGET := 6000
## Снимки этих видов не меняются во время игры: строим их один раз и кэшируем.
const STATIC_KINDS := [&"platform", &"house", &"cave", &"spike", &"goal"]

@export var blocking_fill := Color(0.58, 0.64, 0.74, 0.15)
@export var blocking_edge := Color(0.7, 0.76, 0.86, 0.22)
@export var object_fill := Color(0.7, 0.75, 0.82, 0.13)
@export var object_edge := Color(0.8, 0.85, 0.92, 0.2)
## Как часто пересчитывать туман войны. Полный скан seen-сетки дорогой;
## 10 Гц достаточно, чтобы силуэты появлялись без заметной задержки.
@export var update_rate_hz := 10.0


class MemoryEntry:
	var source_id := 0
	var anchor := Vector2.ZERO
	var shapes: Array = []
	var blocking := false
	var unique := true
	var permanent := false
	var kind := &""
	var visible := false


var _entries: Array[MemoryEntry] = []
var _player: Node2D
var _vision: Node2D
var _mask: Node
var _query := PhysicsRayQueryParameters2D.new()

var _origin := Vector2.ZERO
var _facing := 0.0
var _half_angle := 0.6283185
var _edge_softness := 0.45
var _self_radius := 0.0
## Кэш тригонометрии взгляда: пересчитывается раз в физический тик, а не
## на каждую клетку seen-сетки.
var _cos_facing := 1.0
var _sin_facing := 0.0
var _tan_half_angle := 0.0
var _update_accum := 0.0
var _scan_cursor := 0

var _seen_image: Image
var _seen_texture: ImageTexture
var _seen_rect := Rect2()
var _seen_cell := SEEN_CELL_SIZE
var _seen_size := Vector2i.ZERO
var _seen_cells := PackedByteArray()
var _seen_dirty := false
var _screen_world_rect := Rect2()

var _reveal_query := PhysicsRayQueryParameters2D.new()
var _reveal_cursors: Dictionary = {}

@onready var _material: ShaderMaterial = material as ShaderMaterial


func _ready() -> void:
	_query.collision_mask = WORLD_LAYER
	_query.collide_with_areas = false
	_query.collide_with_bodies = true
	_query.hit_from_inside = true

	_reveal_query.collision_mask = WORLD_LAYER
	_reveal_query.collide_with_areas = false
	_reveal_query.collide_with_bodies = true
	_reveal_query.hit_from_inside = true

	_resolve_mask()
	_update_accum = 1.0 / maxf(update_rate_hz, 1.0)


## Обновляем форму «окна» памяти каждый кадр: силуэты рисуются целиком,
## а шейдер вырезает из них текущую видимую область.
func _process(_delta: float) -> void:
	if _material == null:
		return

	var canvas_transform := get_viewport().get_canvas_transform()
	_material.set_shader_parameter("player_screen", canvas_transform * _origin)
	_material.set_shader_parameter("pixels_per_unit", canvas_transform.get_scale().x)
	_material.set_shader_parameter("canvas_origin", canvas_transform.origin)
	_material.set_shader_parameter("canvas_scale", canvas_transform.get_scale())
	_material.set_shader_parameter("facing_angle", _facing)
	_material.set_shader_parameter("half_angle", _half_angle)
	_material.set_shader_parameter("edge_softness", _edge_softness)
	_material.set_shader_parameter("self_radius", _self_radius)

	var alive := _player != null and is_instance_valid(_player)
	if alive:
		alive = not _player.has_method("is_alive") or bool(_player.call("is_alive"))

	var cone_on := alive and _vision != null and is_instance_valid(_vision)
	_material.set_shader_parameter("active", 1.0 if cone_on else 0.0)
	_material.set_shader_parameter("show_self", 1.0 if alive else 0.0)

	_resolve_mask()
	if _mask != null and _mask.has_method("get_fov_distances"):
		_material.set_shader_parameter("fov_dist", _mask.call("get_fov_distances"))


func _physics_process(delta: float) -> void:
	_resolve_player()
	if _vision == null or not is_instance_valid(_vision):
		return

	_read_vision()

	if _player != null and _player.has_method("is_alive") and not bool(_player.call("is_alive")):
		# Мёртвый герой ничего не наблюдает, но память продолжает жить.
		queue_redraw()
		return

	# Тяжёлая часть (скан seen-сетки и обход объектов) не обязана идти на
	# каждом физическом тике: 10 Гц визуально незаметно, зато в разы дешевле.
	var interval := 1.0 / maxf(update_rate_hz, 1.0)
	_update_accum += delta
	if _update_accum < interval:
		return
	_update_accum = fmod(_update_accum, interval)

	_ensure_seen_grid()
	_reveal_visible_cells()
	_observe()
	_flush_seen_mask()
	_prune()
	queue_redraw()


## Состояние накопительной маски видимости. Используется тестами.
func get_seen_stats() -> Dictionary:
	var revealed := 0
	for cell in _seen_cells:
		if cell != 0:
			revealed += 1
	return {
		"cells": _seen_cells.size(),
		"revealed": revealed,
		"cell_size": _seen_cell,
		"rect": _seen_rect,
	}


## Список запомненных объектов. Используется тестами и отладкой.
func get_memory_entries() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	for entry in _entries:
		result.append({
			"source_id": entry.source_id,
			"anchor": entry.anchor,
			"shapes": entry.shapes.duplicate(true),
			"blocking": entry.blocking,
			"unique": entry.unique,
			"permanent": entry.permanent,
			"kind": entry.kind,
			"visible": entry.visible,
		})
	return result


func _resolve_player() -> void:
	if _player != null and is_instance_valid(_player):
		return

	_player = get_tree().get_first_node_in_group("player") as Node2D
	if _player != null:
		_vision = _player.get_node_or_null("Vision") as Node2D
	else:
		_vision = null


func _resolve_mask() -> void:
	if _mask != null and is_instance_valid(_mask):
		return
	_mask = get_node_or_null("../../VisionMask")


func _read_vision() -> void:
	_origin = _vision.global_position
	_facing = _vision.global_rotation
	if _vision.has_method("get_half_angle"):
		_half_angle = float(_vision.call("get_half_angle"))
	if _vision.has_method("get_edge_softness"):
		_edge_softness = float(_vision.call("get_edge_softness"))
	if _vision.has_method("get_self_radius"):
		_self_radius = float(_vision.call("get_self_radius"))
	_cos_facing = cos(_facing)
	_sin_facing = sin(_facing)
	_tan_half_angle = tan(_half_angle)


## Создаём накопительную маску один раз: её размер зависит от габаритов
## запоминаемых объектов уровня.
func _ensure_seen_grid() -> void:
	if _seen_texture != null and _seen_size.x > 0 and _seen_size.y > 0:
		return

	var bounds := _compute_seen_bounds()
	var cell := SEEN_CELL_SIZE
	while bounds.size.x / cell > float(SEEN_MAX_TEXTURE) or bounds.size.y / cell > float(SEEN_MAX_TEXTURE):
		cell *= 2.0

	var size := Vector2i(
		maxi(1, ceili(bounds.size.x / cell)),
		maxi(1, ceili(bounds.size.y / cell))
	)
	_seen_rect = bounds
	_seen_cell = cell
	_seen_size = size
	_seen_cells.resize(size.x * size.y)
	_seen_cells.fill(0)

	_seen_image = Image.create_empty(size.x, size.y, false, Image.FORMAT_RGBA8)
	_seen_image.fill(Color.BLACK)
	_seen_texture = ImageTexture.create_from_image(_seen_image)

	if _material != null:
		_material.set_shader_parameter("seen_mask", _seen_texture)
		_material.set_shader_parameter("mask_origin", bounds.position)
		_material.set_shader_parameter("mask_size", bounds.size)
		_material.set_shader_parameter("seen_ready", 1.0)


func _compute_seen_bounds() -> Rect2:
	var bounds := Rect2()
	var has_bounds := false

	for node in get_tree().get_nodes_in_group(GROUP):
		if not is_instance_valid(node) or not (node is Node2D):
			continue

		var obj := node as Node2D
		var snapshot := _snapshot(obj)
		if snapshot.is_empty() or not bool(snapshot.get("enabled", true)):
			continue

		var anchor: Vector2 = snapshot.get("anchor", obj.global_position)
		if has_bounds:
			bounds = bounds.expand(anchor)
		else:
			bounds = Rect2(anchor, Vector2.ZERO)
			has_bounds = true

		for shape in snapshot.get("shapes", []):
			var shape_rect := _shape_bounds(shape)
			if shape_rect.size.x <= 0.0 and shape_rect.size.y <= 0.0:
				continue
			if has_bounds:
				bounds = bounds.expand(shape_rect.position)
				bounds = bounds.expand(shape_rect.end)
			else:
				bounds = shape_rect
				has_bounds = true

	if not has_bounds:
		return Rect2(-500.0, -500.0, 5000.0, 1600.0)
	return bounds.grow(SEEN_MARGIN)


func _shape_bounds(shape: Dictionary) -> Rect2:
	match String(shape.get("type", "")):
		"rect":
			return shape.get("rect", Rect2())
		"polygon":
			return _points_bounds(shape.get("points", PackedVector2Array()))
		"circle":
			var center: Vector2 = shape.get("center", Vector2.ZERO)
			var radius: float = float(shape.get("radius", 0.0))
			return Rect2(center - Vector2(radius, radius), Vector2(radius * 2.0, radius * 2.0))
		"line":
			var from: Vector2 = shape.get("from", Vector2.ZERO)
			var to: Vector2 = shape.get("to", Vector2.ZERO)
			return Rect2(from, Vector2.ZERO).expand(to)
		"segments":
			return _points_bounds(shape.get("points", PackedVector2Array()))
	return Rect2()


func _points_bounds(points: PackedVector2Array) -> Rect2:
	if points.is_empty():
		return Rect2()
	var result := Rect2(points[0], Vector2.ZERO)
	for i in range(1, points.size()):
		result = result.expand(points[i])
	return result


## Отмечаем в накопительной маске клетки, которые сейчас действительно видны.
## Используются те же лучи, что и у маски видимости, поэтому сквозь стены
## и за экран ничего не открывается.
func _reveal_visible_cells() -> void:
	if _seen_texture == null or _seen_size.x <= 0 or _seen_size.y <= 0:
		return

	_resolve_mask()
	if _mask == null or not _mask.has_method("is_fov_ready") or not bool(_mask.call("is_fov_ready")):
		return
	if not _mask.has_method("get_fov_distances"):
		return

	var value: Variant = _mask.call("get_fov_distances")
	if not (value is PackedFloat32Array):
		return
	var fov: PackedFloat32Array = value
	if fov.is_empty():
		return

	var canvas_transform := get_viewport().get_canvas_transform()
	var inverse := canvas_transform.affine_inverse()
	var screen_size := get_viewport().get_visible_rect().size
	var screen_world := Rect2(inverse * Vector2.ZERO, Vector2.ZERO)
	screen_world = screen_world.expand(inverse * Vector2(screen_size.x, 0.0))
	screen_world = screen_world.expand(inverse * Vector2(0.0, screen_size.y))
	screen_world = screen_world.expand(inverse * screen_size)
	_screen_world_rect = screen_world

	# Сканируем только переднюю область конуса, а не весь экран: сзади
	# герой всё равно ничего не видит. Бюджет ограничивает стоимость одного
	# обновления, а курсор гарантирует, что за несколько обновлений область
	# будет просмотрена целиком.
	var scan_world := screen_world.intersection(_cone_aabb())
	if scan_world.size.x <= 0.0 or scan_world.size.y <= 0.0:
		return

	var start_x := maxi(0, int(floor((scan_world.position.x - _seen_rect.position.x) / _seen_cell)))
	var end_x := mini(_seen_size.x - 1, int(ceil((scan_world.end.x - _seen_rect.position.x) / _seen_cell)))
	var start_y := maxi(0, int(floor((scan_world.position.y - _seen_rect.position.y) / _seen_cell)))
	var end_y := mini(_seen_size.y - 1, int(ceil((scan_world.end.y - _seen_rect.position.y) / _seen_cell)))
	if start_x > end_x or start_y > end_y:
		return

	var width := end_x - start_x + 1
	var height := end_y - start_y + 1
	var total := width * height
	if total <= 0:
		return

	var budget := mini(SEEN_SCAN_BUDGET, total)
	var start := _scan_cursor % total
	for i in budget:
		var local := (start + i) % total
		var x := start_x + local % width
		var y := start_y + int(local / width)
		var index := y * _seen_size.x + x
		if _seen_cells[index] != 0:
			continue

		var point := _seen_rect.position + Vector2(
			(float(x) + 0.5) * _seen_cell,
			(float(y) + 0.5) * _seen_cell
		)
		if not _is_point_in_fov(point, fov):
			continue

		_mark_seen(index, x, y)

	_scan_cursor = (start + budget) % total


## AABB сектора зрения. Берём концы дуги и те оси, которые попадают в
## сектор, иначе верхняя/нижняя точка конуса может выпасть из прямоугольника.
func _cone_aabb() -> Rect2:
	var angles: Array[float] = [_facing - _half_angle, _facing + _half_angle]
	for cardinal in [0.0, PI * 0.5, PI, PI * 1.5]:
		if absf(angle_difference(_facing, cardinal)) <= _half_angle:
			angles.append(cardinal)

	var result := Rect2(_origin, Vector2.ZERO)
	for angle in angles:
		result = result.expand(_origin + Vector2(cos(angle), sin(angle)) * MAX_RANGE)
	return result


func _is_point_in_fov(point: Vector2, fov: PackedFloat32Array) -> bool:
	var offset := point - _origin
	var near := _self_radius + _seen_cell
	var distance_squared := offset.x * offset.x + offset.y * offset.y
	if distance_squared <= near * near:
		return true

	# Дешёвая проверка конуса без atan2/sqrt: вращаем смещение в систему
	# координат взгляда и сравниваем |y| с x * tan(half_angle). Для клеток
	# вне конуса (их большинство) это две умножения и сравнение.
	var local_x := offset.x * _cos_facing + offset.y * _sin_facing
	var local_y := -offset.x * _sin_facing + offset.y * _cos_facing
	if local_x <= 0.0 or absf(local_y) > local_x * _tan_half_angle:
		return false

	var distance := sqrt(distance_squared)
	var relative := atan2(local_y, local_x)
	var t := (relative + _half_angle) / (2.0 * _half_angle) * float(fov.size() - 1)
	t = clampf(t, 0.0, float(fov.size() - 1))
	var i0 := int(floor(t))
	var i1 := mini(i0 + 1, fov.size() - 1)
	var wall := lerpf(fov[i0], fov[i1], t - float(i0))

	# Небольшой запас на размер клетки: поверхность, в которую упёрся луч,
	# тоже должна попасть в память.
	return distance <= wall + _seen_cell


func _mark_seen(index: int, x: int, y: int) -> void:
	_seen_cells[index] = 1
	_seen_image.set_pixel(x, y, Color.WHITE)
	_seen_dirty = true


func _flush_seen_mask() -> void:
	if _seen_dirty and _seen_texture != null:
		_seen_texture.update(_seen_image)
		_seen_dirty = false


## Открываем в памяти ту часть силуэта объекта, которая попала в конус.
## Собственные коллайдеры объекта не считаются препятствием: так платформа
## запоминается видимым куском, а не одной верхней гранью. Чужие стены
## по-прежнему перекрывают обзор.
func _reveal_object_cells(obj: Node2D, snapshot: Dictionary) -> void:
	if _seen_texture == null or _seen_size.x <= 0 or _seen_size.y <= 0:
		return
	if _screen_world_rect.size.x <= 0.0 or _screen_world_rect.size.y <= 0.0:
		return

	var shapes: Array = snapshot.get("shapes", [])
	if shapes.is_empty():
		return

	var bounds := Rect2()
	var has_bounds := false
	for shape in shapes:
		var shape_rect := _shape_bounds(shape)
		if shape_rect.size.x <= 0.0 and shape_rect.size.y <= 0.0:
			continue
		if has_bounds:
			bounds = bounds.expand(shape_rect.position)
			bounds = bounds.expand(shape_rect.end)
		else:
			bounds = shape_rect
			has_bounds = true

	if not has_bounds:
		return

	bounds = bounds.grow(_seen_cell * 0.5)
	var min_world := Vector2(
		maxf(bounds.position.x, _screen_world_rect.position.x),
		maxf(bounds.position.y, _screen_world_rect.position.y)
	)
	var max_world := Vector2(
		minf(bounds.end.x, _screen_world_rect.end.x),
		minf(bounds.end.y, _screen_world_rect.end.y)
	)
	if max_world.x <= min_world.x or max_world.y <= min_world.y:
		return

	var start_x := maxi(0, int(floor((min_world.x - _seen_rect.position.x) / _seen_cell)))
	var end_x := mini(_seen_size.x - 1, int(ceil((max_world.x - _seen_rect.position.x) / _seen_cell)))
	var start_y := maxi(0, int(floor((min_world.y - _seen_rect.position.y) / _seen_cell)))
	var end_y := mini(_seen_size.y - 1, int(ceil((max_world.y - _seen_rect.position.y) / _seen_cell)))
	if start_x > end_x or start_y > end_y:
		return

	var width := end_x - start_x + 1
	var height := end_y - start_y + 1
	var total := width * height
	if total <= 0:
		return

	var source_id := obj.get_instance_id()
	var cursor := int(_reveal_cursors.get(source_id, 0))
	var exclude := _collision_rids(obj)
	var budget := mini(REVEAL_BUDGET, total)

	for _i in budget:
		var local := cursor % total
		cursor += 1

		var x := start_x + (local % width)
		var y := start_y + int(local / width)
		var index := y * _seen_size.x + x
		if _seen_cells[index] != 0:
			continue

		var point := _seen_rect.position + Vector2(
			(float(x) + 0.5) * _seen_cell,
			(float(y) + 0.5) * _seen_cell
		)
		if not _point_in_shapes(point, shapes):
			continue
		if not _point_in_cone(point):
			continue
		if not _is_point_lit(point, exclude):
			continue

		_mark_seen(index, x, y)

	_reveal_cursors[source_id] = cursor


func _point_in_shapes(point: Vector2, shapes: Array) -> bool:
	var pad := _seen_cell * 0.5
	for shape in shapes:
		match String(shape.get("type", "")):
			"rect":
				var rect: Rect2 = shape.get("rect", Rect2())
				if rect.grow(pad).has_point(point):
					return true
			"polygon":
				var points: PackedVector2Array = shape.get("points", PackedVector2Array())
				if points.size() >= 3 and Geometry2D.is_point_in_polygon(point, points):
					return true
			"circle":
				var center: Vector2 = shape.get("center", Vector2.ZERO)
				var radius: float = float(shape.get("radius", 0.0))
				if point.distance_to(center) <= radius + pad:
					return true
			"line":
				var from: Vector2 = shape.get("from", Vector2.ZERO)
				var to: Vector2 = shape.get("to", Vector2.ZERO)
				var line_width: float = float(shape.get("width", 1.0))
				if Geometry2D.get_closest_point_to_segment(point, from, to).distance_to(point) <= maxf(line_width * 0.5, pad):
					return true
			"segments":
				var segments: PackedVector2Array = shape.get("points", PackedVector2Array())
				for i in range(0, segments.size() - 1, 2):
					if Geometry2D.get_closest_point_to_segment(point, segments[i], segments[i + 1]).distance_to(point) <= pad:
						return true
	return false


func _point_in_cone(point: Vector2) -> bool:
	var offset := point - _origin
	if offset.length() <= _self_radius + _seen_cell:
		return true
	return absf(angle_difference(_facing, offset.angle())) <= _half_angle


func _is_point_lit(point: Vector2, exclude: Array[RID]) -> bool:
	if _player == null or not is_instance_valid(_player):
		return false

	_reveal_query.from = _origin
	_reveal_query.to = point
	_reveal_query.exclude = exclude
	var hit := _player.get_world_2d().direct_space_state.intersect_ray(_reveal_query)
	if hit.is_empty():
		return true

	var hit_position: Vector2 = hit["position"]
	return hit_position.distance_to(point) <= _seen_cell * 0.75


func _collision_rids(source: Node) -> Array[RID]:
	var rids: Array[RID] = []
	_collect_collision_rids(source, rids)
	return rids


func _collect_collision_rids(node: Node, rids: Array[RID]) -> void:
	if node is CollisionObject2D:
		rids.append((node as CollisionObject2D).get_rid())
	for child in node.get_children():
		_collect_collision_rids(child, rids)


func _observe() -> void:
	for entry in _entries:
		entry.visible = false

	for node in get_tree().get_nodes_in_group(GROUP):
		if not is_instance_valid(node) or not (node is Node2D):
			continue

		var obj := node as Node2D
		var snapshot := _snapshot(obj)
		if snapshot.is_empty() or not bool(snapshot.get("enabled", true)):
			continue
		if not _is_snapshot_visible(snapshot, obj):
			continue

		_remember(obj, snapshot)
		_reveal_object_cells(obj, snapshot)


func _snapshot(obj: Node2D) -> Dictionary:
	# Статические силуэты (платформы, дом, пещера, шипы, финиш) не меняются,
	# поэтому строим снимок один раз и храним на самом узле. Динамические
	# объекты (монеты, пауки) по-прежнему пересобираются каждый раз.
	var cached: Variant = null
	if obj.has_meta("_fog_static_snapshot"):
		cached = obj.get_meta("_fog_static_snapshot")
	if cached is Dictionary:
		return cached

	var snapshot := _build_snapshot(obj)
	if snapshot.get("kind", &"") in STATIC_KINDS:
		obj.set_meta("_fog_static_snapshot", snapshot)
	return snapshot


func _build_snapshot(obj: Node2D) -> Dictionary:
	if obj.has_method("get_memory_snapshot"):
		var value: Variant = obj.call("get_memory_snapshot")
		if value is Dictionary:
			return value
	return _fallback_snapshot(obj)


## Если объект не умеет описывать себя, строим силуэт по его коллайдерам.
func _fallback_snapshot(obj: Node2D) -> Dictionary:
	var shapes: Array = []
	if obj is CollisionObject2D:
		shapes = _collision_shapes(obj as CollisionObject2D)

	var anchor := obj.global_position
	if shapes.is_empty():
		shapes.append({"type": "circle", "center": anchor, "radius": 12.0})

	var blocking := obj is StaticBody2D
	return {
		"anchor": anchor,
		"samples": _samples_from_shapes(shapes, anchor),
		"shapes": shapes,
		"blocking": blocking,
		"unique": true,
		"permanent": blocking,
		"kind": &"object",
	}


func _collision_shapes(body: CollisionObject2D) -> Array:
	var shapes: Array = []
	for child in body.get_children():
		if not (child is CollisionShape2D):
			continue

		var shape_node := child as CollisionShape2D
		var shape := shape_node.shape
		if shape == null:
			continue

		var xf := shape_node.global_transform
		if shape is RectangleShape2D:
			var rect_shape := shape as RectangleShape2D
			var local_rect := Rect2(-rect_shape.size * 0.5, rect_shape.size)
			shapes.append({"type": "rect", "rect": _transformed_rect(xf, local_rect)})
		elif shape is CircleShape2D:
			shapes.append({
				"type": "circle",
				"center": xf * Vector2.ZERO,
				"radius": (shape as CircleShape2D).radius,
			})
		elif shape is ConvexPolygonShape2D:
			shapes.append({
				"type": "polygon",
				"points": _transformed_points(xf, (shape as ConvexPolygonShape2D).points),
			})
		elif shape is SegmentShape2D:
			var segment := shape as SegmentShape2D
			shapes.append({
				"type": "line",
				"from": xf * segment.a,
				"to": xf * segment.b,
				"width": 2.0,
			})
		elif shape is ConcavePolygonShape2D:
			shapes.append({
				"type": "segments",
				"points": _transformed_points(xf, (shape as ConcavePolygonShape2D).segments),
			})
	return shapes


func _samples_from_shapes(shapes: Array, anchor: Vector2) -> PackedVector2Array:
	var samples := PackedVector2Array([anchor])
	for shape in shapes:
		match String(shape.get("type", "")):
			"rect":
				var rect: Rect2 = shape.get("rect", Rect2())
				samples.append(rect.get_center())
				samples.append(rect.position)
				samples.append(rect.end)
			"circle":
				samples.append(shape.get("center", anchor))
			"polygon":
				var points: PackedVector2Array = shape.get("points", PackedVector2Array())
				for point in points:
					samples.append(point)
	return samples


func _is_snapshot_visible(snapshot: Dictionary, source: Node2D) -> bool:
	var anchor: Vector2 = snapshot.get("anchor", source.global_position)
	var samples: PackedVector2Array = snapshot.get("samples", PackedVector2Array())
	if samples.is_empty():
		samples = PackedVector2Array([anchor])
	return _any_point_visible(samples, source)


func _remember(obj: Node2D, snapshot: Dictionary) -> void:
	var anchor: Vector2 = snapshot.get("anchor", obj.global_position)
	var shapes: Array = snapshot.get("shapes", [])
	var blocking := bool(snapshot.get("blocking", obj is StaticBody2D))
	var unique := bool(snapshot.get("unique", true))
	var permanent := bool(snapshot.get("permanent", blocking))
	var kind: StringName = snapshot.get("kind", &"object")

	if unique or blocking:
		var entry := _find_by_source(obj.get_instance_id())
		if entry == null:
			entry = MemoryEntry.new()
			entry.source_id = obj.get_instance_id()
			_entries.append(entry)

		entry.anchor = anchor
		entry.shapes = shapes
		entry.blocking = blocking
		entry.unique = true
		entry.permanent = permanent
		entry.kind = kind
		entry.visible = true
	else:
		# Неразличимый объект: память привязана к месту, а не к конкретному
		# экземпляру. Поэтому увиденный в другом месте «такой же» враг
		# не стирает старое воспоминание.
		var entry := _nearest_anonymous(kind, anchor)
		if entry == null:
			entry = MemoryEntry.new()
			entry.source_id = 0
			_entries.append(entry)

		entry.anchor = anchor
		entry.shapes = shapes
		entry.blocking = blocking
		entry.unique = false
		entry.permanent = permanent
		entry.kind = kind
		entry.visible = true


func _find_by_source(source_id: int) -> MemoryEntry:
	for entry in _entries:
		if entry.source_id == source_id and entry.unique:
			return entry
	return null


func _nearest_anonymous(kind: StringName, anchor: Vector2) -> MemoryEntry:
	var best: MemoryEntry = null
	var best_distance := ANONYMOUS_SLOT_DISTANCE
	for entry in _entries:
		if entry.unique or entry.kind != kind:
			continue

		var distance := entry.anchor.distance_to(anchor)
		if distance <= best_distance:
			best = entry
			best_distance = distance
	return best


func _prune() -> void:
	for entry: MemoryEntry in _entries.duplicate():
		if entry.permanent or entry.visible:
			continue

		var source: Node = null
		if entry.source_id != 0:
			source = instance_from_id(entry.source_id) as Node
			if not is_instance_valid(source):
				source = null

		# Герой посмотрел на запомненное место. Если объект всё ещё там, он был
		# бы виден и `visible` остался бы true. Значит, память устарела.
		if _any_point_visible(PackedVector2Array([entry.anchor]), source):
			_entries.erase(entry)


func _any_point_visible(points: PackedVector2Array, source: Node = null) -> bool:
	if _player == null or not is_instance_valid(_player):
		return false

	var space := _player.get_world_2d().direct_space_state
	var canvas_transform := get_viewport().get_canvas_transform()
	var screen_rect := Rect2(Vector2.ZERO, get_viewport().get_visible_rect().size).grow(SCREEN_MARGIN)

	for point in points:
		var offset := point - _origin
		var distance := offset.length()
		if distance > MAX_RANGE:
			continue

		# Ореол вокруг героя виден всегда, как и в маске видимости.
		if distance <= _self_radius:
			return true

		if absf(angle_difference(_facing, offset.angle())) > _half_angle:
			continue
		if not screen_rect.has_point(canvas_transform * point):
			continue

		_query.from = _origin
		_query.to = point
		var hit := space.intersect_ray(_query)
		if hit.is_empty():
			return true

		if source != null and is_instance_valid(source) and _belongs_to(hit.get("collider"), source):
			return true

		# Для проверки памяти без ссылки на объект точка может лежать прямо
		# на его поверхности — такой луч тоже считается видимым.
		var hit_position: Vector2 = hit["position"]
		if hit_position.distance_to(point) <= 2.0:
			return true

	return false


func _belongs_to(collider: Object, source: Node) -> bool:
	if collider == null:
		return false
	if collider == source:
		return true

	var node := collider as Node
	if node == null:
		return false
	return source.is_ancestor_of(node)


func _draw() -> void:
	# Силуэты рисуются всегда. Шейдер памяти сам вырезает из них текущую
	# область видимости, поэтому видимая часть объекта не сереет, а его
	# части вне конуса остаются в памяти.
	for entry in _entries:
		if entry.blocking:
			_draw_entry(entry, blocking_fill, blocking_edge)
	for entry in _entries:
		if not entry.blocking:
			_draw_entry(entry, object_fill, object_edge)


func _draw_entry(entry: MemoryEntry, fill: Color, edge: Color) -> void:
	for shape in entry.shapes:
		match String(shape.get("type", "")):
			"rect":
				var rect: Rect2 = shape.get("rect", Rect2())
				if rect.size.x <= 0.0 or rect.size.y <= 0.0:
					continue
				draw_rect(rect, fill)
				draw_rect(rect, edge, false, 1.0, true)
			"polygon":
				var points: PackedVector2Array = shape.get("points", PackedVector2Array())
				if points.size() < 3:
					continue
				draw_colored_polygon(points, fill)
				draw_polyline(_closed(points), edge, 1.0, true)
			"segments":
				var segments: PackedVector2Array = shape.get("points", PackedVector2Array())
				for i in range(0, segments.size() - 1, 2):
					draw_line(segments[i], segments[i + 1], edge, 1.0, true)
			"circle":
				var center: Vector2 = shape.get("center", Vector2.ZERO)
				var radius: float = float(shape.get("radius", 8.0))
				draw_circle(center, radius, fill)
				draw_arc(center, radius, 0.0, TAU, 20, edge, 1.0, true)
			"line":
				var from: Vector2 = shape.get("from", Vector2.ZERO)
				var to: Vector2 = shape.get("to", Vector2.ZERO)
				var width: float = float(shape.get("width", 1.0))
				draw_line(from, to, edge, width, true)


func _closed(points: PackedVector2Array) -> PackedVector2Array:
	var result := points.duplicate()
	if not result.is_empty() and result[0] != result[result.size() - 1]:
		result.append(result[0])
	return result


func _transformed_rect(xf: Transform2D, rect: Rect2) -> Rect2:
	var result := Rect2(xf * rect.position, Vector2.ZERO)
	result = result.expand(xf * rect.end)
	result = result.expand(xf * Vector2(rect.position.x, rect.end.y))
	result = result.expand(xf * Vector2(rect.end.x, rect.position.y))
	return result


func _transformed_points(xf: Transform2D, points: PackedVector2Array) -> PackedVector2Array:
	var result := PackedVector2Array()
	for point in points:
		result.append(xf * point)
	return result

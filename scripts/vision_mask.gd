extends CanvasLayer

## Маска видимости: затемняет мир вне конуса зрения героя.
##
## Light2D освещают всё вокруг независимо от направления взгляда, поэтому
## без маски фонарь в доме, кристаллы пещеры и лазер видны даже за спиной.
## Здесь поверх мира рисуется затемнение с «окном» в форме конуса. Окно
## строится лучами по коллайдерам мира (слой 1), поэтому повторяет тени
## стен и платформ и не светит сквозь них.

const RAY_COUNT := 128
const WORLD_LAYER := 1
## Лучи маски длиннее экрана: окно обрезается стенами, а не дальностью факела.
const MASK_RANGE := 4096.0
const DEFAULT_HALF_ANGLE := 0.6283185
const DEFAULT_SELF_RADIUS := 64.0

@onready var overlay: ColorRect = $Overlay

var _material: ShaderMaterial
var _player: Node2D
var _vision: Node2D
var _query := PhysicsRayQueryParameters2D.new()
var _distances := PackedFloat32Array()
var _fov_ready := false

var _origin := Vector2.ZERO
var _facing := 0.0
var _half_angle := DEFAULT_HALF_ANGLE
var _edge_softness := 0.45
var _self_radius := DEFAULT_SELF_RADIUS


## Расстояния до стен по лучам конуса. Слой памяти использует их, чтобы
## вырезать из серых силуэтов текущую видимую область.
func get_fov_distances() -> PackedFloat32Array:
	return _distances


## Готовы ли лучи конуса. До первого расчёта расстояния равны запасу,
## и память не должна считать, что видно сквозь стены.
func is_fov_ready() -> bool:
	return _fov_ready


func _ready() -> void:
	# Маска обновляется после камеры, иначе окно отстаёт от мира на кадр.
	process_priority = 100

	_material = overlay.material as ShaderMaterial
	_distances.resize(RAY_COUNT)
	for i in RAY_COUNT:
		_distances[i] = MASK_RANGE

	_query.collision_mask = WORLD_LAYER
	_query.collide_with_areas = false
	_query.collide_with_bodies = true
	_query.hit_from_inside = true

	if _material == null:
		return

	_material.set_shader_parameter("fov_dist", _distances)

	# В редакторе слой скрыт, чтобы маска не закрывала уровень. Включаем его
	# только когда нашли героя — иначе первый кадр мог бы быть чёрным.
	overlay.visible = _read_vision()


func _physics_process(_delta: float) -> void:
	if _material == null:
		return
	if not _read_vision():
		return

	_cast_rays()


func _process(_delta: float) -> void:
	if _material == null:
		return

	if not overlay.visible:
		if not _read_vision():
			return
		overlay.visible = true

	var canvas_transform := get_viewport().get_canvas_transform()
	var zoom_scale := canvas_transform.get_scale().x

	_material.set_shader_parameter("player_screen", canvas_transform * _origin)
	_material.set_shader_parameter("pixels_per_unit", zoom_scale)
	_material.set_shader_parameter("facing_angle", _facing)
	_material.set_shader_parameter("half_angle", _half_angle)
	_material.set_shader_parameter("edge_softness", _edge_softness)
	_material.set_shader_parameter("self_radius", _self_radius)

	var alive := _player != null and is_instance_valid(_player)
	if alive:
		alive = not _player.has_method("is_alive") or bool(_player.call("is_alive"))

	# Поле зрения не зависит от факела: факел — только источник света.
	var cone_on := alive and is_instance_valid(_vision)
	_material.set_shader_parameter("active", 1.0 if cone_on else 0.0)
	_material.set_shader_parameter("show_self", 1.0 if alive else 0.0)


func _resolve_player() -> void:
	if _player != null and is_instance_valid(_player):
		return

	_player = get_tree().get_first_node_in_group("player") as Node2D
	if _player != null:
		_vision = _player.get_node_or_null("Vision") as Node2D
	else:
		_vision = null


func _read_vision() -> bool:
	_resolve_player()
	if _vision == null or not is_instance_valid(_vision):
		return false
	if not _vision.has_method("get_half_angle"):
		return false

	_origin = _vision.global_position
	_facing = _vision.global_rotation
	_half_angle = float(_vision.call("get_half_angle"))
	_edge_softness = float(_vision.call("get_edge_softness"))
	_self_radius = float(_vision.call("get_self_radius"))
	return true


func _cast_rays() -> void:
	var space := _player.get_world_2d().direct_space_state
	var step := (2.0 * _half_angle) / float(RAY_COUNT - 1)
	var start := _facing - _half_angle

	for i in RAY_COUNT:
		var angle := start + step * float(i)
		var direction := Vector2(cos(angle), sin(angle))
		_query.from = _origin
		_query.to = _origin + direction * MASK_RANGE

		var distance := MASK_RANGE
		var hit := space.intersect_ray(_query)
		if not hit.is_empty():
			distance = _origin.distance_to(hit["position"])
		_distances[i] = distance

	_fov_ready = true
	_material.set_shader_parameter("fov_dist", _distances)

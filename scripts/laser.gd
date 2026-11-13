extends Node2D

## Лазерный луч: упирается в препятствия и сам излучает свет.
## Луч живёт короткое время и плавно гаснет.

@export var max_range := 900.0
@export var color := Color("#8ff6ff")
@export var lifetime := 0.18
@export var light_energy := 1.4

## Слои, в которые упирается луч: мир и пауки (их можно сжечь).
const WORLD_LAYER := 1
const SPIDER_LAYER := 1 << 4

## Расстояние между источниками света вдоль луча.
const LIGHT_SPACING := 150.0
const MAX_LIGHTS := 6
const LIGHT_TEXTURE := preload("res://resources/light_radial.tres")

var _length := 0.0
var _alpha := 1.0
var _time := 0.0
var _lights: Array[PointLight2D] = []


func setup(origin: Vector2, direction: Vector2) -> void:
	global_position = origin
	global_rotation = direction.angle()

	var distance := max_range
	var query := PhysicsRayQueryParameters2D.create(
		origin,
		origin + direction.normalized() * max_range,
		WORLD_LAYER | SPIDER_LAYER
	)
	query.hit_from_inside = true
	query.collide_with_areas = true
	var hit := get_world_2d().direct_space_state.intersect_ray(query)
	if not hit.is_empty():
		distance = origin.distance_to(hit["position"])
		var collider = hit.get("collider")
		if collider != null and collider.has_method("hit_by_laser"):
			collider.call("hit_by_laser")

	_length = maxf(distance, 2.0)
	_build_lights()
	queue_redraw()


func _build_lights() -> void:
	var count := clampi(int(ceil(_length / LIGHT_SPACING)) + 1, 2, MAX_LIGHTS)
	for i in count:
		var t := float(i) / float(count - 1)
		var light := PointLight2D.new()
		light.texture = LIGHT_TEXTURE
		light.color = color
		light.energy = light_energy
		light.texture_scale = 0.6
		light.position = Vector2(_length * t, 0.0)
		light.shadow_enabled = false
		add_child(light)
		_lights.append(light)


func _process(delta: float) -> void:
	_time += delta
	var fade := clampf(1.0 - _time / lifetime, 0.0, 1.0)
	if fade <= 0.0:
		queue_free()
		return

	_alpha = fade
	for light in _lights:
		light.energy = light_energy * fade
	queue_redraw()


func _draw() -> void:
	if _length <= 0.0:
		return

	var end := Vector2(_length, 0.0)
	var glow := Color(color.r, color.g, color.b, 0.22 * _alpha)
	var middle := Color(color.r, color.g, color.b, 0.55 * _alpha)
	var core := Color(1.0, 1.0, 1.0, _alpha)

	draw_line(Vector2.ZERO, end, glow, 24.0, true)
	draw_line(Vector2.ZERO, end, middle, 8.0, true)
	draw_line(Vector2.ZERO, end, core, 2.5, true)

	draw_circle(Vector2.ZERO, 5.0 * _alpha, Color(color.r, color.g, color.b, 0.9 * _alpha))
	if _length < max_range:
		draw_circle(end, 10.0 * _alpha, Color(color.r, color.g, color.b, 0.7 * _alpha))
		draw_circle(end, 4.0 * _alpha, Color(1.0, 1.0, 1.0, 0.9 * _alpha))

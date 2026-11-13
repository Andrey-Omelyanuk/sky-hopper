extends Node2D

## Огненный шар: летит по прямой, освещает путь и взрывается при
## столкновении с миром или пауком. Как и лазер, шар проверяет путь
## лучом, поэтому не проскакивает сквозь тонкие платформы.

@export var speed := 760.0
@export var max_range := 1200.0
@export var lifetime := 1.8
@export var color := Color("#ff8a3d")
@export var light_energy := 2.4
@export var explosion_radius := 46.0
@export var explosion_duration := 0.28

## Слои, в которые упирается шар: мир и пауки.
const WORLD_LAYER := 1
const SPIDER_LAYER := 1 << 4

var _direction := Vector2.RIGHT
var _travelled := 0.0
var _time := 0.0
var _exploded := false
var _explosion_time := 0.0
var _query: PhysicsRayQueryParameters2D

@onready var _light: PointLight2D = $Light


func setup(origin: Vector2, direction: Vector2) -> void:
	global_position = origin
	_direction = direction.normalized()
	global_rotation = _direction.angle()

	_query = PhysicsRayQueryParameters2D.create(
		origin,
		origin + _direction,
		WORLD_LAYER | SPIDER_LAYER
	)
	_query.hit_from_inside = true
	_query.collide_with_areas = true
	_query.collide_with_bodies = true


func _physics_process(delta: float) -> void:
	_time += delta

	if _exploded:
		_update_explosion(delta)
		return

	var step := speed * delta
	var next := global_position + _direction * step

	var collider: Object = null
	var hit_position := next
	if _query != null:
		_query.from = global_position
		_query.to = next
		var hit := get_world_2d().direct_space_state.intersect_ray(_query)
		if not hit.is_empty():
			hit_position = hit["position"]
			collider = hit.get("collider")
			_explode(hit_position, collider)
			return

	global_position = next
	_travelled += step

	if _light != null:
		_light.energy = light_energy * (0.85 + 0.15 * sin(_time * 26.0))

	if _travelled >= max_range or _time >= lifetime:
		_explode(global_position, null)
		return

	queue_redraw()


func _explode(at: Vector2, collider: Object) -> void:
	_exploded = true
	_explosion_time = 0.0
	global_position = at

	if collider != null:
		if collider.has_method("hit_by_fireball"):
			collider.call("hit_by_fireball")
		elif collider.has_method("hit_by_laser"):
			collider.call("hit_by_laser")

	if _light != null:
		_light.energy = light_energy * 2.0

	queue_redraw()


func _update_explosion(delta: float) -> void:
	_explosion_time += delta
	var fade := clampf(1.0 - _explosion_time / explosion_duration, 0.0, 1.0)

	if _light != null:
		_light.energy = light_energy * 2.0 * fade

	if _explosion_time >= explosion_duration:
		queue_free()
		return

	queue_redraw()


func _draw() -> void:
	if _exploded:
		_draw_explosion()
		return

	var pulse := 1.0 + 0.08 * sin(_time * 26.0)
	draw_line(Vector2(-30.0, 0.0), Vector2.ZERO, Color(color.r, color.g, color.b, 0.14), 22.0, true)
	draw_line(Vector2(-18.0, 0.0), Vector2.ZERO, Color(1.0, 0.6, 0.2, 0.3), 12.0, true)
	draw_circle(Vector2.ZERO, 10.0 * pulse, Color(color.r, color.g, color.b, 0.35))
	draw_circle(Vector2.ZERO, 6.5 * pulse, Color(1.0, 0.72, 0.28, 0.9))
	draw_circle(Vector2(-1.0, 0.0), 3.4 * pulse, Color(1.0, 0.96, 0.78, 1.0))


func _draw_explosion() -> void:
	var fade := clampf(1.0 - _explosion_time / explosion_duration, 0.0, 1.0)
	var radius := explosion_radius * (1.0 - fade * 0.55)

	draw_circle(Vector2.ZERO, radius, Color(color.r, color.g, color.b, 0.22 * fade))
	draw_circle(Vector2.ZERO, radius * 0.55, Color(1.0, 0.86, 0.5, 0.4 * fade))
	draw_circle(Vector2.ZERO, radius * 0.24, Color(1.0, 0.98, 0.9, 0.85 * fade))
	draw_arc(Vector2.ZERO, radius, 0.0, TAU, 32, Color(1.0, 0.94, 0.75, 0.7 * fade), 3.0, true)

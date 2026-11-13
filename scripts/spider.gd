extends Area2D

## Пещерный паук на потолке.
##
## Сидит на паутине и ждёт, пока герой пройдёт под ним. Тогда паук падает,
## а касание убивает игрока. Лазер сжигает паука; промахнувшийся паук
## самостоятельно возвращается на паутину.

signal died

enum State { HANGING, DROPPING, FALLING, LANDED, RETURNING, DEAD }

## Слой мира, по которому паук проверяет пол под собой.
const GROUND_LAYER := 1
## Радиус тела: совпадает с CircleShape2D в spider.tscn.
const BODY_RADIUS := 14.0

const SILK_COLOR := Color(0.78, 0.84, 0.95, 0.5)
const BODY_COLOR := Color("#2a212e")
const BODY_DARK := Color("#19131d")
const LEG_COLOR := Color("#241c28")
const EYE_COLOR := Color("#ff5d73")

## На каком расстоянии по горизонтали паук замечает героя под собой.
@export var trigger_radius := 90.0
## Небольшая задержка перед падением: паук дёргается на паутине.
@export var drop_delay := 0.06
@export var fall_gravity := 4200.0
@export var max_fall_speed := 1600.0
## Сколько паук отдыхает на полу, прежде чем вернуться на паутину.
@export var recover_delay := 1.4
@export var climb_speed := 160.0

var _state := State.HANGING
var _state_time := 0.0
var _time := 0.0
var _velocity := Vector2.ZERO
## Место, где паук висит, и точка крепления паутины к потолку.
var _rest_position := Vector2.ZERO
var _silk_anchor := Vector2.ZERO
var _ground_query: PhysicsRayQueryParameters2D

@onready var collision: CollisionShape2D = $CollisionShape2D


func _ready() -> void:
	add_to_group("spiders")
	add_to_group("fog_memory")
	_rest_position = global_position
	_silk_anchor = global_position - Vector2(0.0, BODY_RADIUS + 4.0)
	body_entered.connect(_on_body_entered)

	_ground_query = PhysicsRayQueryParameters2D.create(
		global_position, global_position, GROUND_LAYER
	)
	_ground_query.collide_with_areas = false
	_ground_query.collide_with_bodies = true


func _physics_process(delta: float) -> void:
	_time += delta
	_state_time += delta

	match _state:
		State.HANGING:
			_update_hanging()
		State.DROPPING:
			if _state_time >= drop_delay:
				_set_state(State.FALLING)
		State.FALLING:
			_update_falling(delta)
		State.LANDED:
			if _state_time >= recover_delay:
				_set_state(State.RETURNING)
		State.RETURNING:
			_update_returning(delta)

	queue_redraw()


func _update_hanging() -> void:
	var player := get_tree().get_first_node_in_group("player") as Node2D
	if player == null:
		return
	if player.has_method("is_alive") and not bool(player.call("is_alive")):
		return

	var dx := absf(player.global_position.x - global_position.x)
	var below := player.global_position.y > global_position.y + BODY_RADIUS
	if dx <= trigger_radius and below:
		_set_state(State.DROPPING)


func _update_falling(delta: float) -> void:
	_velocity.y = minf(_velocity.y + fall_gravity * delta, max_fall_speed)
	var next := global_position + _velocity * delta

	# Area2D не сталкивается с миром сам, поэтому пол ищем лучом вниз.
	_ground_query.from = global_position
	_ground_query.to = next + Vector2(0.0, BODY_RADIUS)
	var hit := get_world_2d().direct_space_state.intersect_ray(_ground_query)
	if hit.is_empty():
		global_position = next
		return

	var hit_position: Vector2 = hit["position"]
	global_position = Vector2(next.x, hit_position.y - BODY_RADIUS)
	_velocity = Vector2.ZERO
	_set_state(State.LANDED)


func _update_returning(delta: float) -> void:
	global_position = global_position.move_toward(_rest_position, climb_speed * delta)
	if global_position.distance_squared_to(_rest_position) < 0.25:
		global_position = _rest_position
		_set_state(State.HANGING)


func _set_state(value: int) -> void:
	_state = value
	_state_time = 0.0


func _on_body_entered(body: Node2D) -> void:
	if _state == State.DEAD:
		return
	if body.is_in_group("player") and body.has_method("die"):
		body.call("die")


## Вызывается огненным шаром (см. scripts/fireball.gd).
func hit_by_fireball() -> void:
	hit_by_laser()


## Вызывается лучом лазера (см. scripts/laser.gd).
func hit_by_laser() -> void:
	if _state == State.DEAD:
		return
	_state = State.DEAD
	_state_time = 0.0
	_velocity = Vector2.ZERO
	set_deferred("monitoring", false)
	collision.set_deferred("disabled", true)
	died.emit()

	# Паук сморщивается и растворяется в свете лазера.
	var tween := create_tween()
	tween.set_parallel(true)
	tween.tween_property(self, "scale", Vector2(1.6, 0.35), 0.3).set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	tween.tween_property(self, "modulate:a", 0.0, 0.3)
	tween.finished.connect(queue_free)


func is_alive() -> bool:
	return _state != State.DEAD


## Снимок паука для памяти персонажа.
func get_memory_snapshot() -> Dictionary:
	if not is_inside_tree():
		return {}
	if _state == State.DEAD:
		return {"enabled": false}

	var center := global_position
	return {
		"anchor": center,
		"samples": PackedVector2Array([center, _silk_anchor]),
		"shapes": [
			{
				"type": "line",
				"from": _silk_anchor,
				"to": center - Vector2(0.0, BODY_RADIUS * 0.8),
				"width": 2.0,
			},
			{"type": "circle", "center": center, "radius": BODY_RADIUS + 2.0},
			{
				"type": "circle",
				"center": center + Vector2(0.0, 6.0),
				"radius": BODY_RADIUS * 0.6,
			},
		],
		"blocking": false,
		"unique": true,
		"permanent": false,
		"kind": &"spider",
	}


func _draw() -> void:
	var body := Vector2.ZERO
	match _state:
		State.HANGING:
			body.x = sin(_time * 1.8) * 1.5
		State.DROPPING:
			body.x = sin(_time * 70.0) * 2.0
		State.RETURNING:
			body.x = sin(_time * 5.0) * 1.0

	# Паутина тянется от потолка к пауку, даже когда он упал.
	var silk_top := _silk_anchor - global_position
	draw_line(silk_top, body - Vector2(0.0, BODY_RADIUS * 0.8), SILK_COLOR, 1.2, true)

	_draw_legs(body)
	_draw_body(body)


func _draw_legs(body: Vector2) -> void:
	var lift := 1.0 if _state == State.FALLING else 0.0
	var speed := 7.0 if _state == State.HANGING else 3.0

	for side_value in [-1.0, 1.0]:
		var side := float(side_value)
		for i in 4:
			var phase := _time * speed + float(i) * 0.8
			if side < 0.0:
				phase += PI
			var wiggle := sin(phase) * 2.0

			var hip := body + Vector2(side * 4.0, 2.0 + float(i) * 1.5)
			var knee := body + Vector2(
				side * (13.0 + float(i) * 1.5),
				-2.0 + float(i) * 4.0 + wiggle - lift * 3.0
			)
			var foot := body + Vector2(
				side * (20.0 + float(i) * 2.0),
				12.0 - float(i) * 2.5 + wiggle * 1.4 + lift * 5.0
			)
			draw_polyline(PackedVector2Array([hip, knee, foot]), LEG_COLOR, 2.0, true)


func _draw_body(body: Vector2) -> void:
	# Брюшко сверху, головогрудь снизу: паук висит головой вниз.
	draw_circle(body + Vector2(0.0, -2.0), 10.0, BODY_COLOR)
	draw_circle(body + Vector2(0.0, 6.0), 7.0, BODY_COLOR.lightened(0.08))
	draw_arc(body + Vector2(0.0, -2.0), 10.0, 0.0, TAU, 24, BODY_DARK, 1.5, true)

	if _state == State.DEAD:
		return

	# Глаза тускло светятся, чтобы паука можно было заметить в темноте.
	draw_circle(body + Vector2(-3.0, 9.0), 3.2, Color(EYE_COLOR.r, EYE_COLOR.g, EYE_COLOR.b, 0.18))
	draw_circle(body + Vector2(3.0, 9.0), 3.2, Color(EYE_COLOR.r, EYE_COLOR.g, EYE_COLOR.b, 0.18))
	draw_circle(body + Vector2(-3.0, 9.0), 1.6, EYE_COLOR)
	draw_circle(body + Vector2(3.0, 9.0), 1.6, EYE_COLOR)

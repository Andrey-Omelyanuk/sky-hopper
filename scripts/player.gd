extends CharacterBody2D

signal died
signal jumped

const LASER_SCENE := preload("res://scenes/laser.tscn")
const FIREBALL_SCENE := preload("res://scenes/fireball.tscn")

## Слоты оружия. NONE означает, что оружие спрятано.
enum Weapon { NONE, LASER, FIREBALL }

@export var move_speed := 280.0
@export var acceleration := 2400.0
@export var friction := 2800.0
@export var jump_velocity := -650.0
@export var gravity := 1500.0
@export var fall_gravity_multiplier := 1.35
@export var max_fall_speed := 950.0
@export var coyote_time := 0.1
@export var jump_buffer_time := 0.12
@export var spawn_invulnerability := 0.8
@export var laser_cooldown := 0.22
@export var fireball_cooldown := 0.45
## Направлять взгляд и оружие на курсор мыши. Выключи, если нужно
## управлять прицелом вручную через aim_at().
@export var mouse_aim := true

@onready var visual: Node2D = $Visual
@onready var facing: Node2D = $Visual/Facing
@onready var camera: Camera2D = $Camera2D
@onready var collision: CollisionShape2D = $CollisionShape2D
@onready var vision: Node2D = $Vision
@onready var torch: Node2D = $Visual/Facing/Torch
@onready var weapon: Node2D = $Visual/Facing/Weapon
@onready var muzzle: Marker2D = $Visual/Facing/Weapon/Muzzle
@onready var fireball_staff: Node2D = $Visual/Facing/FireballStaff
@onready var fireball_muzzle: Marker2D = $Visual/Facing/FireballStaff/Muzzle

var _coyote := 0.0
var _jump_buffer := 0.0
var _alive := true
var _controls_enabled := true
var _was_on_floor := false
var _invulnerability := 0.0
var _facing := 1.0
var _aim_direction := Vector2.RIGHT
var _torch_out := true
var _active_weapon := Weapon.NONE
var _shoot_cooldown := 0.0
var _weapon_tween: Tween


func _ready() -> void:
	add_to_group("player")
	_apply_aim()
	_torch_out = torch.visible
	_active_weapon = _visible_weapon()


func _physics_process(delta: float) -> void:
	_update_invulnerability(delta)
	_shoot_cooldown = maxf(_shoot_cooldown - delta, 0.0)
	if not _alive:
		return

	if is_on_floor():
		_coyote = coyote_time
	else:
		_coyote -= delta

	if _controls_enabled:
		if mouse_aim:
			aim_at(get_global_mouse_position())
		_handle_movement(delta)
		_handle_actions()
	else:
		velocity.x = move_toward(velocity.x, 0.0, friction * delta)

	var current_gravity := gravity
	if velocity.y > 0.0:
		current_gravity *= fall_gravity_multiplier
	velocity.y = minf(velocity.y + current_gravity * delta, max_fall_speed)

	move_and_slide()

	if is_on_floor() and not _was_on_floor:
		visual.scale = Vector2(1.25, 0.75)
	_was_on_floor = is_on_floor()

	_update_visual(delta)


func _handle_movement(delta: float) -> void:
	var direction := Input.get_axis("move_left", "move_right")
	if absf(direction) > 0.01:
		velocity.x = move_toward(velocity.x, direction * move_speed, acceleration * delta)
	else:
		velocity.x = move_toward(velocity.x, 0.0, friction * delta)

	if Input.is_action_just_pressed("jump"):
		_jump_buffer = jump_buffer_time
	else:
		_jump_buffer -= delta

	if _jump_buffer > 0.0 and _coyote > 0.0:
		velocity.y = jump_velocity
		_jump_buffer = 0.0
		_coyote = 0.0
		visual.scale = Vector2(0.8, 1.2)
		jumped.emit()

	# Отпустил прыжок раньше — прыжок ниже.
	if Input.is_action_just_released("jump") and velocity.y < 0.0:
		velocity.y *= 0.45


func _handle_actions() -> void:
	if Input.is_action_just_pressed("toggle_torch"):
		_toggle_torch()
	if Input.is_action_just_pressed("weapon_slot_1"):
		_select_weapon(Weapon.LASER)
	if Input.is_action_just_pressed("weapon_slot_2"):
		_select_weapon(Weapon.FIREBALL)
	if _active_weapon != Weapon.NONE and Input.is_action_pressed("shoot") and _shoot_cooldown <= 0.0:
		_shoot()


func _toggle_torch() -> void:
	_torch_out = not _torch_out
	torch.visible = _torch_out
	vision.visible = _torch_out


## Выбрать слот оружия. Повторное нажатие того же слота убирает оружие.
func _select_weapon(slot: int) -> void:
	if _active_weapon == slot:
		_active_weapon = Weapon.NONE
	else:
		_active_weapon = slot
	_apply_weapon_visibility()

	if _active_weapon == Weapon.NONE:
		return

	var node := _active_weapon_node()
	if node == null:
		return

	if _weapon_tween != null and _weapon_tween.is_valid():
		_weapon_tween.kill()
	node.scale = Vector2(0.7, 0.7)
	_weapon_tween = create_tween()
	_weapon_tween.tween_property(node, "scale", Vector2.ONE, 0.12).set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)


func _apply_weapon_visibility() -> void:
	weapon.visible = _active_weapon == Weapon.LASER
	fireball_staff.visible = _active_weapon == Weapon.FIREBALL


func _active_weapon_node() -> Node2D:
	match _active_weapon:
		Weapon.LASER:
			return weapon
		Weapon.FIREBALL:
			return fireball_staff
	return null


## Какое оружие выставлено в сцене игрока (для стартового состояния).
func _visible_weapon() -> int:
	if weapon.visible:
		return Weapon.LASER
	if fireball_staff.visible:
		return Weapon.FIREBALL
	return Weapon.NONE


func _shoot() -> void:
	if _active_weapon == Weapon.NONE or _shoot_cooldown > 0.0:
		return

	var world := get_parent()
	if world == null:
		return

	match _active_weapon:
		Weapon.LASER:
			_shoot_laser(world)
		Weapon.FIREBALL:
			_shoot_fireball(world)


func _shoot_laser(world: Node) -> void:
	_shoot_cooldown = laser_cooldown
	var laser = LASER_SCENE.instantiate()
	world.add_child(laser)
	laser.setup(muzzle.global_position, _aim_direction)


func _shoot_fireball(world: Node) -> void:
	_shoot_cooldown = fireball_cooldown
	var fireball = FIREBALL_SCENE.instantiate()
	world.add_child(fireball)
	fireball.setup(fireball_muzzle.global_position, _aim_direction)


## Направить взгляд и оружие из глаз героя в мировую точку.
## Полезно для тестов, геймпада или ИИ.
func aim_at(world_point: Vector2) -> void:
	var direction := world_point - vision.global_position
	if direction.length_squared() < 0.0001:
		return
	_aim_direction = direction.normalized()
	_apply_aim()


func get_aim_direction() -> Vector2:
	return _aim_direction


func _apply_aim() -> void:
	# Тело разворачивается по горизонтали за прицелом. Если смотрим
	# точно вверх или вниз, оставляем прежнюю сторону.
	if absf(_aim_direction.x) > 0.001:
		_set_facing(signf(_aim_direction.x))

	var aim_angle := _aim_direction.angle()
	vision.rotation = aim_angle
	# Оружие лежит внутри Facing, поэтому при его отражении по X
	# локальный угол считается зеркально.
	var local_angle := aim_angle if _facing > 0.0 else PI - aim_angle
	weapon.rotation = local_angle
	fireball_staff.rotation = local_angle


func _set_facing(direction: float) -> void:
	if is_zero_approx(direction):
		return
	_facing = signf(direction)
	# Зеркалим тело, факел и оружие по горизонтали; направление
	# взгляда задаёт Vision через aim_at().
	facing.scale.x = _facing


func get_facing() -> float:
	return _facing


func _update_visual(delta: float) -> void:
	var target_scale := Vector2.ONE
	if not is_on_floor():
		target_scale = Vector2(0.94, 1.06) if velocity.y < 0.0 else Vector2(0.98, 1.02)
	visual.scale = visual.scale.lerp(target_scale, minf(1.0, 10.0 * delta))

	var tilt := clampf(velocity.x / move_speed, -1.0, 1.0) * 0.1
	visual.rotation = lerpf(visual.rotation, tilt, minf(1.0, 12.0 * delta))


func _update_invulnerability(delta: float) -> void:
	if _invulnerability <= 0.0:
		return
	_invulnerability = maxf(0.0, _invulnerability - delta)
	if _invulnerability > 0.0:
		visual.modulate.a = 0.5 + 0.5 * absf(sin(_invulnerability * 22.0))
	else:
		visual.modulate.a = 1.0


func die() -> void:
	if not _alive or _invulnerability > 0.0:
		return
	_alive = false
	_invulnerability = 0.0
	velocity = Vector2.ZERO
	visual.visible = false
	vision.visible = false
	visual.modulate.a = 1.0
	collision.set_deferred("disabled", true)
	died.emit()


func respawn(at: Vector2) -> void:
	global_position = at
	velocity = Vector2.ZERO
	_alive = true
	_coyote = 0.0
	_jump_buffer = 0.0
	_was_on_floor = false
	_invulnerability = spawn_invulnerability
	_aim_direction = Vector2.RIGHT
	_apply_aim()
	visual.visible = true
	torch.visible = _torch_out
	vision.visible = _torch_out
	_apply_weapon_visibility()
	visual.modulate.a = 1.0
	visual.scale = Vector2.ONE
	visual.rotation = 0.0
	collision.set_deferred("disabled", false)
	camera.reset_smoothing()


func set_controls_enabled(value: bool) -> void:
	_controls_enabled = value


func is_alive() -> bool:
	return _alive

extends Node2D

## Строит геометрию уровня из общего JSON, чтобы Godot и Rust показывали
## один и тот же уровень. Остальные узлы сцены (игрок, свет, HUD) остаются
## шаблоном и не пересоздаются.

const LevelData = preload("res://scripts/level_data.gd")

const PLATFORM_SCENE := preload("res://scenes/platform.tscn")
const ROCK_PLATFORM_SCENE := preload("res://scenes/rock_platform.tscn")
const COIN_SCENE := preload("res://scenes/coin.tscn")
const SPIKE_SCENE := preload("res://scenes/spike.tscn")
const SPIDER_SCENE := preload("res://scenes/spider.tscn")
const GOAL_SCENE := preload("res://scenes/goal.tscn")
const HOUSE_SCENE := preload("res://scenes/house.tscn")
const CAVE_SCENE := preload("res://scenes/cave.tscn")
const PIT_CAVE_SCENE := preload("res://scenes/pit_cave.tscn")
const DRIP_SCENE := preload("res://scenes/drip.tscn")
const HAZARD_SCRIPT := preload("res://scripts/hazard.gd")

@export var default_level_file := "res://levels/level1.json"
## В пещерном шаблоне все платформы — скальные.
@export var rock_platforms := false

var level_data: LevelData


func _ready() -> void:
	# Сцена ещё занята созданием дочерних узлов, поэтому строим геометрию
	# в отложенном вызове. Game.gd тоже ждёт кадр перед поиском Goal/Player.
	_build.call_deferred()


func _build() -> void:
	var world := get_parent() as Node2D
	if world == null:
		push_error("[level] LevelGeometry должен лежать внутри World")
		return

	var path := _resolve_level_path()
	level_data = LevelData.load_file(path)
	if level_data == null:
		push_error("[level] не удалось загрузить %s" % path)
		return

	for entity in level_data.entities:
		if entity is Dictionary:
			_instantiate_entity(world, entity)
	_place_player(world)


func _resolve_level_path() -> String:
	var state := get_node_or_null("/root/GameState")
	if state != null and state.has_method("consume_pending_level_file"):
		var pending := String(state.call("consume_pending_level_file"))
		if not pending.is_empty():
			return pending
	return default_level_file



func _instantiate_entity(world: Node2D, entity: Dictionary) -> void:
	var kind := String(entity.get("kind", ""))
	match kind:
		"platform":
			var scene: PackedScene = ROCK_PLATFORM_SCENE if _is_rock(entity) else PLATFORM_SCENE
			var platform := scene.instantiate() as Node2D
			_add_named(world, platform, entity)
			platform.position = LevelData.entity_pos(entity)
			platform.set("casts_shadow", bool(entity.get("casts_shadow", true)))
			platform.set("size", LevelData.entity_size(entity))
		"wall":
			var wall := _make_wall(entity)
			_add_named(world, wall, entity)
		"kill_zone":
			var hazard := _make_kill_zone(entity)
			_add_named(world, hazard, entity)
		"house":
			var house := HOUSE_SCENE.instantiate() as Node2D
			_add_named(world, house, entity)
			house.position = LevelData.entity_pos(entity)
			house.set("width", float(entity.get("width", 560.0)))
			house.set("height", float(entity.get("height", 260.0)))
			house.set("wall_thickness", float(entity.get("wall_thickness", 24.0)))
			house.set("door_height", float(entity.get("door_height", 150.0)))
		"cave":
			var cave := CAVE_SCENE.instantiate() as Node2D
			_add_named(world, cave, entity)
			cave.position = LevelData.entity_pos(entity)
			cave.set("width", float(entity.get("width", 380.0)))
			cave.set("height", float(entity.get("height", 220.0)))
			cave.set("wall_thickness", float(entity.get("wall_thickness", 30.0)))
			cave.set("entrance_height", float(entity.get("entrance_height", 160.0)))
		"cave_tunnel":
			var tunnel := PIT_CAVE_SCENE.instantiate() as Node2D
			_add_named(world, tunnel, entity)
			tunnel.position = LevelData.entity_pos(entity)
			tunnel.set("width", float(entity.get("width", 880.0)))
			tunnel.set("height", float(entity.get("height", 152.0)))
		"drip":
			var drip := DRIP_SCENE.instantiate() as Node2D
			drip.position = LevelData.entity_pos(entity)
			drip.set("fall", float(entity.get("fall", 150.0)))
			drip.set("period", float(entity.get("period", 2.4)))
			drip.set("radius", float(entity.get("radius", 300.0)))
			drip.set("phase_offset", float(entity.get("phase_offset", 0.0)))
			_add_named(world, drip, entity)
		"coin":
			var coin := COIN_SCENE.instantiate() as Node2D
			_add_named(world, coin, entity)
			coin.position = LevelData.entity_pos(entity)
		"spike":
			var spike := SPIKE_SCENE.instantiate() as Node2D
			_add_named(world, spike, entity)
			spike.position = LevelData.entity_pos(entity)
		"spider":
			var spider := SPIDER_SCENE.instantiate() as Node2D
			spider.position = LevelData.entity_pos(entity)
			_add_named(world, spider, entity)
			spider.set("trigger_radius", float(entity.get("trigger_radius", 90.0)))
			spider.set("drop_delay", float(entity.get("drop_delay", 0.06)))
			spider.set("fall_gravity", float(entity.get("fall_gravity", 4200.0)))
			spider.set("max_fall_speed", float(entity.get("max_fall_speed", 1600.0)))
			spider.set("recover_delay", float(entity.get("recover_delay", 1.4)))
			spider.set("climb_speed", float(entity.get("climb_speed", 160.0)))
		"goal":
			var goal := GOAL_SCENE.instantiate() as Node2D
			_add_named(world, goal, entity)
			goal.position = LevelData.entity_pos(entity)
		_:
			push_warning("[level] неизвестный вид объекта: %s" % kind)


func _is_rock(entity: Dictionary) -> bool:
	if rock_platforms:
		return true
	if String(entity.get("style", "")) == "rock":
		return true
	return LevelData.entity_pos(entity).y > 670.0


func _add_named(world: Node2D, node: Node, entity: Dictionary) -> void:
	var base := String(entity.get("name", ""))
	if base.is_empty():
		base = String(entity.get("kind", "Entity")).capitalize()
	node.name = _unique_node_name(world, base)
	world.add_child(node)


func _unique_node_name(world: Node2D, base: String) -> String:
	var candidate := base
	var number := 2
	while world.has_node(NodePath(candidate)):
		candidate = "%s%d" % [base, number]
		number += 1
	return candidate


func _make_wall(entity: Dictionary) -> StaticBody2D:
	var body := StaticBody2D.new()
	body.collision_layer = 1
	body.collision_mask = 0
	body.position = LevelData.entity_pos(entity)

	var shape := CollisionShape2D.new()
	var rect := RectangleShape2D.new()
	rect.size = LevelData.entity_size(entity)
	shape.shape = rect
	body.add_child(shape)
	return body


func _make_kill_zone(entity: Dictionary) -> Area2D:
	var area := Area2D.new()
	area.collision_layer = 0
	area.collision_mask = 2
	area.monitorable = false
	area.position = LevelData.entity_pos(entity)
	area.set_script(HAZARD_SCRIPT)

	var shape := CollisionShape2D.new()
	var rect := RectangleShape2D.new()
	rect.size = LevelData.entity_size(entity)
	shape.shape = rect
	area.add_child(shape)
	return area


func _place_player(world: Node2D) -> void:
	var player := world.get_node_or_null("Player") as Node2D
	if player != null and level_data != null:
		player.position = level_data.player_spawn

extends RefCounted
class_name LevelData

## Общий JSON-контракт уровня. Загружается и сохраняется и Godot-, и
## Rust-версией, поэтому формат не должен зависеть от движка.

const DEFAULT_MANIFEST := "res://levels/index.json"
const LEVELS_DIR := "res://levels/"

## Виды, которые редактор не даёт двигать и удалять, а сохранение
## переносит из исходного файла без изменений.
const PRESERVED_KINDS := ["house", "cave", "cave_tunnel", "drip"]

const NAME_PREFIX := {
	"platform": "Platform",
	"coin": "Coin",
	"spike": "Spike",
	"spider": "Spider",
	"goal": "Goal",
	"wall": "Wall",
	"kill_zone": "KillZone",
	"house": "House",
	"cave": "Cave",
	"cave_tunnel": "CaveTunnel",
	"drip": "Drip",
}

var format := 1
var name := ""
var world: Dictionary = {}
var player_spawn := Vector2.ZERO
var entities: Array = []
var source_path := ""


static func _read_json(path: String) -> Variant:
	if not FileAccess.file_exists(path):
		return null
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	return parsed


static func load_manifest(path := DEFAULT_MANIFEST) -> Array:
	var data: Variant = _read_json(path)
	var result: Array = []
	if not data is Dictionary:
		return result

	var raw_levels: Variant = data.get("levels", [])
	if not raw_levels is Array:
		return result

	for raw in raw_levels:
		if not raw is Dictionary:
			continue
		var entry: Dictionary = raw.duplicate(true)
		entry["path"] = LEVELS_DIR + String(entry.get("file", ""))
		result.append(entry)
	return result


static func level_path(entry: Dictionary) -> String:
	if entry.has("path"):
		return String(entry["path"])
	return LEVELS_DIR + String(entry.get("file", ""))


static func scene_for_level(target_level_path: String) -> String:
	for entry in load_manifest():
		if level_path(entry) == target_level_path:
			return String(entry.get("scene", "res://scenes/main.tscn"))
	return "res://scenes/main.tscn"


static func load_file(path: String) -> LevelData:
	var data: Variant = _read_json(path)
	if not data is Dictionary:
		return null

	var level = load("res://scripts/level_data.gd").new()
	level.source_path = path
	level.format = int(data.get("format", 1))
	level.name = String(data.get("name", ""))
	level.world = (data.get("world", {}) as Dictionary).duplicate(true)
	level.player_spawn = point_value(data.get("player_spawn", {}))

	for raw in data.get("entities", []):
		if raw is Dictionary:
			level.entities.append(raw.duplicate(true))
	return level


static func point_value(value: Variant, fallback := Vector2.ZERO) -> Vector2:
	if value is Dictionary:
		return Vector2(float(value.get("x", fallback.x)), float(value.get("y", fallback.y)))
	return fallback


static func point_dict(value: Vector2) -> Dictionary:
	return { "x": value.x, "y": value.y }


static func entity_pos(entity: Dictionary) -> Vector2:
	return point_value(entity.get("pos", {}))


static func entity_size(entity: Dictionary) -> Vector2:
	return point_value(entity.get("size", {}), Vector2(8.0, 8.0))


static func is_preserved_kind(kind: String) -> bool:
	return PRESERVED_KINDS.has(kind)


static func is_editable_kind(kind: String) -> bool:
	return not is_preserved_kind(kind)


## Прямоугольник объекта для выбора мышью и отрисовки.
static func entity_rect(entity: Dictionary) -> Rect2:
	var kind := String(entity.get("kind", ""))
	var pos := entity_pos(entity)

	match kind:
		"platform", "wall", "kill_zone":
			var size := entity_size(entity)
			return Rect2(pos - size * 0.5, size)
		"house", "cave", "cave_tunnel":
			var width := float(entity.get("width", 0.0))
			var height := float(entity.get("height", 0.0))
			return Rect2(pos + Vector2(-width * 0.5, -height), Vector2(width, height))
		"coin":
			return Rect2(pos - Vector2(12.0, 12.0), Vector2(24.0, 24.0))
		"spike":
			return Rect2(pos - Vector2(24.0, 12.0), Vector2(48.0, 24.0))
		"goal":
			return Rect2(pos + Vector2(-18.0, -120.0), Vector2(80.0, 128.0))
		"spider":
			return Rect2(pos - Vector2(18.0, 18.0), Vector2(36.0, 36.0))
		"drip":
			var fall := float(entity.get("fall", 150.0))
			return Rect2(pos, Vector2(2.0, fall))
	return Rect2(pos, Vector2.ZERO)


static func default_entity(kind: String, pos: Vector2, entity_name := "") -> Dictionary:
	var result := {
		"kind": kind,
		"name": entity_name,
		"pos": point_dict(pos),
	}
	match kind:
		"platform":
			result["size"] = point_dict(Vector2(160.0, 24.0))
			result["casts_shadow"] = true
		"spike":
			pass
		"coin":
			pass
		"goal":
			pass
		"spider":
			result["trigger_radius"] = 90.0
			result["drop_delay"] = 0.06
			result["fall_gravity"] = 4200.0
			result["max_fall_speed"] = 1600.0
			result["recover_delay"] = 1.4
			result["climb_speed"] = 160.0
	return result


func to_dict() -> Dictionary:
	return {
		"format": format,
		"name": name,
		"world": world.duplicate(true),
		"player_spawn": point_dict(player_spawn),
		"entities": entities.duplicate(true),
	}


func save(path := "") -> bool:
	var target := path if not path.is_empty() else source_path
	if target.is_empty():
		push_error("[level] не задан путь сохранения")
		return false

	var directory := target.get_base_dir()
	if not directory.is_empty() and not DirAccess.dir_exists_absolute(directory):
		DirAccess.make_dir_recursive_absolute(directory)

	var file := FileAccess.open(target, FileAccess.WRITE)
	if file == null:
		push_error("[level] не удалось записать %s" % target)
		return false
	file.store_string(JSON.stringify(to_dict(), "  ", false))
	file.close()
	source_path = target
	return true


func entity_at(world_point: Vector2, pick_radius := 6.0) -> int:
	for index in range(entities.size() - 1, -1, -1):
		var entity: Dictionary = entities[index]
		if entity_rect(entity).grow(pick_radius).has_point(world_point):
			return index
	return -1


func set_entity_position(index: int, world_point: Vector2) -> bool:
	if index < 0 or index >= entities.size():
		return false
	var entity: Dictionary = entities[index]
	if not is_editable_kind(String(entity.get("kind", ""))):
		return false
	entity["pos"] = point_dict(world_point)
	return true


func set_entity_size(index: int, new_size: Vector2) -> bool:
	if index < 0 or index >= entities.size():
		return false
	var entity: Dictionary = entities[index]
	if not ["platform", "wall", "kill_zone"].has(String(entity.get("kind", ""))):
		return false
	entity["size"] = point_dict(Vector2(maxf(new_size.x, 8.0), maxf(new_size.y, 8.0)))
	return true


func add_entity(kind: String, world_point: Vector2) -> int:
	if kind.is_empty():
		return -1
	var entity := default_entity(kind, world_point, unique_name(kind))
	entities.append(entity)
	return entities.size() - 1


func remove_entity(index: int) -> bool:
	if index < 0 or index >= entities.size():
		return false
	var entity: Dictionary = entities[index]
	if not is_editable_kind(String(entity.get("kind", ""))):
		return false
	entities.remove_at(index)
	return true


func move_spawn(world_point: Vector2) -> void:
	player_spawn = world_point


func unique_name(kind: String) -> String:
	var prefix := String(NAME_PREFIX.get(kind, kind.capitalize()))
	var used := {}
	for entity in entities:
		if entity is Dictionary:
			used[String(entity.get("name", ""))] = true
	var number := 1
	while used.has("%s%d" % [prefix, number]):
		number += 1
	return "%s%d" % [prefix, number]

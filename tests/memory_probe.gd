extends Node2D

## Тестовый объект для проверки памяти персонажа.
## Позволяет смоделировать различимого и неразличимого «персонажа»,
## не добавляя врагов в сам уровень.

var unique := true
var kind := &"probe"
var enabled := true


func _ready() -> void:
	add_to_group("fog_memory")


func get_memory_snapshot() -> Dictionary:
	if not enabled:
		return {"enabled": false}

	return {
		"anchor": global_position,
		"samples": PackedVector2Array([global_position]),
		"shapes": [{"type": "circle", "center": global_position, "radius": 10.0}],
		"blocking": false,
		"unique": unique,
		"permanent": false,
		"kind": kind,
	}

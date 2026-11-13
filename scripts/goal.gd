extends Area2D

signal reached

var _done := false
var _time := 0.0

@onready var flag: Polygon2D = $Visual/Flag


func _ready() -> void:
	add_to_group("fog_memory")
	body_entered.connect(_on_body_entered)


## Снимок финишного флага для памяти персонажа.
func get_memory_snapshot() -> Dictionary:
	if not is_inside_tree():
		return {}

	var xf := global_transform
	var shapes: Array = [
		{"type": "rect", "rect": _memory_rect(Rect2(-2.0, -112.0, 4.0, 112.0))},
		{
			"type": "polygon",
			"points": PackedVector2Array([
				xf * Vector2(2.0, -110.0),
				xf * Vector2(60.0, -94.0),
				xf * Vector2(2.0, -78.0),
			]),
		},
		{"type": "rect", "rect": _memory_rect(Rect2(-16.0, -8.0, 32.0, 8.0))},
	]

	return {
		"anchor": xf * Vector2(0.0, -75.0),
		"samples": PackedVector2Array([
			xf * Vector2(0.0, -75.0),
			xf * Vector2(0.0, -20.0),
			xf * Vector2(30.0, -95.0),
		]),
		"shapes": shapes,
		"blocking": false,
		"unique": true,
		"permanent": false,
		"kind": &"goal",
	}


func _memory_rect(local_rect: Rect2) -> Rect2:
	var result := Rect2(global_transform * local_rect.position, Vector2.ZERO)
	result = result.expand(global_transform * local_rect.end)
	result = result.expand(global_transform * Vector2(local_rect.position.x, local_rect.end.y))
	result = result.expand(global_transform * Vector2(local_rect.end.x, local_rect.position.y))
	return result


func _process(delta: float) -> void:
	_time += delta
	flag.scale.x = 0.92 + 0.08 * sin(_time * 4.0)


func _on_body_entered(body: Node2D) -> void:
	if _done or not body.is_in_group("player"):
		return
	_done = true
	reached.emit()

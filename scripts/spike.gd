extends "res://scripts/hazard.gd"

@export var spike_count := 3
@export var width := 48.0
@export var height := 18.0
@export var color := Color("#ff5d73")


func _ready() -> void:
	super._ready()
	add_to_group("fog_memory")


## Снимок шипов для памяти персонажа. Опасность запоминается, но не навсегда:
## если шипы исчезнут, память о них сотрётся при следующем взгляде на место.
func get_memory_snapshot() -> Dictionary:
	if not is_inside_tree():
		return {}

	var step := width / float(spike_count)
	var base_y := height * 0.45
	var tip_y := -height * 0.55
	var shapes: Array = []

	for i in spike_count:
		var x0 := -width * 0.5 + i * step
		shapes.append({
			"type": "polygon",
			"points": PackedVector2Array([
				_memory_point(Vector2(x0 + 1.0, base_y)),
				_memory_point(Vector2(x0 + step * 0.5, tip_y)),
				_memory_point(Vector2(x0 + step - 1.0, base_y)),
			]),
		})

	return {
		"anchor": global_position,
		"samples": PackedVector2Array([global_position]),
		"shapes": shapes,
		"blocking": false,
		"unique": true,
		"permanent": false,
		"kind": &"spike",
	}


func _memory_point(local: Vector2) -> Vector2:
	return global_transform * local


func _draw() -> void:
	var step := width / float(spike_count)
	var base_y := height * 0.45
	var tip_y := -height * 0.55

	draw_rect(Rect2(-width * 0.5, base_y - 2.0, width, 4.0), color.darkened(0.45))

	for i in spike_count:
		var x0 := -width * 0.5 + i * step
		var points := PackedVector2Array([
			Vector2(x0 + 1.0, base_y),
			Vector2(x0 + step * 0.5, tip_y),
			Vector2(x0 + step - 1.0, base_y),
		])
		draw_colored_polygon(points, color)

@tool
extends StaticBody2D

## Платформа, которая подгоняет коллайдер и картинку под размер size.
## Меняй size в инспекторе — платформа сразу меняет форму.

@export var size := Vector2(200.0, 32.0):
	set(value):
		size = Vector2(maxf(value.x, 8.0), maxf(value.y, 8.0))
		_apply_size()

@export var casts_shadow := true:
	set(value):
		casts_shadow = value
		_update_occluder()


func _ready() -> void:
	add_to_group("fog_memory")
	_apply_size()


## Снимок для памяти персонажа: платформа непроходима, поэтому её силуэт
## остаётся в памяти навсегда.
func get_memory_snapshot() -> Dictionary:
	if not is_inside_tree():
		return {}

	var half := size * 0.5
	var body_rect := Rect2(global_position - half, size)
	var top_height := minf(6.0, size.y)
	var top_rect := Rect2(global_position + Vector2(-half.x, -half.y), Vector2(size.x, top_height))

	var samples := PackedVector2Array()
	for i in 5:
		var x := lerpf(-half.x, half.x, float(i) / 4.0)
		samples.append(global_position + Vector2(x, -half.y))
	samples.append(global_position)

	return {
		"anchor": global_position + Vector2(0.0, -half.y),
		"samples": samples,
		"shapes": [
			{"type": "rect", "rect": body_rect},
			{"type": "rect", "rect": top_rect},
		],
		"blocking": true,
		"unique": true,
		"permanent": true,
		"kind": &"platform",
	}


func _apply_size() -> void:
	if not is_node_ready():
		return

	var shape_node := get_node_or_null("CollisionShape2D") as CollisionShape2D
	if shape_node:
		var shape := shape_node.shape as RectangleShape2D
		if shape:
			shape.size = size

	_resize_rect(get_node_or_null("Body") as ColorRect, size, -size.y * 0.5)

	var top_height := minf(6.0, size.y)
	_resize_rect(get_node_or_null("Top") as ColorRect, Vector2(size.x, top_height), -size.y * 0.5)

	_update_occluder()


func _update_occluder() -> void:
	var occluder_node := get_node_or_null("Occluder") as LightOccluder2D
	if occluder_node == null:
		return

	if not casts_shadow:
		occluder_node.occluder = null
		return

	var occluder := occluder_node.occluder as OccluderPolygon2D
	if occluder == null:
		occluder = OccluderPolygon2D.new()
		occluder_node.occluder = occluder

	# Небольшой отступ, чтобы верхняя грань платформы оставалась освещённой.
	var inner := Vector2(maxf(size.x * 0.5 - 3.0, 1.0), maxf(size.y * 0.5 - 3.0, 1.0))
	occluder.polygon = PackedVector2Array([
		Vector2(-inner.x, -inner.y),
		Vector2(inner.x, -inner.y),
		Vector2(inner.x, inner.y),
		Vector2(-inner.x, inner.y),
	])


func _resize_rect(rect: ColorRect, rect_size: Vector2, top: float) -> void:
	if rect == null:
		return
	rect.offset_left = -rect_size.x * 0.5
	rect.offset_right = rect_size.x * 0.5
	rect.offset_top = top
	rect.offset_bottom = top + rect_size.y

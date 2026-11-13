extends Area2D

signal collected

var _taken := false
var _time := 0.0

@onready var visual: Node2D = $Visual


func _ready() -> void:
	add_to_group("coins")
	add_to_group("fog_memory")
	_time = randf() * TAU
	body_entered.connect(_on_body_entered)


## Снимок монеты для памяти персонажа. Монета различима: если она исчезла
## или переместилась, старое воспоминание стирается, когда герой снова
## посмотрит на это место.
func get_memory_snapshot() -> Dictionary:
	if _taken:
		return {"enabled": false}

	var center := global_position
	if visual != null and is_instance_valid(visual):
		center = visual.global_position

	return {
		"anchor": global_position,
		"samples": PackedVector2Array([global_position, center]),
		"shapes": [{"type": "circle", "center": center, "radius": 8.0}],
		"blocking": false,
		"unique": true,
		"permanent": false,
		"kind": &"coin",
	}


func _process(delta: float) -> void:
	if _taken:
		return
	_time += delta
	visual.position.y = sin(_time * 2.6) * 3.0
	visual.scale.x = 0.25 + 0.75 * absf(cos(_time * 2.2))


func _on_body_entered(body: Node2D) -> void:
	if _taken or not body.is_in_group("player"):
		return
	_taken = true
	collected.emit()
	set_deferred("monitoring", false)

	var tween := create_tween()
	tween.set_parallel(true)
	tween.tween_property(visual, "position:y", visual.position.y - 28.0, 0.25)
	tween.tween_property(visual, "scale", Vector2(1.7, 1.7), 0.25)
	tween.tween_property(visual, "modulate:a", 0.0, 0.25)
	tween.finished.connect(queue_free)

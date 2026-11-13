extends Control

## Рисует ночное небо с градиентом и звёздами.
## Небо живёт в CanvasLayer, поэтому всегда занимает весь экран.


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	resized.connect(queue_redraw)


func _draw() -> void:
	var top_color := Color("#080e1c")
	var bottom_color := Color("#40607a")
	var bands := 40

	for i in bands:
		var t := (float(i) + 0.5) / float(bands)
		var color := top_color.lerp(bottom_color, pow(t, 0.75))
		draw_rect(
			Rect2(0.0, size.y * float(i) / float(bands) - 1.0, size.x, size.y / float(bands) + 2.0),
			color
		)

	var rng := RandomNumberGenerator.new()
	rng.seed = 42
	for i in 70:
		var point := Vector2(rng.randf_range(0.0, size.x), rng.randf_range(0.0, size.y * 0.55))
		var alpha := rng.randf_range(0.12, 0.6)
		draw_circle(point, rng.randf_range(0.7, 1.8), Color(0.9, 0.95, 1.0, alpha))

extends Node2D

## Декорации для ParallaxBackground: солнце, холмы и облака.

enum Kind { HILLS, CLOUDS, SUN }

@export var kind: Kind = Kind.HILLS


func _ready() -> void:
	queue_redraw()


func _draw() -> void:
	match kind:
		Kind.HILLS:
			_draw_hills()
		Kind.CLOUDS:
			_draw_clouds()
		Kind.SUN:
			_draw_sun()


func _draw_sun() -> void:
	var center := Vector2(980.0, 170.0)
	# Много слабых кругов дают плавное свечение без заметных колец.
	for i in 24:
		var t := float(i) / 23.0
		var radius := lerpf(150.0, 40.0, t)
		draw_circle(center, radius, Color(1.0, 0.9, 0.72, 0.015))
	draw_circle(center, 38.0, Color(1.0, 0.94, 0.82, 1.0))
	draw_circle(center, 32.0, Color(1.0, 0.97, 0.9, 1.0))


func _draw_hills() -> void:
	_draw_hill_layer(Color("#2a4557"), 620.0, 34.0, 0.0)
	_draw_hill_layer(Color("#1e3748"), 670.0, 46.0, 1.0)
	_draw_hill_layer(Color("#142634"), 720.0, 58.0, 2.0)


func _draw_hill_layer(color: Color, base: float, amplitude: float, phase: float) -> void:
	var points := PackedVector2Array()
	points.append(Vector2(-700.0, 900.0))

	var x := -700.0
	while x <= 3300.0:
		var y := base
		y -= sin(x * 0.0042 + phase * 1.7) * amplitude
		y -= sin(x * 0.011 + phase * 0.8) * amplitude * 0.35
		points.append(Vector2(x, y))
		x += 36.0

	points.append(Vector2(3300.0, 900.0))
	draw_colored_polygon(points, color)


func _draw_clouds() -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 12
	var color := Color(0.75, 0.86, 0.95, 0.15)

	for i in 7:
		var center := Vector2(
			-250.0 + float(i) * 380.0 + rng.randf_range(0.0, 120.0),
			90.0 + rng.randf_range(0.0, 170.0)
		)
		var cloud_scale := rng.randf_range(0.7, 1.4)
		draw_circle(center, 34.0 * cloud_scale, color)
		draw_circle(center + Vector2(32.0, 6.0) * cloud_scale, 26.0 * cloud_scale, color)
		draw_circle(center + Vector2(-30.0, 8.0) * cloud_scale, 22.0 * cloud_scale, color)
		draw_circle(center + Vector2(4.0, -14.0) * cloud_scale, 24.0 * cloud_scale, color)

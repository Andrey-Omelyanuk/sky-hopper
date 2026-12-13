extends Node2D

## Декорации для ParallaxBackground: луна, холмы и облака.

enum Kind { HILLS, CLOUDS, MOON }

const MOON_COLOR := Color(0.8, 0.88, 1.0)
const MOON_CORE_COLOR := Color(0.93, 0.97, 1.0)

@export var kind: Kind = Kind.HILLS


func _ready() -> void:
	if kind == Kind.MOON:
		_update_moon_visibility()
	queue_redraw()


func _process(_delta: float) -> void:
	if kind == Kind.MOON:
		_update_moon_visibility()


func _draw() -> void:
	match kind:
		Kind.HILLS:
			_draw_hills()
		Kind.CLOUDS:
			_draw_clouds()
		Kind.MOON:
			_draw_moon()


## Холодный цвет диска: синий должен доминировать над красным.
func get_moon_color() -> Color:
	return MOON_COLOR


func get_moon_core_color() -> Color:
	return MOON_CORE_COLOR


## Луна прячется, пока герой в подземной пещере.
func _update_moon_visibility() -> void:
	var player := get_tree().get_first_node_in_group("player") as Node2D
	var hidden := false
	if player != null:
		for cave in get_tree().get_nodes_in_group("pit_caves"):
			if cave.has_method("contains_point") and bool(cave.call("contains_point", player.global_position)):
				hidden = true
				break
	visible = not hidden


func _draw_moon() -> void:
	var center := Vector2(980.0, 170.0)
	# Много слабых кругов дают плавное свечение без заметных колец.
	for i in 24:
		var t := float(i) / 23.0
		var radius := lerpf(150.0, 40.0, t)
		draw_circle(center, radius, Color(0.55, 0.7, 1.0, 0.015))
	draw_circle(center, 38.0, get_moon_color())
	draw_circle(center, 32.0, get_moon_core_color())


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

extends Node2D

## Факел в руке игрока: мерцающее пламя и его свечение.
## Сам свет — это конус зрения ($Vision у игрока), поэтому здесь только огонь.

@export var glow_alpha := 0.2
## Насколько сильно пламя колышет яркость конуса зрения.
@export var light_flicker := 0.14

@onready var flame: Polygon2D = $Flame
@onready var flame_core: Polygon2D = $FlameCore
@onready var glow: Sprite2D = $Glow
@onready var vision = get_node_or_null("../../../Vision")

var _time := 0.0


func _ready() -> void:
	_time = randf() * 10.0


func _process(delta: float) -> void:
	_time += delta
	var flicker := sin(_time * 11.0) * 0.6 + sin(_time * 23.0 + 1.7) * 0.4

	glow.modulate.a = glow_alpha + flicker * 0.04

	var flame_scale := 1.0 + flicker * 0.07
	flame.scale = Vector2(flame_scale, 1.0 + flicker * 0.12)
	flame_core.scale = Vector2(flame_scale, 1.0 + flicker * 0.1)

	# Свет идёт от того же пламени, поэтому мерцает вместе с ним.
	if vision != null and vision.has_method("apply_flicker"):
		vision.apply_flicker(1.0 + flicker * light_flicker)

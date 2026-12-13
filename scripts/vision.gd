extends Node2D

## Конус зрения героя.
##
## Свет идёт только вперёд, поэтому всё, что осталось за спиной или вне
## поля зрения, погружается в темноту. Текстура конуса генерируется кодом
## при запуске — внешние ассеты не нужны.

@export var range_px := 520.0
@export var half_angle_deg := 60.0
@export var edge_softness := 0.45
@export var near_glow := 0.45
@export var energy := 1.6
@export var light_color := Color(1.0, 0.78, 0.52)

@onready var light: PointLight2D = $Light

## Базовая яркость. Факел меняет её через apply_flicker().
var _base_energy := 0.0

## Размер текстуры в пикселях. Чем больше, тем плавнее край конуса.
const TEXTURE_SIZE := 256


func _ready() -> void:
	light.texture = _build_cone_texture()
	light.texture_scale = range_px / (float(TEXTURE_SIZE) * 0.5)
	_base_energy = energy
	light.energy = _base_energy
	light.color = light_color


## Параметры конуса для маски видимости (scripts/vision_mask.gd).
func get_half_angle() -> float:
	return deg_to_rad(half_angle_deg)


func get_edge_softness() -> float:
	return edge_softness


## Радиус ореола видимости вокруг героя. Он вдвое меньше ореола
## у света факела (range_px * 0.12), чтобы не было видно лишнего сзади.
func get_self_radius() -> float:
	return range_px * 0.06


## Множитель яркости от мерцающего факела.
func apply_flicker(multiplier: float) -> void:
	if _base_energy <= 0.0:
		_base_energy = energy
	light.energy = _base_energy * clampf(multiplier, 0.4, 1.6)


func _build_cone_texture() -> ImageTexture:
	var image := Image.create_empty(TEXTURE_SIZE, TEXTURE_SIZE, false, Image.FORMAT_RGBA8)
	var center := Vector2(TEXTURE_SIZE, TEXTURE_SIZE) * 0.5
	var radius := float(TEXTURE_SIZE) * 0.5
	var half_angle := deg_to_rad(half_angle_deg)
	var soft_angle := half_angle * (1.0 - clampf(edge_softness, 0.05, 0.95))
	var fade_start := radius * 0.65
	var near_radius := radius * 0.12

	for y in TEXTURE_SIZE:
		for x in TEXTURE_SIZE:
			var offset := Vector2(float(x) + 0.5, float(y) + 0.5) - center
			var distance := offset.length()
			var value := 0.0

			# Текстура смотрит вправо (+X); отрицательное направление остаётся тёмным.
			if distance < radius and offset.x > 0.0:
				var angle := absf(offset.angle())
				if angle < half_angle:
					var edge := 1.0
					if angle > soft_angle:
						edge = 1.0 - (angle - soft_angle) / (half_angle - soft_angle)
						edge *= edge

					var falloff := 1.0
					if distance > fade_start:
						falloff = 1.0 - (distance - fade_start) / (radius - fade_start)
						falloff = maxf(falloff, 0.0)

					var core := 0.45 + 0.55 * (1.0 - distance / radius)
					value = edge * falloff * core

			# Небольшой ореол вокруг героя: видно собственный силуэт,
			# но не дальнее пространство за спиной.
			if distance < near_radius:
				var near := 1.0 - distance / near_radius
				value = maxf(value, near * near * near_glow)

			# Белый RGB + градиент в альфе: так Light2D использует яркость
			# ровно один раз (RGB умножается на альфу текстуры).
			image.set_pixel(x, y, Color(1.0, 1.0, 1.0, value))

	return ImageTexture.create_from_image(image)

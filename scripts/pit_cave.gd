@tool
extends Node2D

## Подземная пещера между двумя ямами первого уровня.
## Рисует скальный фон и потолок; пол, стены и ступени остаются
## отдельными платформами, чтобы по ним можно было ходить.

const ROCK_COLOR := Color(0.075, 0.068, 0.064)
const ROCK_DARK := Color(0.045, 0.04, 0.038)
const ROCK_LIGHT := Color(0.13, 0.115, 0.105)
const WET_COLOR := Color(0.13, 0.16, 0.19)

## Размер полости: ширина и высота от пола вверх.
@export var width := 880.0:
	set(value):
		width = maxf(value, 120.0)
		queue_redraw()

@export var height := 152.0:
	set(value):
		height = maxf(value, 80.0)
		queue_redraw()


func _ready() -> void:
	add_to_group("pit_caves")
	queue_redraw()


## Точка внутри полости пещеры — по ней гаснет лунный свет и прячется луна.
func contains_point(world_point: Vector2) -> bool:
	return Rect2(
		global_position + Vector2(-width * 0.5, -height),
		Vector2(width, height)
	).has_point(world_point)


func _draw() -> void:
	var top := -height
	var left := -width * 0.5
	var right := width * 0.5

	# Задняя стена из тёмной породы.
	draw_rect(Rect2(left, top, width, height), ROCK_COLOR)

	# Волнистые слои камня.
	var y := top + 18.0
	while y < -6.0:
		var points := PackedVector2Array()
		var x := left
		while x <= right + 0.1:
			points.append(Vector2(x, y + sin(x * 0.045 + y * 0.7) * 4.0))
			x += 28.0
		draw_polyline(points, ROCK_DARK, 1.5, true)
		y += 24.0

	# Потолок и влажная кромка у пола.
	draw_rect(Rect2(left, top, width, 8.0), ROCK_DARK)
	draw_rect(Rect2(left, -6.0, width, 6.0), ROCK_LIGHT)
	draw_rect(Rect2(left, -4.0, width, 4.0), WET_COLOR)

	# Сталактиты.
	for i in 9:
		var ratio := (float(i) + 0.5) / 9.0
		var x := left + width * ratio
		var length := 8.0 + fmod(float(i) * 7.0, 18.0)
		draw_colored_polygon(PackedVector2Array([
			Vector2(x - 6.0, top + 2.0),
			Vector2(x, top + length),
			Vector2(x + 6.0, top + 2.0),
		]), ROCK_DARK)

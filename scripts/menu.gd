extends Control

## Стартовое меню выбора уровня.

const LEVELS := [
	"res://scenes/main.tscn",
	"res://scenes/level2.tscn",
]

@onready var level1_button: Button = $Center/Panel/Box/Level1
@onready var level2_button: Button = $Center/Panel/Box/Level2


func _ready() -> void:
	level1_button.pressed.connect(_start_level.bind(1))
	level2_button.pressed.connect(_start_level.bind(2))
	level1_button.grab_focus()


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("weapon_slot_1"):
		_start_level(1)
		get_viewport().set_input_as_handled()
	elif event.is_action_pressed("weapon_slot_2"):
		_start_level(2)
		get_viewport().set_input_as_handled()


func _start_level(index: int) -> void:
	if index < 1 or index > LEVELS.size():
		return
	get_tree().change_scene_to_file(LEVELS[index - 1])

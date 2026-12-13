extends Node2D

const RESPAWN_DELAY := 0.35
const MENU_SCENE := "res://scenes/menu.tscn"

var player: CharacterBody2D
var goal: Area2D
@onready var coins_label: Label = $HUD/Root/Coins
@onready var deaths_label: Label = $HUD/Root/Deaths
@onready var hint: Label = $HUD/Root/Hint
@onready var fade: ColorRect = $HUD/Fade
@onready var win_panel: Control = $HUD/WinPanel
@onready var win_stats: Label = $HUD/WinPanel/Center/Panel/Box/Stats
@onready var again_button: Button = $HUD/WinPanel/Center/Panel/Box/Again
@onready var menu_button: Button = get_node_or_null("HUD/WinPanel/Center/Panel/Box/Menu") as Button

var _spawn: Vector2
var _coins_total := 0
var _coins_taken := 0
var _deaths := 0
var _respawning := false
var _won := false


func _ready() -> void:
	# Геометрия уровня строится из JSON отложенно, поэтому ждём кадр,
	# чтобы найти созданные ею Goal, Player и монеты.
	_setup.call_deferred()


func _setup() -> void:
	player = get_node_or_null("World/Player") as CharacterBody2D
	goal = get_node_or_null("World/Goal") as Area2D
	if player == null or goal == null:
		push_error("[game] уровень не создал Player или Goal")
		return

	_spawn = player.global_position

	goal.reached.connect(_on_goal_reached)
	player.died.connect(_on_player_died)
	again_button.pressed.connect(_restart)
	if menu_button != null:
		menu_button.pressed.connect(_open_menu)

	var coins := get_tree().get_nodes_in_group("coins")
	_coins_total = coins.size()
	for coin in coins:
		coin.collected.connect(_on_coin_collected)

	_update_hud()

	var hint_tween := create_tween()
	hint_tween.tween_interval(4.5)
	hint_tween.tween_property(hint, "modulate:a", 0.0, 1.2)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("ui_cancel"):
		_open_menu()
		return
	if _won and event.is_action_pressed("restart"):
		_restart()


func _restart() -> void:
	get_tree().reload_current_scene()


func _open_menu() -> void:
	get_tree().change_scene_to_file(MENU_SCENE)


func _on_coin_collected() -> void:
	_coins_taken += 1
	_update_hud()


func _on_player_died() -> void:
	if _respawning or _won:
		return
	_respawning = true
	_deaths += 1
	_update_hud()

	fade.visible = true
	fade.color.a = 0.0
	var tween := create_tween()
	tween.tween_property(fade, "color:a", 1.0, 0.18)
	tween.tween_interval(RESPAWN_DELAY)
	tween.tween_callback(_respawn_player)
	tween.tween_property(fade, "color:a", 0.0, 0.3)
	tween.tween_callback(_on_respawn_finished)


func _respawn_player() -> void:
	if player != null:
		player.respawn(_spawn)


func _on_respawn_finished() -> void:
	fade.visible = false
	_respawning = false


func _on_goal_reached() -> void:
	if _won:
		return
	_won = true
	if player != null:
		player.set_controls_enabled(false)
	hint.visible = false
	win_stats.text = "Монеты: %d / %d\nСмерти: %d" % [_coins_taken, _coins_total, _deaths]
	win_panel.visible = true
	win_panel.modulate.a = 0.0
	var tween := create_tween()
	tween.tween_property(win_panel, "modulate:a", 1.0, 0.35)
	again_button.grab_focus()


func _update_hud() -> void:
	coins_label.text = "Монеты: %d / %d" % [_coins_taken, _coins_total]
	deaths_label.text = "Смерти: %d" % _deaths

extends DirectionalLight2D

## Слабый холодный лунный свет. Внутри подземной пещеры выключается:
## глубина не должна освещаться луной.

@export var surface_energy := 0.08


func _ready() -> void:
	add_to_group("moon_light")
	energy = surface_energy


func _physics_process(_delta: float) -> void:
	var player := get_tree().get_first_node_in_group("player") as Node2D
	visible = player != null and not is_inside_pit_cave(player.global_position)


func is_inside_pit_cave(world_point: Vector2) -> bool:
	for cave in get_tree().get_nodes_in_group("pit_caves"):
		if cave.has_method("contains_point") and bool(cave.call("contains_point", world_point)):
			return true
	return false

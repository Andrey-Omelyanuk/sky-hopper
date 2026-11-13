extends SceneTree

## Smoke-тест демо: проверяет загрузку уровня, ввод, прыжок,
## респавн после смерти и появление экрана победы.
##
## Запуск:
##   godot --headless --path . --script tests/smoke_test.gd

var _failures: Array[String] = []


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var scene := load("res://scenes/main.tscn") as PackedScene
	if scene == null:
		_fail("main.tscn не загрузился")
		_finish()
		return

	var main := scene.instantiate()
	root.add_child(main)
	await process_frame
	await physics_frame
	await process_frame
	await process_frame

	for action in ["move_left", "move_right", "jump", "restart", "toggle_torch", "weapon_slot_1", "weapon_slot_2", "shoot"]:
		if not InputMap.has_action(action):
			_fail("нет действия ввода: " + action)

	if not _action_has_key("toggle_torch", KEY_F):
		_fail("F не привязана к переключению факела")
	if not _action_has_key("weapon_slot_1", KEY_1):
		_fail("1 не привязана к первому оружию")
	if not _action_has_key("weapon_slot_2", KEY_2):
		_fail("2 не привязана к фаерболу")
	if not _action_has_key("shoot", KEY_E):
		_fail("E не привязана к выстрелу")

	var player := main.get_node("World/Player") as CharacterBody2D
	var goal := main.get_node("World/Goal") as Area2D
	var coins_label := main.get_node("HUD/Root/Coins") as Label
	var win_panel := main.get_node("HUD/WinPanel") as Control
	var vision := player.get_node_or_null("Vision") as Node2D
	var vision_light := player.get_node_or_null("Vision/Light") as PointLight2D

	# В тесте прицел задаём вручную, чтобы он не зависел от позиции
	# курсора в headless-режиме.
	player.set("mouse_aim", false)
	if vision != null:
		player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)

	if vision == null or vision_light == null:
		_fail("у игрока нет конуса зрения")
	elif vision_light.texture == null:
		_fail("у конуса зрения нет текстуры")

	var mask_overlay := main.get_node_or_null("VisionMask/Overlay") as ColorRect
	var mask_material: ShaderMaterial = null
	if mask_overlay != null:
		mask_material = mask_overlay.material as ShaderMaterial
	if mask_overlay == null or mask_material == null:
		_fail("нет маски видимости вне конуса зрения")
	elif not mask_overlay.visible:
		_fail("маска видимости не включилась в рантайме")

	for structure in ["World/House", "World/Cave"]:
		var node := main.get_node_or_null(NodePath(str(structure)))
		if node == null:
			_fail("нет узла уровня: " + structure)
		elif node.get_node_or_null("Solid") == null:
			_fail("у структуры не собрались коллайдеры: " + structure)

	if vision_light != null:
		var min_energy := vision_light.energy
		var max_energy := vision_light.energy
		for i in 40:
			await process_frame
			min_energy = minf(min_energy, vision_light.energy)
			max_energy = maxf(max_energy, vision_light.energy)
		if max_energy - min_energy < 0.02:
			_fail("свет факела не мерцает вместе с пламенем")

	var lamp := main.get_node_or_null("World/House/LanternLight") as PointLight2D
	if lamp == null:
		_fail("у лампы в доме нет источника света")
	else:
		var lamp_energy := lamp.energy
		for i in 30:
			await process_frame
		if not is_equal_approx(lamp.energy, lamp_energy):
			_fail("свет лампы в доме должен быть постоянным")

	var crystal := main.get_node_or_null("World/Cave/CrystalLight") as PointLight2D
	if crystal == null:
		_fail("у кристаллов в пещере нет источника света")
	else:
		var crystal_energy := crystal.energy
		for i in 20:
			await process_frame
		if not is_equal_approx(crystal.energy, crystal_energy):
			_fail("свет кристаллов в пещере должен быть постоянным")

	if mask_material != null:
		var fov_value: Variant = mask_material.get_shader_parameter("fov_dist")
		if typeof(fov_value) != TYPE_PACKED_FLOAT32_ARRAY:
			_fail("маска видимости не построила лучи конуса")
		else:
			var fov: PackedFloat32Array = fov_value
			if fov.size() != 128:
				_fail("маска видимости построила неверное число лучей")
			else:
				var closest := 99999.0
				for distance in fov:
					closest = minf(closest, distance)
				if closest >= 1000.0:
					_fail("лучи конуса не упираются в землю")
		if not is_equal_approx(float(mask_material.get_shader_parameter("active")), 1.0):
			_fail("маска видимости не включена вместе с конусом")
		if absf(float(mask_material.get_shader_parameter("facing_angle"))) > 0.01:
			_fail("маска видимости не смотрит вправо")

	# --- Память персонажа (туман войны) ---
	var memory_layer := main.get_node_or_null("Memory") as CanvasLayer
	var mask_layer := main.get_node_or_null("VisionMask") as CanvasLayer
	if memory_layer == null:
		_fail("нет слоя памяти персонажа")
	elif mask_layer != null and memory_layer.layer <= mask_layer.layer:
		_fail("слой памяти должен рисоваться поверх маски видимости")

	var memory := main.get_node_or_null("Memory/FogMemory") as Node2D
	if memory == null:
		_fail("нет слоя памяти персонажа")
	elif not memory.has_method("get_memory_entries"):
		_fail("слой памяти не отдаёт записи")
	else:
		var memory_material := memory.material as ShaderMaterial
		if memory_material == null:
			_fail("у слоя памяти нет шейдера")
		else:
			var fov_value: Variant = memory_material.get_shader_parameter("fov_dist")
			if typeof(fov_value) != TYPE_PACKED_FLOAT32_ARRAY or (fov_value as PackedFloat32Array).size() != 128:
				_fail("шейдер памяти не получает лучи конуса")
			var seen_ready: Variant = memory_material.get_shader_parameter("seen_ready")
			if seen_ready == null or float(seen_ready) < 0.5:
				_fail("накопительная маска памяти не инициализирована")
			var seen_texture: Variant = memory_material.get_shader_parameter("seen_mask")
			if not (seen_texture is Texture2D):
				_fail("накопительная маска памяти не передана в шейдер")
		for i in 6:
			await physics_frame
		var entries: Array = memory.call("get_memory_entries")
		if not _has_blocking_memory(entries):
			_fail("непроходимые объекты не попали в память")

		var seen_stats: Dictionary = memory.call("get_seen_stats")
		var seen_cells := int(seen_stats.get("cells", 0))
		var seen_revealed := int(seen_stats.get("revealed", 0))
		if seen_cells <= 0:
			_fail("накопительная маска памяти пустая")
		elif seen_revealed <= 0:
			_fail("накопительная маска памяти ничего не открыла")
		elif seen_revealed >= seen_cells:
			_fail("накопительная маска памяти открыла весь уровень сразу")

		# Отворачиваемся: из вида земля уходит, но память о ней должна остаться.
		player.call("aim_at", vision.global_position + Vector2.UP * 200.0)
		for i in 6:
			await physics_frame
		entries = memory.call("get_memory_entries")
		if not _has_blocking_memory(entries):
			_fail("память о непроходимых объектах пропала вне поля зрения")
		if not _has_drawn_blocking_memory(entries):
			_fail("память о непроходимых объектах не отрисовывается вне поля зрения")

		var probe_script: GDScript = load("res://tests/memory_probe.gd")
		var world := main.get_node("World")

		# Различимый объект: увидели в новом месте — старой памяти больше нет.
		var unique_probe: Node2D = probe_script.new()
		world.add_child(unique_probe)
		unique_probe.global_position = Vector2(120, 500)
		player.call("aim_at", vision.global_position + Vector2.UP * 200.0)
		for i in 6:
			await physics_frame
		var unique_id := unique_probe.get_instance_id()
		if _memory_entries_for_source(memory, unique_id).is_empty():
			_fail("различимый объект не запомнился")

		player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)
		await physics_frame
		unique_probe.global_position = Vector2(300, 560)
		for i in 6:
			await physics_frame
		var unique_entries := _memory_entries_for_source(memory, unique_id)
		if unique_entries.size() != 1:
			_fail("у различимого объекта должна остаться одна запись памяти")
		elif (unique_entries[0]["anchor"] as Vector2).distance_to(Vector2(300, 560)) > 20.0:
			_fail("память различимого объекта не переехала на новое место")

		# Неразличимый объект: увидели «такого же» в другом месте — старая
		# память остаётся, пока герой не посмотрит на старое место.
		var anon_probe: Node2D = probe_script.new()
		anon_probe.set("unique", false)
		anon_probe.set("kind", &"enemy")
		world.add_child(anon_probe)
		anon_probe.global_position = Vector2(120, 500)
		player.call("aim_at", vision.global_position + Vector2.UP * 200.0)
		for i in 6:
			await physics_frame

		player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)
		await physics_frame
		anon_probe.global_position = Vector2(300, 560)
		for i in 6:
			await physics_frame
		var enemy_entries := _memory_entries_by_kind(memory, &"enemy")
		if enemy_entries.size() != 2:
			_fail("неразличимый объект должен оставить память и на старом месте")

		# Теперь старое место снова в поле зрения и пусто — память стирается.
		player.call("aim_at", vision.global_position + Vector2.UP * 200.0)
		for i in 6:
			await physics_frame
		enemy_entries = _memory_entries_by_kind(memory, &"enemy")
		if enemy_entries.size() != 1:
			_fail("память о пустом месте не стёрлась")
		elif (enemy_entries[0]["anchor"] as Vector2).distance_to(Vector2(300, 560)) > 20.0:
			_fail("после проверки старого места должна остаться память о новом")

		# Исчезнувший объект: память стирается, когда герой смотрит на место.
		player.call("aim_at", vision.global_position + Vector2.UP * 200.0)
		await physics_frame
		unique_probe.queue_free()
		for i in 3:
			await physics_frame
		player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)
		for i in 6:
			await physics_frame
		if not _memory_entries_for_source(memory, unique_id).is_empty():
			_fail("память об исчезнувшем объекте не стёрлась при взгляде на место")

		anon_probe.queue_free()
		for i in 3:
			await physics_frame
		player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)
		await physics_frame

	var expected_coins := get_nodes_in_group("coins").size()
	if expected_coins == 0:
		_fail("на уровне нет монет")
	if not coins_label.text.ends_with("/ %d" % expected_coins):
		_fail("HUD не показывает %d монет: %s" % [expected_coins, coins_label.text])

	var torch_node := player.get_node("Visual/Facing/Torch") as Node2D
	var laser_weapon := player.get_node("Visual/Facing/Weapon") as Node2D
	var fireball_staff := player.get_node("Visual/Facing/FireballStaff") as Node2D

	Input.action_press("toggle_torch")
	await physics_frame
	Input.action_release("toggle_torch")
	await physics_frame
	if torch_node.visible:
		_fail("факел не спрятался по F")
	if vision.visible:
		_fail("свет факела не погас вместе с факелом")
	await process_frame
	if mask_material != null and float(mask_material.get_shader_parameter("active")) < 0.5:
		_fail("маска видимости не должна гаснуть вместе с факелом")

	Input.action_press("toggle_torch")
	await physics_frame
	Input.action_release("toggle_torch")
	await physics_frame
	if not torch_node.visible:
		_fail("факел не достался по F")
	if not vision.visible:
		_fail("свет факела не включился вместе с факелом")
	await process_frame
	if mask_material != null and float(mask_material.get_shader_parameter("active")) < 0.5:
		_fail("маска видимости пропала после возврата факела")

	Input.action_press("weapon_slot_1")
	await physics_frame
	Input.action_release("weapon_slot_1")
	await physics_frame
	if not laser_weapon.visible:
		_fail("лазер не достался по 1")
	if fireball_staff.visible:
		_fail("фаербол показан вместе с лазером")

	Input.action_press("shoot")
	for i in 2:
		await physics_frame
	var laser := main.get_node_or_null("World/Laser")
	if laser == null:
		_fail("лазер не выстрелил")
	else:
		var has_light := false
		for child in laser.get_children():
			if child is PointLight2D:
				has_light = true
		if not has_light:
			_fail("лазер не излучает свет")
	Input.action_release("shoot")
	await physics_frame

	Input.action_press("weapon_slot_1")
	await physics_frame
	Input.action_release("weapon_slot_1")
	await physics_frame
	if laser_weapon.visible:
		_fail("повторное нажатие 1 не спрятало лазер")

	Input.action_press("weapon_slot_2")
	await physics_frame
	Input.action_release("weapon_slot_2")
	await physics_frame
	if not fireball_staff.visible:
		_fail("фаербол не достался по 2")
	if laser_weapon.visible:
		_fail("лазер показан вместе с фаерболом")

	# Ждём перезарядку после лазера, чтобы фаербол точно выстрелил.
	for i in 20:
		await physics_frame
	Input.action_press("shoot")
	for i in 2:
		await physics_frame
	var fireball := main.get_node_or_null("World/Fireball")
	if fireball == null:
		_fail("фаербол не выстрелил")
	else:
		var has_fire_light := false
		for child in fireball.get_children():
			if child is PointLight2D:
				has_fire_light = true
		if not has_fire_light:
			_fail("фаербол не излучает свет")
	Input.action_release("shoot")
	await physics_frame

	Input.action_press("weapon_slot_2")
	await physics_frame
	Input.action_release("weapon_slot_2")
	await physics_frame
	if fireball_staff.visible:
		_fail("повторное нажатие 2 не спрятало фаербол")

	# 1 достаёт лазер, 2 сразу переключает на фаербол.
	Input.action_press("weapon_slot_1")
	await physics_frame
	Input.action_release("weapon_slot_1")
	await physics_frame
	Input.action_press("weapon_slot_2")
	await physics_frame
	Input.action_release("weapon_slot_2")
	await physics_frame
	if laser_weapon.visible or not fireball_staff.visible:
		_fail("слоты 1 и 2 не переключают оружие")

	var start_x := player.global_position.x
	Input.action_press("move_right")
	for i in 40:
		await physics_frame

	var ground_y := player.global_position.y
	Input.action_press("jump")
	for i in 10:
		await physics_frame
	var jump_y := player.global_position.y
	Input.action_release("jump")

	for i in 50:
		await physics_frame
	Input.action_release("move_right")

	if player.global_position.x < start_x + 100.0:
		_fail("игрок не двигается вправо: x=%s" % player.global_position.x)
	if jump_y > ground_y - 30.0:
		_fail("прыжок не работает: y %s -> %s" % [ground_y, jump_y])

	# Движение больше не поворачивает взгляд: направление задаёт мышь
	# (в тесте — через aim_at).
	player.call("aim_at", vision.global_position + Vector2.RIGHT * 200.0)
	await physics_frame
	await process_frame
	await process_frame
	if player.get_facing() < 0.0:
		_fail("прицел не повернулся вправо")
	if mask_material != null and absf(float(mask_material.get_shader_parameter("facing_angle"))) > 0.05:
		_fail("маска видимости не смотрит вправо")

	player.call("aim_at", vision.global_position + Vector2.LEFT * 200.0)
	await physics_frame
	await process_frame
	await process_frame
	if player.get_facing() > 0.0:
		_fail("прицел не повернулся влево")
	if mask_material != null and absf(absf(float(mask_material.get_shader_parameter("facing_angle"))) - PI) > 0.05:
		_fail("маска видимости не повернулась влево")

	Input.action_press("weapon_slot_1")
	await physics_frame
	Input.action_release("weapon_slot_1")
	await physics_frame

	Input.action_press("shoot")
	for i in 2:
		await physics_frame
	var left_laser := main.get_node_or_null("World/Laser") as Node2D
	if left_laser == null:
		_fail("оружие не стреляет влево")
	else:
		if left_laser.global_position.x > player.global_position.x:
			_fail("лазер вылетает не в сторону взгляда")
		if absf(absf(left_laser.global_rotation) - PI) > 0.01:
			_fail("лазер не повёрнут влево")
	Input.action_release("shoot")
	await physics_frame

	Input.action_press("weapon_slot_1")
	await physics_frame
	Input.action_release("weapon_slot_1")
	await physics_frame

	# Дождёмся, пока погаснет предыдущий луч, чтобы найти новый узел.
	for i in 20:
		await physics_frame
		if main.get_node_or_null("World/Laser") == null:
			break

	# Прицел и выстрел вверх.
	player.call("aim_at", vision.global_position + Vector2.UP * 200.0)
	await physics_frame
	await process_frame
	await process_frame
	if mask_material != null and absf(float(mask_material.get_shader_parameter("facing_angle")) + PI * 0.5) > 0.05:
		_fail("маска видимости не смотрит вверх")

	Input.action_press("weapon_slot_1")
	await physics_frame
	Input.action_release("weapon_slot_1")
	await physics_frame
	Input.action_press("shoot")
	for i in 2:
		await physics_frame
	var up_laser := main.get_node_or_null("World/Laser") as Node2D
	if up_laser == null:
		_fail("оружие не стреляет вверх")
	else:
		var up_dir := up_laser.global_transform.x.normalized()
		if up_dir.dot(Vector2.UP) < 0.99:
			_fail("лазер не стреляет вверх")
		if up_laser.global_position.y > player.global_position.y:
			_fail("лазер вверх вылетает не из верхней части героя")
	Input.action_release("shoot")
	await physics_frame
	Input.action_press("weapon_slot_1")
	await physics_frame
	Input.action_release("weapon_slot_1")
	await physics_frame

	player.global_position = Vector2(1000, 620)
	var died := false
	for i in 60:
		await physics_frame
		if not player.is_alive():
			died = true
			break

	if not died:
		_fail("шипы не убили игрока")

	var visual := player.get_node("Visual") as Node2D
	for i in 120:
		await physics_frame
		if player.is_alive():
			break

	if not player.is_alive():
		_fail("игрок не зареспавнился после шипов")
	if not visual.visible or not visual.is_visible_in_tree():
		_fail("после респавна игрок невидим")
	if absf(player.global_position.x - start_x) > 8.0:
		_fail("респавн не на точке старта: x=%s" % player.global_position.x)

	# --- Паук на потолке пещеры ---
	var spider := main.get_node_or_null("World/Spider1") as Node2D
	if spider == null:
		_fail("в пещере нет паука")
	else:
		var spider_home := spider.global_position
		if spider_home.y > 480.0:
			_fail("паук не висит у потолка пещеры")

		# Даём пройти неуязвимости после предыдущего респавна.
		for i in 80:
			await physics_frame

		# Проходим под пауком — он падает и убивает.
		player.global_position = Vector2(spider_home.x, 620.0)
		var spider_killed := false
		for i in 180:
			await physics_frame
			if not player.is_alive():
				spider_killed = true
				break
		if not spider_killed:
			_fail("паук не убил игрока, прошедшего под ним")

		# Ждём респавн игрока и возвращение паука на паутину.
		for i in 360:
			await physics_frame
			if player.is_alive() and spider.global_position.distance_to(spider_home) < 4.0:
				break
		if not player.is_alive():
			_fail("игрок не зареспавнился после паука")
		if spider.global_position.distance_to(spider_home) > 4.0:
			_fail("паук не вернулся на паутину")

		# Лазер сжигает паука.
		player.global_position = spider_home + Vector2(-120.0, 189.0)
		await physics_frame
		player.call("aim_at", spider.global_position)
		await physics_frame
		Input.action_press("weapon_slot_1")
		await physics_frame
		Input.action_release("weapon_slot_1")
		await physics_frame
		Input.action_press("shoot")
		for i in 3:
			await physics_frame
		Input.action_release("shoot")
		await physics_frame
		if bool(spider.call("is_alive")):
			_fail("лазер не убил паука")
		Input.action_press("weapon_slot_1")
		await physics_frame
		Input.action_release("weapon_slot_1")
		await physics_frame

	player.global_position = goal.global_position + Vector2(0, -20)
	for i in 10:
		await physics_frame
		if win_panel.visible:
			break

	if not win_panel.visible:
		_fail("экран победы не появился у финиша")

	_finish()


func _fail(message: String) -> void:
	_failures.append(message)
	push_error("[smoke] " + message)


func _has_blocking_memory(entries: Array) -> bool:
	for entry in entries:
		if bool(entry.get("blocking", false)):
			return true
	return false


func _has_drawn_blocking_memory(entries: Array) -> bool:
	for entry in entries:
		if bool(entry.get("blocking", false)) and not bool(entry.get("visible", false)):
			return true
	return false


func _memory_entries_for_source(memory: Node, source_id: int) -> Array:
	var result: Array = []
	for entry in memory.call("get_memory_entries"):
		if int(entry.get("source_id", 0)) == source_id:
			result.append(entry)
	return result


func _memory_entries_by_kind(memory: Node, kind: StringName) -> Array:
	var result: Array = []
	for entry in memory.call("get_memory_entries"):
		if StringName(entry.get("kind", &"")) == kind:
			result.append(entry)
	return result


func _action_has_key(action: StringName, key: int) -> bool:
	for event in InputMap.action_get_events(action):
		if event is InputEventKey:
			var key_event := event as InputEventKey
			if key_event.physical_keycode == key:
				return true
	return false


func _finish() -> void:
	if _failures.is_empty():
		print("[smoke] OK: уровень, ввод, прыжок, респавн, финиш, свет, лазер, фаербол и память работают")
		quit(0)
	else:
		print("[smoke] FAILED (%d):" % _failures.size())
		for failure in _failures:
			print("  - " + failure)
		quit(1)

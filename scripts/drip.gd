extends Node2D

## Капля в пещере: точка на потолке, периодически падающая на пол.
## Визуал рисуется кодом, звук синтезируется при запуске — внешних файлов нет.

const DEFAULT_FALL := 150.0
const DEFAULT_PERIOD := 2.4
const DEFAULT_RADIUS := 300.0
const SAMPLE_RATE := 22050
const LANDING_RING_TIME := 0.45

## Расстояние от потолка до пола.
@export var fall := DEFAULT_FALL:
	set(value):
		fall = maxf(value, 1.0)
		queue_redraw()

## Секунды между каплями.
@export var period := DEFAULT_PERIOD:
	set(value):
		period = maxf(value, 0.05)

## Радиус, на котором звук падения ещё слышен.
@export var radius := DEFAULT_RADIUS

## Сдвиг фазы, чтобы несколько капель не падали одновременно.
@export var phase_offset := 0.0

var _phase := 0.0
var _landed_age := LANDING_RING_TIME
var _last_audio_gain := 0.0
var _audio: AudioStreamPlayer


func _ready() -> void:
	add_to_group("drips")
	_phase = fmod(phase_offset, period)
	_audio = AudioStreamPlayer.new()
	_audio.name = "Audio"
	_audio.stream = _build_drip_stream()
	add_child(_audio)
	queue_redraw()


func _process(delta: float) -> void:
	_phase += delta
	_landed_age += delta
	while _phase >= period:
		_phase -= period
		_on_landed()
	queue_redraw()


## 0 на потолке, 1 на полу.
func get_progress() -> float:
	return clampf(_phase / period, 0.0, 1.0)


func get_drop_position() -> Vector2:
	return global_position + Vector2(0.0, get_progress() * fall)


func get_landing_position() -> Vector2:
	return global_position + Vector2(0.0, fall)


## Громкость падения по расстоянию: полная у источника, тишина на радиусе.
## Квадрат линейного спада делает изменение плавнее.
static func gain_at(distance: float, max_distance: float) -> float:
	if max_distance <= 0.0 or distance >= max_distance:
		return 0.0
	var t := clampf(1.0 - distance / max_distance, 0.0, 1.0)
	return t * t


func get_last_audio_gain() -> float:
	return _last_audio_gain


func get_audio_player() -> AudioStreamPlayer:
	return _audio


func _on_landed() -> void:
	_landed_age = 0.0
	_last_audio_gain = gain_at(_distance_to_player(), radius)
	if _last_audio_gain <= 0.0 or _audio == null:
		return
	_audio.volume_db = linear_to_db(_last_audio_gain)
	_audio.play()


func _distance_to_player() -> float:
	var player := get_tree().get_first_node_in_group("player") as Node2D
	if player == null:
		return radius
	return player.global_position.distance_to(get_landing_position())


func _draw() -> void:
	var y := get_progress() * fall

	# Мокрая точка на потолке, откуда срывается капля.
	draw_circle(Vector2.ZERO, 1.5, Color(0.55, 0.78, 1.0, 0.45))
	draw_circle(Vector2(0.0, y), 6.2, Color(0.45, 0.72, 1.0, 0.16))
	draw_circle(Vector2(0.0, y), 2.6, Color(0.68, 0.9, 1.0, 0.95))

	if _landed_age < LANDING_RING_TIME:
		var t := _landed_age / LANDING_RING_TIME
		var ring_y := fall
		draw_arc(
			Vector2(0.0, ring_y),
			4.0 + 18.0 * t,
			0.0,
			TAU,
			20,
			Color(0.55, 0.8, 1.0, 0.5 * (1.0 - t)),
			1.5
		)


## Короткий синтезированный «кап»: высокий свист срыва и низкий удар о пол.
func _build_drip_stream() -> AudioStreamWAV:
	var duration := 0.17
	var frames := int(SAMPLE_RATE * duration)
	var data := PackedByteArray()
	data.resize(frames * 2)

	for i in frames:
		var t := float(i) / float(SAMPLE_RATE)
		var sample := 0.0
		if t < 0.05:
			var local := t / 0.05
			var frequency := lerpf(1800.0, 1200.0, local)
			sample = sin(TAU * frequency * t) * 0.25 * (1.0 - local)
		elif t < duration:
			var local := (t - 0.05) / (duration - 0.05)
			var frequency := lerpf(420.0, 180.0, local)
			sample = sin(TAU * frequency * t) * 0.18 * (1.0 - local)
		data.encode_s16(i * 2, int(clampf(sample, -1.0, 1.0) * 32767.0))

	var stream := AudioStreamWAV.new()
	stream.format = AudioStreamWAV.FORMAT_16_BITS
	stream.mix_rate = SAMPLE_RATE
	stream.stereo = false
	stream.data = data
	return stream

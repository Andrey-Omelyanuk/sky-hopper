shader_type canvas_item;
render_mode unshaded;

// Маска памяти персонажа.
//
// Слой памяти рисует серые силуэты всего, что герой уже видел. Этот шейдер
// вырезает из силуэтов текущую область видимости: там, где маска видимости
// показывает настоящий мир, память не должна просвечивать. Геометрия конуса
// приходит из `scripts/vision_mask.gd` через fov_dist, поэтому границы
// совпадают с «окном» видимости.

const int RAY_COUNT = 128;

// 1 — конус зрения включён, 0 — герой мёртв/не видит.
uniform float active : hint_range(0.0, 1.0) = 1.0;
// 1 — герой виден в собственном ореоле.
uniform float show_self : hint_range(0.0, 1.0) = 1.0;
// Позиция глаз героя в координатах экрана.
uniform vec2 player_screen = vec2(0.0, 0.0);
uniform float pixels_per_unit = 1.0;
uniform float facing_angle = 0.0;
uniform float half_angle = 0.62;
uniform float edge_softness = 0.45;
uniform float self_radius = 64.0;
// Расстояние до ближайшей стены для каждого луча конуса.
uniform float fov_dist[128];

// Накопительная маска уже увиденных мест в мировых координатах.
uniform sampler2D seen_mask : filter_linear, repeat_disable;
uniform vec2 mask_origin = vec2(0.0, 0.0);
uniform vec2 mask_size = vec2(1.0, 1.0);
// Перевод экранных координат обратно в мировые (камера без поворота).
uniform vec2 canvas_origin = vec2(0.0, 0.0);
uniform vec2 canvas_scale = vec2(1.0, 1.0);
uniform float seen_ready : hint_range(0.0, 1.0) = 0.0;

float wall_distance(float rel_angle, out float edge) {
	float t = (rel_angle + half_angle) / (2.0 * half_angle) * float(RAY_COUNT - 1);
	t = clamp(t, 0.0, float(RAY_COUNT - 1));
	int i0 = int(floor(t));
	int i1 = min(i0 + 1, RAY_COUNT - 1);
	float wall = mix(fov_dist[i0], fov_dist[i1], t - float(i0));

	float soft = half_angle * (1.0 - edge_softness);
	edge = 1.0 - smoothstep(soft, half_angle, abs(rel_angle));
	return wall;
}

void fragment() {
	vec2 relative = (FRAGCOORD.xy - player_screen) / max(pixels_per_unit, 0.0001);
	float dist = length(relative);
	float angle = atan(relative.y, relative.x + 0.0001);
	float rel = mod(angle - facing_angle + PI, TAU) - PI;

	float visibility = 0.0;

	if (show_self > 0.5) {
		visibility = max(visibility, 1.0 - smoothstep(self_radius * 0.8, self_radius, dist));
	}

	if (active > 0.5 && abs(rel) <= half_angle) {
		float edge;
		float wall = wall_distance(rel, edge);
		float radial = 1.0 - smoothstep(wall, wall + 6.0, dist);
		visibility = max(visibility, min(edge, radial));
	}

	// Оставляем в памяти только те места, которые герой уже видел.
	float seen = 1.0;
	if (seen_ready > 0.5) {
		vec2 world = (FRAGCOORD.xy - canvas_origin) / max(abs(canvas_scale), vec2(0.0001));
		vec2 mask_uv = (world - mask_origin) / max(mask_size, vec2(0.0001));
		if (mask_uv.x < 0.0 || mask_uv.x > 1.0 || mask_uv.y < 0.0 || mask_uv.y > 1.0) {
			seen = 0.0;
		} else {
			seen = texture(seen_mask, mask_uv).r;
		}
	}

	COLOR.a *= seen * (1.0 - visibility);
	if (COLOR.a <= 0.001) {
		discard;
	}
}

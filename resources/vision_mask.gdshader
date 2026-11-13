shader_type canvas_item;
render_mode unshaded;

// Затемнение всего мира вне конуса зрения.
//
// Мир освещают обычные Light2D. Фонарь в доме, кристаллы и лазер
// светят во все стороны, поэтому без этой маски герой видел бы их
// свет даже отвернувшись. Здесь поверх мира рисуется тёмный слой,
// в котором проделано «окно» по форме конуса зрения. Расстояние до
// стен в каждом направлении приходит из GDScript (fov_dist) — так
// окно повторяет тени от платформ и стен, а не светит сквозь них.

const int RAY_COUNT = 128;

uniform vec4 fog_color : source_color = vec4(0.01, 0.015, 0.03, 1.0);
// 1 — конус зрения включён (факел в руках), 0 — герой видит только себя.
uniform float active : hint_range(0.0, 1.0) = 1.0;
// 1 — оставлять маленький ореол вокруг героя, чтобы был виден силуэт.
uniform float show_self : hint_range(0.0, 1.0) = 1.0;
// Позиция глаз героя в координатах экрана.
uniform vec2 player_screen = vec2(0.0, 0.0);
// Масштаб камеры: экранные пиксели на мировые.
uniform float pixels_per_unit = 1.0;
uniform float facing_angle = 0.0;
uniform float half_angle = 0.62;
uniform float edge_softness = 0.45;
uniform float self_radius = 64.0;
// Расстояние до ближайшей стены для каждого луча конуса.
uniform float fov_dist[128];

varying vec2 local_pos;

void vertex() {
	local_pos = VERTEX;
}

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
	vec2 relative = (local_pos - player_screen) / max(pixels_per_unit, 0.0001);
	float dist = length(relative);
	float angle = atan(relative.y, relative.x + 0.0001);
	float rel = mod(angle - facing_angle + PI, TAU) - PI;

	float visibility = 0.0;

	// Собственный силуэт виден всегда: маленький ореол вокруг героя.
	if (show_self > 0.5) {
		visibility = max(visibility, 1.0 - smoothstep(self_radius * 0.8, self_radius, dist));
	}

	if (active > 0.5 && abs(rel) <= half_angle) {
		float edge;
		float wall = wall_distance(rel, edge);

		// Тень начинается ЗА точкой попадания луча: пол и стены,
		// в которые упёрся луч, должны оставаться видимыми.
		float radial = 1.0 - smoothstep(wall, wall + 6.0, dist);
		visibility = max(visibility, min(edge, radial));
	}

	COLOR = vec4(fog_color.rgb, fog_color.a * (1.0 - visibility));
}

# Общий контракт уровней и сравнения

Эта папка — единый источник контента для двух версий Sky Hopper:
Godot-версии и Rust-симуляции. Координаты совпадают с Godot:
`+x` вправо, `+y` вниз, расстояния в пикселях, углы в радианах.

Подземная пещера между ямами, капель и холодная луна есть в обеих версиях.
Rust читает `level1.json` напрямую, а Godot-сцена повторяет те же координаты
вручную (`pit_cave.tscn`, `drip.tscn` и `rock_platform.tscn`).

## `level1.json`

```jsonc
{
  "format": 1,                 // версия контракта
  "name": "level1_night_hills",
  "world": {
    "bounds": { "min": {x, y}, "max": {x, y} },
    "kill_plane_y": 1000.0,    // ниже этой линии герой умирает
    "gravity": 1500.0           // px/s^2
  },
  "player_spawn": { "x": 120.0, "y": 600.0 },
  "entities": [ /* ... */ ]
}
```

`entities` — плоский список. У каждой сущности есть `kind` и `name`.
Общие точки:

- `platform` — центр платформы, `size`, `casts_shadow` (по умолчанию `true`);
- `wall` — центр, `size` (границы уровня);
- `house` — `pos` = пол по центру здания, плюс `width`, `height`,
  `wall_thickness`, `door_height`;
- `cave` — `pos` = пол по центру, плюс `width`, `height`, `wall_thickness`,
  `entrance_height`;
- `cave_tunnel` — подземная пещера-маркер для рендера: `pos` = пол по центру,
  плюс `width` и `height`; коллайдеров не создаёт, пол и стены задаются
  отдельными `platform`;
- `drip` — источник капели: `pos` = точка на потолке, плюс `fall` (расстояние
  до пола), `period` (секунды между каплями) и `radius` (радиус слышимости);
- `coin`, `spike`, `goal` — только `pos`;
- `spider` — `pos` (точка на паутине) плюс параметры поведения:
  `trigger_radius`, `drop_delay`, `fall_gravity`, `max_fall_speed`,
  `recover_delay`, `climb_speed`;
- `kill_zone` — центр и `size` (в симуляции дублирует `kill_plane_y`).

Значения по умолчанию для `house`/`cave`/`spider` совпадают с экспортируемыми
параметрами в GDScript, поэтому в JSON их можно не писать.

## Формат ввода (replay)

Обе версии должны уметь проигрывать один и тот же файл ввода, чтобы
сравнение было честным. Формат фиксированного тика 60 Гц:

```jsonc
{
  "format": 1,
  "level": "level1_night_hills",
  "tick_rate": 60,
  "seed": 1,
  "frames": [
    {
      "tick": 0,
      "move_x": 0.0,       // -1..1, как Input.get_axis
      "jump": false,       // удержание прыжка
      "aim": { "x": 1.0, "y": 0.0 },
      "shoot": false,
      "torch": true,
      "weapon": "none"     // none | laser | fireball
    }
  ]
}
```

`frames` можно задавать только на изменениях: состояние держится до
следующего кадра. `ticks` — общая длительность прогона; если он не задан,
берётся `последний tick + 1`. Оба движка обязаны выполнить один холостой
тик после спавна, чтобы совпали первые кадры.

Готовый сценарий: `levels/replays/jump_right.json` — герой стоит, бежит
вправо, дважды прыгает (второй раз на месте) и останавливается.

## Игровые правила

Портированы из GDScript и должны совпадать в обеих версиях:

- `coin` — Area2D с кругом r=14; касание героя собирает монету, счётчик
  растёт, память о ней стирается при следующем взгляде.
- `spike` — Area2D 44×18; касание убивает. Смерть на шипах не «залипает»:
  герой появляется на `player_spawn` после паузы.
- `spider` — висит на паутине в `pos`; если герой ниже и в пределах
  `trigger_radius`, паук падает (`fall_gravity`, `max_fall_speed`), пол ищет
  лучом вниз, затем `recover_delay` лежит и возвращается на паутину со
  `climb_speed`; касание убивает.
- `goal` — Area2D 72×150 с центром на 75 px выше `pos`; касание поднимает
  флаг финиша.
- смерть: пауза `RESPAWN_DELAY = 0.35 s`, респавн на `player_spawn`,
  неуязвимость `SPAWN_INVULNERABILITY = 0.8 s`; death от `kill_plane_y`,
  шипов или паука считается один раз.
- `laser`: hitscan-луч из дула, range 900, cooldown 0.22 s, beam живёт
  0.18 s; упирается в мир (стена блокирует), попадание в паука убивает его.
- `fireball`: снаряд из дула, 760 px/s, range 1200, life 1.8 s; на каждом
  шаге проверяется лучом, поэтому не проходит сквозь тонкие платформы;
  взрыв 46 px / 0.28 s, урон — только прямому попаданию (как в `fireball.gd`).
- `shoot` + `weapon` в кадре replay: `weapon` задаёт активный слот
  абсолютно, `shoot` удерживается как кнопка. Поле `torch` пока не влияет
  на симуляцию.

## Трассировка движения

Rust пишет покадровую траекторию в `--trace-out`, Godot — скриптом
`tests/movement_trace.gd`. Формат общий:

```jsonc
{
  "engine": "rust-sim",
  "level": "level1_night_hills",
  "replay": "...",
  "tick_rate": 60,
  "frames": [
    { "tick": 0, "x": 120.0, "y": 601.4, "vx": 0.0, "vy": 58.8,
      "grounded": false, "alive": true }
  ],
  "summary": {
    "start_x": 120.0, "start_y": 601.4,
    "final_x": 364.3, "final_y": 625.0,
    "jump_tick": 100, "landed_tick": 144, "apex_tick": 122,
    "apex_y": 491.75, "apex_height": 122.8,
    "air_time_ticks": 44, "horizontal_distance": 172.7,
    "max_speed": 698.6, "died_tick": null
  }
}
```

Сравнение: `trace_diff` печатает разницу summary-полей и максимальное
покадровое расхождение `x/y/vx/vy`.

## Синтетические сценарии

Rust-бенчмарк умеет добавлять объекты поверх уровня для проверки
масштабируемости:

- `--synthetic-memory N` — N монет (нагрузка на память);
- `--synthetic-solids N` — N платформ 48×16 (нагрузка на FOV и коллизии);
- `--seed S` — seed позиционирования.

Позиции генерируются детерминированным LCG (`scenario.rs`), поэтому один
seed даёт один и тот же сценарий в каждом прогоне. Godot-харнесс
`tests/scaling_trace.gd` использует тот же LCG, диапазоны и порядок объектов,
чтобы сцены совпадали по составу и расположению.

## Отчёт бенчмарка

Rust-раннер (`rust/crates/bench`) печатает JSON одной строкой (`--json`).
Godot-раннер должен печатать те же поля, чтобы отчёты можно было свести:

| Поле | Смысл |
| --- | --- |
| `engine` | `rust-sim` / `godot` |
| `scenario`, `mode` | имя сценария / режим |
| `level`, `level_name` | путь и имя уровня |
| `entities`, `coins`, `blocking` | состав сцены |
| `synthetic` | `{ memory, solids, seed }` |
| `memory` | `{ entries, candidates, visible, remembered, seen_cells, ... }` |
| `ticks`, `warmup`, `tick_rate` | параметры прогона |
| `tick_ms_p50`, `tick_ms_p95`, `tick_ms_max`, `tick_ms_mean` | время тика |
| `total_ms`, `ticks_per_sec` | пропускная способность |
| `rss_kb` | RSS процесса (Rust) |
| `static_memory_kb` | статическая память Godot (не RSS) |
| `gameplay` | `{ coins_taken, coins_total, deaths, goal_reached, spiders_alive }` |

Godot-харнесс дополнительно оставляет legacy-поля (`memory_probes`,
`fog_entries`, `seen_cells`), а `sky-compare` понимает и их. Сравнение:

```sh
cd rust
cargo run -p sky-bench --bin sky-compare -- rust.json godot.json --strict
```

## Правила сравнения

- Сравниваем **исходы и производительность**, а не побитовую физику:
  Godot и Rapier не дадут одинаковых траекторий.
- Внутри Rust-симуляции держим детерминизм: фиксированный тик, seeded RNG,
  однопоточная логика. Это нужно для регрессий, а не для сверки с Godot.
- Визуал сравниваем отдельно (скриншоты на фиксированных состояниях),
  не смешивая с perf-отчётом.

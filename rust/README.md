# Rust-версия Sky Hopper

> План, статус и handoff для новой сессии: **[PLAN.md](PLAN.md)**.

Активная реализация Sky Hopper: детерминированная симуляция, тысячи объектов,
туман войны, FOV-лучи, бенчмарки и рендер на macroquad. **Godot-версия
заморожена** и остаётся архивным снимком: её исходники и Godot-тесты больше
не обновляются, новые фичи и исправления идут только в Rust. Визуальные
параметры Rust (например, конус зрения 150° и дальность 600) считаются
эталонными для проекта и не обязаны совпадать с замороженным Godot.

## Статус: M6 + M2.5 + M7 + M8 + M9 (оружие, память, тени, UI, звук; Godot заморожен)

- `crates/sim` — engine-agnostic ядро: контракт `levels/*.json`,
  фиксированный тик 60 Гц на `bevy_ecs`, AABB-коллизии и движение игрока.
- `vision.rs` — 128 лучей конуса, DDA-обход spatial hash, стены и платформы
  обрезают свет.
- `crates/sim/src/fog.rs` — память объектов на spatial hash, накопительная сетка seen-клеток
  (4 px), бюджет раскрытия. Видимость проверяется по готовым FOV-лучам.
  Динамические записи (`DynamicMemory`) обновляют last-seen позицию для
  движущихся пауков: пока объект виден, память следует за ним; вне конуса
  замирает на последней видимой точке.
- `crates/sim/src/gameplay.rs` — портированные правила `coin.gd`/`spike.gd`/
  `spider.gd`/`goal.gd`: сбор монет, шипы, пауки (падение по лучу вниз,
  возврат на паутину), финиш, смерть с паузой и респавном, счётчики.
  Там же оружие из `laser.gd`/`fireball.gd`: hitscan-лазер (range 900,
  cooldown 0.22 s) и шаговый фаербол (760 px/s, взрыв 46 px).
  Порядок тика: движение → gameplay (монеты/пауки/оружие) → FOV → память.
- `InputFrame` содержит `shoot` и `weapon` (`none|laser|fireball`); старые
  replay читаются без изменений благодаря serde-default.
- `scenario.rs` — детерминированные синтетические монеты и платформы.
- `crates/bench` — replay, `--synthetic-memory`, `--synthetic-solids`,
  метрики тика и памяти, `--trace-out`.
- `crates/bench/src/bin/scaling.rs` — таблица прогонов 1k/5k/10k.
- Отчёт `sky-bench --json` содержит блок `gameplay`: `coins_taken`,
  `coins_total`, `deaths`, `goal_reached`, `spiders_alive`.
- `crates/bench/src/bin/trace_diff.rs` — сравнение траекторий Rust и Godot.
- `crates/bench/src/bin/compare.rs` (`sky-compare`) — нормализует отчёты
  Rust/Godot, печатает дельты и отношения, умеет `--json` и `--strict`.
- `rust/scripts/compare.sh` — запускает Rust-сценарии и, если Godot
  установлен, Godot-харнессы + `sky-compare` + `trace_diff`. Синтетические
  позиции в Godot-харнессе теперь используют тот же LCG, что и Rust.
- `crates/view` (`sky-view`) — окно 1280×720 на macroquad: ночное небо,
  уровень, игрок, камера с лимитами из `world.bounds`, FOV-оверлей по лучам,
  силуэты памяти и отладочная seen-сетка. Умеет играть replay и снимать
  детерминированный PNG на заданном тике.
- `crates/view/src/lighting.rs` — полноэкранные шейдеры света и FOV-маски.
  Шейдер мира считает ambient-ночь с вертикальным градиентом, факел-конус
  по 256 рендер-лучам (симуляция остаётся на 128), фонарь дома и кристалл
  пещеры; лучи лежат в 16-битной data-текстуре. Точечные источники кастуют
  512 лучей по кругу: статические — один раз при старте, фаербол/взрыв и
  лазер — каждый кадр. Тени мягкие: penumbra растёт с расстоянием. Факел
  мерцает и меняет оттенок к краю конуса, фонарь/кристалл слегка пульсируют.
  Emissive-ореолы вокруг источников и монет дают bloom-lite, виньетка
  затемняет края, dithering убирает бандинг. Небо светом не подсвечивается —
  как отдельный `CanvasLayer` в Godot; внутри `cave_tunnel` лунный ambient
  выключен.
- Подземная пещера между двумя ямами первого уровня: пол, стены и ступени —
  обычные платформы, `cave_tunnel` рисует скальный фон, `drip` задаёт капель.
  Капли видны в конусе зрения, а их синтезированный звук затухает по
  расстоянию (полная громкость у источника, тишина на радиусе). Godot-версия
  повторяет это в `pit_cave.tscn` и `drip.tscn`.
- FOV-маска — полноэкранный фрагментный шейдер: мягкий угловой край,
  6-пиксельный радиальный переход у стены и небольшой ореол вокруг героя.
- UI (`M8`): стартовое меню, панель победы со статистикой, затемнение при
  смерти и возврат в меню по Esc. `S` в меню открывает настройки: FPS cap
  (по умолчанию 60), качество Low/Medium/High, vision/memory и fullscreen.
  Настройки сохраняются в `$XDG_CONFIG_HOME/sky-hopper/settings.ini`.
  `--overlay menu|win|settings` снимает соответствующий экран
  детерминированно. Текст английский — у дефолтного шрифта macroquad нет
  кириллицы.
- Звук (`M9`): `audio.rs` синтезирует 7 коротких WAV в памяти (coin, jump,
  laser, fireball, explosion, hurt, win) и проигрывает их через `pw-play`
  или `aplay`. Сборка не зависит от ALSA/CPAL; без плеера игра молчит.
  `--sfx-test` проигрывает все тоны, `--no-audio` выключает звук.
- Тесты: `contract.rs`, `movement.rs`, `vision_fog.rs` (raycast,
  128 лучей, память непроходимых объектов, стирание собранной монеты,
  синтетические сценарии), `pit_cave.rs`, `gameplay.rs`, `weapons.rs`,
  `editor_contract.rs`, `level_features.rs`, плюс unit-тесты симуляции редактора,
  камеры/аргументов/оверлея/кривых света и UI редактора в `crates/view`.

Пока нет: динамического изменения света, музыки и полноценного позиционного
звука (капли затухают по расстоянию, но без стерео-панорамирования).
Монеты, шипы, пауки, финиш, оружие, тени точечных источников, меню, экран
победы и синтезированные звуки уже работают; HUD показывает
`coins/deaths/spiders/weapon/state`.

## Сравнение с Godot

**Godot-версия заморожена**, поэтому сверка с ней больше не является эталоном
приёмки: новые фичи и регрессии проверяются тестами Rust. Инфраструктура M4
(`sky-compare`, `rust/scripts/compare.sh`, Godot-харнессы и выровненный LCG в
`tests/scaling_trace.gd`) сохранена для архивных прогонов, когда движок
доступен.

Когда Godot появится:

1. Запустить `GODOT=/path/to/godot rust/scripts/compare.sh`.
2. Скрипт прогонит memory 1k/5k/10k при solids=1000, сравнит отчёты и
   траектории движения.
3. Свести итоговую таблицу в этот README или отдельный документ.
4. Сравнить скриншоты `sky-view --screenshot` с кадрами Godot на тех же тиках.

### Автосравнение (M4)

```sh
cd rust
# Собрать и прогнать только Rust-сторону; отчёты в /tmp/sky-compare
./scripts/compare.sh

# Когда Godot доступен
GODOT=/path/to/godot ./scripts/compare.sh

# Сравнить два уже готовых отчёта
cargo run -p sky-bench --bin sky-compare -- \
  /tmp/sky-compare/rust_m5000_s1000.json \
  /tmp/sky-compare/godot_m5000_s1000.json --strict
```

`sky-compare` показывает `rust`, `godot`, `delta` и `ratio` для общих
метрик. `--strict` завершается ошибкой, если сценарии отличаются
(например, разное число memory/solids/ticks/seed). Методики замера всё ещё
разные: Rust меряет тик симуляции, Godot — полный физический кадр.

## Масштабирование (M2)

Release-сборка, 600 тиков, replay `jump_right`, эта машина. Время — один
тик симуляции в миллисекундах (бюджет 60 Гц — 16.7 ms).

| memory | solids | entries | p50 ms | p95 ms |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 0 | 39 | 0.069 | 0.247 |
| 1 000 | 0 | 1 039 | 0.244 | 0.487 |
| 5 000 | 0 | 5 039 | 0.968 | 1.633 |
| 10 000 | 0 | 10 039 | 1.841 | 3.015 |
| 0 | 1 000 | 1 039 | 0.140 | 0.327 |
| 0 | 5 000 | 5 039 | 0.444 | 0.663 |
| 1 000 | 1 000 | 2 039 | 0.275 | 0.524 |
| 5 000 | 1 000 | 6 039 | 0.888 | 1.584 |
| 10 000 | 1 000 | 11 039 | 1.655 | 2.798 |

Первый проход намеренно простой (reset видимости O(N), проверка сэмплов
по лучам). Уже видно, что память и FOV масштабируются линейно и 10k+1k
укладываются в бюджет кадра с запасом. Следующие оптимизации — батчинг
LOS, кэш видимости и более точная семантика движущихся объектов.

```sh
cd rust
# Полная таблица 1k/5k/10k по умолчанию
cargo run --release -p sky-bench --bin scaling
# Только память и только FOV
cargo run --release -p sky-bench --bin scaling -- --counts 0,1000,5000,10000 --solids 0
cargo run --release -p sky-bench --bin scaling -- --counts 0 --solids 5000
# Один прогон через основной бенчмарк
cargo run -p sky-bench -- --replay ../levels/replays/jump_right.json \
  --synthetic-memory 5000 --synthetic-solids 1000 --json
```

Godot-сторона (полный физический кадр, не только тик симуляции):

```sh
godot --headless --path . --script tests/scaling_trace.gd -- \
  --memory 5000 --solids 1000 --ticks 300 --out /tmp/godot_scaling.json
```

## Рендер (M3/M3.5)

```sh
cd rust
# Интерактивное окно 1280×720 (клавиши или replay)
cargo run -p sky-view
cargo run -p sky-view -- --replay ../levels/replays/jump_right.json

# Детерминированный кадр для сравнения с Godot
cargo run -p sky-view -- --replay ../levels/replays/jump_right.json \
  --screenshot /tmp/rust_view.png --at-tick 140

# Кадры у дома и пещеры (спавн можно переопределить)
cargo run -p sky-view -- --spawn 2700,600 --screenshot /tmp/house.png --at-tick 30
cargo run -p sky-view -- --spawn 3470,600 --screenshot /tmp/cave.png --at-tick 30

# Снять меню, настройки или экран победы для проверки/сравнения
cargo run -p sky-view -- --screenshot /tmp/menu.png --overlay menu
cargo run -p sky-view -- --screenshot /tmp/settings.png --overlay settings
cargo run -p sky-view -- --screenshot /tmp/win.png --overlay win

# Проверить звук / выключить его
cargo run -p sky-view -- --sfx-test
cargo run -p sky-view -- --no-audio

# Отладка слоёв
cargo run -p sky-view -- --seen-grid --no-memory
cargo run -p sky-view -- --no-vision
```

Управление: в меню `Enter/Space` — играть, `S` — настройки, `Esc` — выход.
В настройках `Up/Down` — выбор, `Left/Right` — изменение, `Esc` — назад.
В игре `A/D` или стрелки — движение, `Space/W/Up` — прыжок, мышь — прицел
конуса, `1`/`2` — лазер/фаербол (повторно убирает), `E`/ЛКМ — стрельба,
`T` — спрятать/достать факел, `F` — FOV-оверлей, `M` — память, `G` — seen-сетка, `R` — рестарт,
`F11` — fullscreen, `Esc` — меню, `F12` — скриншот в `/tmp/sky-hopper-view.png`.

Настройки хранятся в `$XDG_CONFIG_HOME/sky-hopper/settings.ini` (или
`~/.config/sky-hopper/settings.ini`). Ограничение кадров по умолчанию —
**60 FPS**; в меню можно выбрать 30/60/90/120/Unlimited и качество
Low/Medium/High (качество управляет ореолами, виньеткой, контактными тенями
и динамическим светом оружия).

Скриншот снимается после одного «осадочного» тика и `--at-tick N` шагов
replay, поэтому `--at-tick 140` соответствует состоянию `sim.tick == 141`.
`--spawn X,Y` подменяет точку появления игрока (удобно для кадров у дома и
пещеры). Кадр сохраняется в физическом разрешении 1280×720. На HiDPI-дисплеях
macroquad отдаёт логический viewport меньше кадра; `sky-view` пересчитывает
масштаб, чтобы видимая область мира и UI совпадали с Godot (zoom 1.1).

Свет: полноэкранные GLSL-шейдеры считают ambient, факел и точечные
источники на каждый фрагмент в полном разрешении. Факел использует 256
рендер-лучей (симуляция остаётся на 128) и range 520; лучи упакованы в
16-битную data-текстуру. Небо и параллакс-слои светом не подсвечиваются
(в Godot это отдельные `CanvasLayer`). Фонарь дома и кристалл пещеры
включаются после того, как дом/пещера попадали в память; их 512-лучевые
shadow fan'ы запекаются при старте. FOV-маска — отдельный полноэкранный
проход поверх мира. Тучи дрейфуют по небу и, закрывая луну, приглушают
лунный ambient: мир и небо темнеют, пока луна снова не покажется.

Для замера кадра есть `--bench N`: он печатает `sim`, `draw` и `present`
отдельно. `SKY_VIEW_NO_VSYNC=1` отключает vsync, чтобы увидеть запас по FPS.

Скриншотам нужен графический контекст (X11/Wayland/GL). В текущем окружении
это работает; в полностью headless CI потребуется `xvfb-run` или аналог.

## Запуск

Нужен Rust 1.95+ (проверено на 1.98).

```sh
cd rust
cargo test
cargo run -p sky-bench -- --json
cargo run -p sky-bench -- --ticks 20000 --scenario empty-tick
cargo run -p sky-bench -- --replay ../levels/replays/jump_right.json --json
cargo run -p sky-bench -- --replay ../levels/replays/jump_right.json \
  --trace-out /tmp/rust_trace.json --json
cargo run -p sky-bench -- --help
```

## Сверка с Godot

> Сейчас сравнение отложено: Godot не установлен. Скриншоты Rust-версии можно
> снимать уже сейчас, а Godot-кадры — когда движок появится.

Снять траекторию реального игрока в Godot (из корня проекта):

```sh
godot --headless --path . --script tests/movement_trace.gd -- \
  --replay res://levels/replays/jump_right.json --out /tmp/godot_trace.json
```

Сравнить её с Rust-трассировкой:

```sh
cd rust
cargo run -p sky-bench --bin trace_diff -- \
  /tmp/rust_trace.json /tmp/godot_trace.json
```

`trace_diff` печатает разницу summary-полей (`apex_height`,
`air_time_ticks`, `horizontal_distance`, `final_x/y`, ...) и максимальное
покадровое расхождение `x/y/vx/vy`. Физика Godot и наш AABB-решатель не
обязаны совпадать бит-в-бит; ориентир — близость чисел.

Если `cargo` не в `PATH`, используйте полный путь к toolchain. Важно:
`cargo` ищет `rustc`/`cargo-fmt`/`cargo-clippy` в `PATH`, поэтому надёжнее
добавить в `PATH` весь каталог `bin`, а не вызывать только `cargo`:

```sh
export PATH=/home/andrey/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:$PATH
cargo test
```

## Структура

```text
rust/
  Cargo.toml              — workspace
  crates/sim/             — sky-sim
    src/level.rs          — десериализация levels/*.json
    src/spatial.rs        — spatial hash + DDA-луч
    src/world.rs          — статические AABB и raycast
    src/player.rs         — движение, coyote/jump buffer, коллизии
    src/gameplay.rs       — монеты, шипы, пауки, финиш, оружие, смерть/респавн
    src/drips.rs          — периодические капли и их состояние
    src/editor.rs         — модель редактора общего JSON
    src/geometry.rs       — AABB и пересечения лучей
    src/vision.rs         — 128 лучей конуса
    src/fog.rs            — память, seen-сетка, бюджет раскрытия
    src/scenario.rs       — синтетические объекты для нагрузки
    src/input.rs          — InputFrame
    src/replay.rs         — replay ввода и курсор
    src/trace.rs          — покадровая трасса и summary
    src/sim.rs            — World + Schedule + фиксированный тик
    tests/contract.rs     — сверка контракта с замороженной Godot-сценой
    tests/editor_contract.rs — меню и сохранение общего JSON
    tests/pit_cave.rs     — пещера между ямами, капли
    tests/movement.rs     — падение, разгон, прыжок, replay
    tests/vision_fog.rs   — FOV, память, синтетика
    tests/gameplay.rs     — монеты, шипы/респавн, паук, финиш
    tests/weapons.rs      — лазер, блокировка лучом, фаербол, кулдаун
    tests/memory_dynamic.rs — память движущегося паука (last-seen)
    tests/performance_level.rs — полигон нагрузки level13
  crates/bench/           — sky-bench
    src/main.rs           — метрики и трассы
    src/bin/scaling.rs    — таблица 1k/5k/10k
    src/bin/trace_diff.rs — diff Rust/Godot траекторий
    src/bin/compare.rs    — sky-compare: нормализация отчётов
  scripts/compare.sh      — прогон Rust (и Godot, если есть)
  crates/view/            — sky-view (macroquad)
    src/main.rs           — цикл, replay/клавиатура, скриншоты
    src/camera.rs         — world/screen, лимиты из world.bounds, HiDPI-масштаб
    src/editor_ui.rs      — ввод и отрисовка редактора
    src/draw.rs           — небо, уровень, игрок, память, HUD
    src/lighting.rs       — GPU-шейдеры света/FOV и data-текстура лучей
    src/audio.rs          — синтез WAV и событийные звуки
    src/settings.rs       — настройки, FPS cap и качество
    src/args.rs           — CLI
levels/
  index.json              — общий список меню
  level1.json             — общий контент (источник правды)
  level2.json             — пещерный уровень
  replays/jump_right.json — общий сценарий ввода
  README.md               — схема уровня, replay и трассы
tests/                    — архивные Godot-харнессы (версия заморожена)
  movement_trace.gd       — снятие траектории для сравнения
  scaling_trace.gd        — харнесс нагрузки
```

## План

- **M0** — контракт, workspace, пустой тик, метрики. ✅
- **M1** — игрок и платформы, replay ввода, сверка прыжка с Godot. ✅
- **M2** — FOV-лучи и fog-memory на spatial hash, сценарии 1k/5k/10k. ✅
- **M3** — рендер macroquad: окно, камера, уровень, игрок, FOV, память. ✅
- **M3.5** — свет и FOV: ночной тинт, карта освещения, факел/фонарь/кристалл,
  мягкие края и ореол. ✅
- **M4** — автосравнение: `sky-compare`, общие поля отчёта, `scripts/compare.sh`,
  выровненный LCG. ✅ (фактический прогон Godot — когда движок появится)
- **M5** — игровые сущности: монеты, шипы, пауки, финиш, смерть/респавн,
  блок `gameplay` в отчёте, динамическая отрисовка. ✅
- **M6** — оружие: лазер/фаербол, кулдауны, убийство паука, отрисовка
  лучей/снарядов/взрывов, управление `1`/`2`/ЛКМ. ✅
- **M2.5** — динамическая память движущихся пауков (last-seen). ✅
- **M7** — тени точечных источников: 256 кольцевых лучей, обрезка стенами
  и потолком для фонаря дома и кристалла пещеры. ✅
- **M8** — меню и экран победы: состояние `Menu`/`Playing`, панель со
  статистикой, затемнение смерти, `--overlay menu|win`. ✅
- **M9** — синтезированный звук: 7 тонов из WAV в памяти, вывод через
  `pw-play`/`aplay`, `--sfx-test` и `--no-audio`. ✅
- **Дальше** — полировка Rust-версии; Godot-версия заморожена и сравнение с
  ней не блокирует работу.

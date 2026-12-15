# Иллюстрации лора

Картинки в этой папке существуют только для лора. В игре они не
используются: визуалы Godot рисуются кодом (`_draw()`), внешних арт-ассетов
нет.

Все изображения детерминированные и генерируются скриптами без нейросетей.
Источник лежит рядом с PNG, поэтому любую картинку можно пересобрать и
отредактировать.

## Индекс

| Файл | Что изображено | Источник | Статус |
| --- | --- | --- | --- |
| [valley-map.png](valley-map.png) | Карта-разрез Долины Тихой Луны: стены, брод, Слеза, слои Глубины | [render.py](render.py) | `черновик` |
| [race-portraits.png](race-portraits.png) | Шесть портретов народов долины | [race_poster.py](race_poster.py) | `черновик` |
| [race-portraits-old.png](race-portraits-old.png) | Портреты народов: старый вариант | [races.py](races.py) | `черновик` |
| [bestiary.png](bestiary.png) | Постер бестиария: черви, крысы, пауки и змеи | [bestiary_poster.py](bestiary_poster.py) | `черновик` |
| [bestiary-old.png](bestiary-old.png) | Постер бестиария: старый вариант | [bestiary.py](bestiary.py) | `черновик` |
| [cave-worms.png](cave-worms.png) | Глубинные черви: Червоточина, Слеза, То, Что Точит | [cave_worms.py](cave_worms.py) | `черновик` |
| [cave-worms-old.png](cave-worms-old.png) | Глубинные черви: старый вариант | [bestiary.py](bestiary.py) | `черновик` |
| [rats.png](rats.png) | Крысы: Низкий рынок и глубинные крысы | [rats.py](rats.py) | `черновик` |
| [rats-old.png](rats-old.png) | Крысы: старый вариант иллюстрации | [bestiary.py](bestiary.py) | `черновик` |
| [spiders.png](spiders.png) | Пещерный прядильщик, Ткацкие залы и лунная нить | [spiders.py](spiders.py) | `черновик` |
| [spiders-old.png](spiders-old.png) | Пещерный прядильщик: старый вариант | [bestiary.py](bestiary.py) | `черновик` |
| [snakes.png](snakes.png) | Печные змеи у Печи Сердца в Карн-Думе | [snakes.py](snakes.py) | `черновик` |
| [snakes-old.png](snakes-old.png) | Печные змеи: старый вариант | [bestiary.py](bestiary.py) | `черновик` |
| [races/humans.png](races/humans.png) | Люди: капюшон, красный шарф, два знака-пропуска | [humans.py](humans.py) | `черновик` |
| [races/humans-old.png](races/humans-old.png) | Люди: старый вариант | [races.py](races.py) | `черновик` |
| [races/elves.png](races/elves.png) | Эльфы: лунный диск, длинные уши, серебристые волосы | [elves.py](elves.py) | `черновик` |
| [races/elves-old.png](races/elves-old.png) | Эльфы: старый вариант | [races.py](races.py) | `черновик` |
| [races/dwarves.png](races/dwarves.png) | Гномы: фартук, борода с кольцами, тяжёлые брови | [dwarves.py](dwarves.py) | `черновик` |
| [races/dwarves-old.png](races/dwarves-old.png) | Гномы: старый вариант | [races.py](races.py) | `черновик` |
| [races/goblins.png](races/goblins.png) | Гоблины: большие уши, острые зубы, эхо-рожок | [goblins.py](goblins.py) | `черновик` |
| [races/goblins-old.png](races/goblins-old.png) | Гоблины: старый вариант | [races.py](races.py) | `черновик` |
| [races/trolls.png](races/trolls.png) | Тролли: каменная кожа, лишайник, клыки | [trolls.py](trolls.py) | `черновик` |
| [races/trolls-old.png](races/trolls-old.png) | Тролли: старый вариант | [races.py](races.py) | `черновик` |
| [races/ratfolk.png](races/ratfolk.png) | Крысолюди: морда, усы, костяные бирки | [ratfolk.py](ratfolk.py) | `черновик` |
| [races/ratfolk-old.png](races/ratfolk-old.png) | Крысолюди: старый вариант | [races.py](races.py) | `черновик` |

## Перегенерация

Из корня проекта:

```sh
python3 lore/illustrations/render.py
```

Нужен `Pillow` и шрифты DejaVu. Сеть не используется. Вывод детерминирован:
повторный запуск даёт тот же файл.

Новые портреты народов и общий постер пересобираются так:

```sh
python3 lore/illustrations/humans.py
python3 lore/illustrations/elves.py
python3 lore/illustrations/dwarves.py
python3 lore/illustrations/goblins.py
python3 lore/illustrations/trolls.py
python3 lore/illustrations/ratfolk.py
python3 lore/illustrations/race_poster.py
```

`race_poster.py` собирает `race-portraits.png` из шести новых карточек.
Общие помощники лежат в `race_common.py`, `lore_style.py` и `rats.py`.

Старые портреты пересобираются отдельно:

```sh
python3 lore/illustrations/races.py
```

Скрипт пишет `race-portraits-old.png` и старые карточки `races/*-old.png`.

Новые карточки бестиария и общий постер пересобираются так:

```sh
python3 lore/illustrations/rats.py
python3 lore/illustrations/cave_worms.py
python3 lore/illustrations/spiders.py
python3 lore/illustrations/snakes.py
python3 lore/illustrations/bestiary_poster.py
```

`bestiary_poster.py` собирает `bestiary.png` из четырёх новых карточек.
Общие примитивы стиля лежат в `rats.py` и `lore_style.py`.

Старый вариант бестиария пересобирается отдельно:

```sh
python3 lore/illustrations/bestiary.py
```

Он пишет `bestiary-old.png` и старые карточки `cave-worms-old.png`,
`rats-old.png`, `spiders-old.png` и `snakes-old.png`.

## Правила

- Подписи на картинках берутся из текста лора и [glossary.md](../glossary.md).
  Картинка не вводит новых имён.
- Стиль: приглушённая палитра, схематичность, без фотореализма и реальных
  символов.
- Статус картинки (`черновик`/`канон`) указывается в таблице выше.

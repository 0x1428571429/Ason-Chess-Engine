# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
[繁體中文](zh-Hant.md) ·
[Español](es.md) ·
[Français](fr.md) ·
[Deutsch](de.md) ·
[Italiano](it.md) ·
[Português](pt.md) ·
**Русский** ·
[Українська](uk.md) ·
[Polski](pl.md) ·
[Nederlands](nl.md) ·
[Svenska](sv.md) ·
[Čeština](cs.md) ·
[Magyar](hu.md) ·
[Română](ro.md) ·
[Ελληνικά](el.md) ·
[Türkçe](tr.md) ·
[العربية](ar.md) ·
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

## Аннотация

Ason-Chess-Engine — программный модуль с открытым исходным кодом для жеребьёвки шахматных турниров. Он реализует голландскую систему ФИДЕ (C.04.3) и определяет пары и цвета каждого тура. Модуль не предназначен для игры в шахматы.

## 1. Основные характеристики

- **Точная оптимизация.** Критерии голландской системы в официальном порядке приоритета кодируются в едином весе для каждой возможной пары. Жеребьёвка тура определяется паросочетанием максимального веса, которое вычисляется инкрементальным вариантом алгоритма Эдмондса.
- **Переносимость.** Написан на Rust, без внешних зависимостей. Один и тот же код работает в настольных приложениях и, после компиляции в WebAssembly, в браузерах. Все вычисления выполняются локально; сервер не требуется.
- **Правила турниров.** Поддерживаются бакинское ускорение, отсутствия, пропуски туров, запрещённые пары и настраиваемые системы очков, например 3/1/0.
- **Детерминированность и безопасность.** Одинаковые входные данные всегда дают одинаковую жеребьёвку. Библиотека не содержит unsafe-кода и не обрабатывает имена игроков.
- **Поддержка судьи.** Для проверки выводятся цветовое предпочтение и флоаты каждого игрока; формируются данные TRF для других программ жеребьёвки.
- **Лицензия.** Apache License 2.0, допускающая коммерческое использование.

## 2. Производительность

Сравнение с bbpPairings проведено на MacBook с процессором Apple: 49 туров, от 64 до 2000 игроков. Пары совпали во всех 49 турах, и в каждом из них данный модуль работал быстрее. Для самого медленного тура при каждом числе игроков ускорение составило от 2.6 до 8.3 раза.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Время на тур при 1000 игроках, в секундах" width="840">
</picture>

*Рисунок 1. Время на тур при 1000 игроках, в секундах*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Общее время жеребьёвки турнира из 11 туров при 1000 игроках" width="840">
</picture>

*Рисунок 2. Общее время жеребьёвки турнира из 11 туров при 1000 игроках*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Ускорение относительно bbpPairings в самом медленном туре, по числу игроков" width="840">
</picture>

*Рисунок 3. Ускорение относительно bbpPairings в самом медленном туре, по числу игроков*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Ускорение относительно bbpPairings в первом туре, по числу игроков" width="840">
</picture>

*Рисунок 4. Ускорение относительно bbpPairings в первом туре, по числу игроков*

## 3. Проверка

- **Сравнение с bbpPairings**, модулем на C++ с открытым исходным кодом, с которого портирован данный модуль: 4000 смоделированных турниров, 25381 тур; все пары и цвета совпали.
- **Опубликованные тесты**: пройдены все тесты голландской системы, распространяемые с bbpPairings.
- **Независимая проверка**: 1935 случайно сгенерированных турниров, 15482 тура, проверены программой контроля из bbpPairings; расхождений не выявлено.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Доля туров с одинаковыми парами: сравнение с bbpPairings (слева) и его программа контроля (справа)" width="840">
</picture>

*Рисунок 5. Доля туров с одинаковыми парами: сравнение с bbpPairings (слева) и его программа контроля (справа)*

Данный модуль не одобрен и не сертифицирован ФИДЕ.

## Литература

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Полная документация (на английском языке)](../../README.md)

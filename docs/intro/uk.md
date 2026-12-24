# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
[繁體中文](zh-Hant.md) ·
[Español](es.md) ·
[Français](fr.md) ·
[Deutsch](de.md) ·
[Italiano](it.md) ·
[Português](pt.md) ·
[Русский](ru.md) ·
**Українська** ·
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

## Анотація

Ason-Chess-Engine — програмний модуль з відкритим кодом для жеребкування шахових турнірів. Він реалізує голландську систему ФІДЕ (C.04.3) і визначає пари та кольори кожного туру. Модуль не призначений для гри в шахи.

## 1. Основні характеристики

- **Точна оптимізація.** Критерії голландської системи в офіційному порядку пріоритету кодуються в єдиній вазі для кожної можливої пари. Жеребкування туру визначається паросполученням максимальної ваги, яке обчислюється інкрементальним варіантом алгоритму Едмондса.
- **Переносність.** Написаний мовою Rust, без зовнішніх залежностей. Той самий код працює в настільних застосунках і, після компіляції у WebAssembly, у браузерах. Усі обчислення виконуються локально; сервер не потрібен.
- **Правила турнірів.** Підтримуються бакинське прискорення, відсутності, пропуски турів, заборонені пари та налаштовувані системи очок, наприклад 3/1/0.
- **Детермінованість і безпека.** Однакові вхідні дані завжди дають однакове жеребкування. Бібліотека не містить unsafe-коду й не обробляє імен гравців.
- **Підтримка судді.** Для перевірки виводяться колірна перевага та флоати кожного гравця; формуються дані TRF для інших програм жеребкування.
- **Ліцензія.** Apache License 2.0, що дозволяє комерційне використання.

## 2. Продуктивність

Порівняння з bbpPairings проведено на MacBook із процесором Apple: 49 турів, від 64 до 2000 гравців. Пари збіглися в усіх 49 турах, і в кожному з них цей модуль працював швидше. Для найповільнішого туру за кожної кількості гравців прискорення становило від 2.6 до 8.3 раза.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Час на тур для 1000 гравців, у секундах" width="840">
</picture>

*Рисунок 1. Час на тур для 1000 гравців, у секундах*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Загальний час жеребкування турніру з 11 турів для 1000 гравців" width="840">
</picture>

*Рисунок 2. Загальний час жеребкування турніру з 11 турів для 1000 гравців*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Прискорення відносно bbpPairings у найповільнішому турі, за кількістю гравців" width="840">
</picture>

*Рисунок 3. Прискорення відносно bbpPairings у найповільнішому турі, за кількістю гравців*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Прискорення відносно bbpPairings у першому турі, за кількістю гравців" width="840">
</picture>

*Рисунок 4. Прискорення відносно bbpPairings у першому турі, за кількістю гравців*

## 3. Перевірка

- **Порівняння з bbpPairings**, модулем на C++ з відкритим кодом, з якого портовано цей модуль: 4000 змодельованих турнірів, 25381 тур; усі пари й кольори збіглися.
- **Опубліковані тести**: пройдено всі тести голландської системи, що поширюються з bbpPairings.
- **Незалежна перевірка**: 1935 випадково згенерованих турнірів, 15482 тури, перевірено програмою контролю з bbpPairings; розбіжностей не виявлено.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Частка турів з однаковими парами: порівняння з bbpPairings (ліворуч) та його програма контролю (праворуч)" width="840">
</picture>

*Рисунок 5. Частка турів з однаковими парами: порівняння з bbpPairings (ліворуч) та його програма контролю (праворуч)*

Цей модуль не схвалений і не сертифікований ФІДЕ.

## Література

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Повна документація (англійською мовою)](../../README.md)

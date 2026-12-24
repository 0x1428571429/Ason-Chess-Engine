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
[Українська](uk.md) ·
**Polski** ·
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

Silnik open source kojarzący turnieje szachowe według holenderskiego systemu szwajcarskiego FIDE. Decyduje, kto z kim gra; sam nie gra w szachy.

## Co jest jego siłą

- **Dokładne optimum, a nie próby i błędy.** Kryteria systemu holenderskiego są zapisane, w oficjalnej kolejności ważności, w jednej wadze dla każdej możliwej pary; skojarzenie o największej wadze daje najlepszą rundę.
- **Szybki.** Przyrostowy algorytm Edmondsa kontynuuje od poprzedniego rozwiązania, zamiast zaczynać od nowa. W naszych pomiarach najwolniejsza runda była 2.6 do 8 razy szybsza niż w bbpPairings: 5.9 s wobec 49 s przy 1000 graczy.
- **Szybszy w każdej rundzie.** Szybszy we wszystkich 49 zmierzonych rundach, zawsze z identycznymi parami; w pierwszej rundzie nawet 39 razy szybszy.
- **Działa wszędzie.** Czysty Rust, bez zależności. Ten sam kod działa w programach na komputer i, jako WebAssembly, w przeglądarce. Wszystko jest liczone lokalnie, bez serwera.
- **Do prawdziwych turniejów.** Przyspieszenie Baku, nieobecności, wolne losy, zakazane pary i systemy punktacji takie jak 3/1/0.
- **Niezawodny.** Te same dane zawsze dają to samo kojarzenie. Biblioteka nie zawiera kodu unsafe i nigdy nie widzi nazwisk graczy.
- **Pomaga sędziemu.** Podaje preferencję koloru i spływy każdego gracza do sprawdzenia oraz zapisuje dane TRF czytane przez inne programy.
- **Wolny w użyciu.** Apache 2.0, także w produktach komercyjnych. Testowany automatycznie w systemach Linux, macOS i Windows.

**Sekundy na rundę przy 1000 graczy (mniej znaczy lepiej)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Sekundy na rundę przy 1000 graczy (mniej znaczy lepiej)" width="840">
</picture>

**Cały turniej, 11 rund z 1000 graczy: łączny czas kojarzenia**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Cały turniej, 11 rund z 1000 graczy: łączny czas kojarzenia" width="840">
</picture>

**Najwolniejsza runda: ile razy szybciej niż bbpPairings, według liczby graczy**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Najwolniejsza runda: ile razy szybciej niż bbpPairings, według liczby graczy" width="840">
</picture>

**Pierwsza runda: ile razy szybciej niż bbpPairings, według liczby graczy**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Pierwsza runda: ile razy szybciej niż bbpPairings, według liczby graczy" width="840">
</picture>

## Z czym jest porównywany w testach

- **bbpPairings**, silnik C++ open source, z którego został przeniesiony: 4000 symulowanych turniejów, 25381 rund, wszystkie pary i kolory identyczne.
- **Przypadki testowe systemu holenderskiego opublikowane z bbpPairings**: wszystkie zaliczone.
- **Niezależny program sprawdzający z bbpPairings**: 1935 losowych turniejów, 15482 rundy, żadnych różnic.

**Rundy z identycznymi parami: w porównaniu z bbpPairings (po lewej), według jego niezależnego programu sprawdzającego (po prawej)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Rundy z identycznymi parami: w porównaniu z bbpPairings (po lewej), według jego niezależnego programu sprawdzającego (po prawej)" width="840">
</picture>

Nie jest zatwierdzony ani certyfikowany przez FIDE.

[Pełna dokumentacja (po angielsku)](../../README.md)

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
- **Działa wszędzie.** Czysty Rust, bez zależności. Ten sam kod działa w programach na komputer i, jako WebAssembly, w przeglądarce. Wszystko jest liczone lokalnie, bez serwera.
- **Do prawdziwych turniejów.** Przyspieszenie Baku, nieobecności, wolne losy, zakazane pary i systemy punktacji takie jak 3/1/0.

```mermaid
%%{init: {"theme": "base", "themeVariables": {"xyChart": {"backgroundColor": "#ffffff", "plotColorPalette": "#6cb6ff"}}, "xyChart": {"showDataLabel": true, "width": 700, "height": 280}}}%%
xychart-beta
  title "bbpPairings ÷ Ason-Chess-Engine"
  x-axis ["64", "128", "250", "500", "1000", "2000"]
  y-axis "×" 0 --> 10
  bar [2.6, 3.2, 3.4, 3.2, 8.3, 3.7]
```

```mermaid
%%{init: {"theme": "base", "themeVariables": {"xyChart": {"backgroundColor": "#ffffff", "plotColorPalette": "#6cb6ff"}}, "xyChart": {"showDataLabel": true, "width": 700, "height": 280}}}%%
xychart-beta horizontal
  title "1000"
  x-axis ["Ason-Chess-Engine", "bbpPairings"]
  y-axis "s" 0 --> 55
  bar [5.9, 48.9]
```

## Z czym jest porównywany w testach

- **bbpPairings**, silnik C++ open source, z którego został przeniesiony: 4000 symulowanych turniejów, 25381 rund, wszystkie pary i kolory identyczne.
- **Przypadki testowe systemu holenderskiego opublikowane z bbpPairings**: wszystkie zaliczone.
- **Niezależny program sprawdzający z bbpPairings**: 1935 losowych turniejów, 15482 rundy, żadnych różnic.

Nie jest zatwierdzony ani certyfikowany przez FIDE.

[Pełna dokumentacja (po angielsku)](../../README.md)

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

## Streszczenie

Ason-Chess-Engine to silnik kojarzeń o otwartym kodzie źródłowym przeznaczony dla turniejów szachowych. Realizuje system holenderski FIDE (C.04.3) i wyznacza pary oraz kolory w każdej rundzie. Nie jest silnikiem grającym w szachy.

## 1. Właściwości

- **Dokładna optymalizacja.** Kryteria systemu holenderskiego są kodowane, w oficjalnej kolejności ważności, w jednej wadze dla każdej możliwej pary. Kojarzenie rundy wyznacza skojarzenie o maksymalnej wadze, obliczane przyrostową odmianą algorytmu Edmondsa.
- **Przenośność.** Napisany w języku Rust, bez zewnętrznych zależności. Ten sam kod działa w aplikacjach desktopowych oraz, po kompilacji do WebAssembly, w przeglądarkach. Wszystkie obliczenia są wykonywane lokalnie; serwer nie jest wymagany.
- **Przepisy turniejowe.** Obsługuje przyspieszenie Baku, nieobecności, wolne losy, zakazane pary oraz konfigurowalne systemy punktacji, takie jak 3/1/0.
- **Determinizm i bezpieczeństwo.** Te same dane zawsze dają te same kojarzenia. Biblioteka nie zawiera kodu unsafe i nie przetwarza nazwisk graczy.
- **Wsparcie dla sędziego.** Podaje preferencję koloru i spływy każdego gracza do weryfikacji oraz tworzy dane TRF dla innych programów kojarzących.
- **Licencja.** Apache License 2.0, zezwalająca na użytek komercyjny.

## 2. Wydajność

Porównanie z bbpPairings na maszynie wirtualnej Linux x86-64 (Intel Xeon, 2.1 GHz, używany jeden rdzeń) w 51 rundach przy liczbie graczy od 64 do 2000 (dla 2000 pierwsze 4 rundy). Kojarzenia były identyczne we wszystkich 51 rundach, a ten silnik był szybszy w każdej z nich. W najwolniejszej rundzie dla każdej wielkości przyspieszenie wyniosło od 2.9 do 7.3. Szczytowe zużycie pamięci było mniejsze przy każdej wielkości: 19.7 MB wobec 129.9 MB dla 1000 graczy oraz 58.8 MB wobec 335.7 MB dla 2000.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Czas rundy przy 1000 graczy, w sekundach" width="840">
</picture>

*Rysunek 1. Czas rundy przy 1000 graczy, w sekundach*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Łączny czas kojarzenia turnieju 11-rundowego z 1000 graczy" width="840">
</picture>

*Rysunek 2. Łączny czas kojarzenia turnieju 11-rundowego z 1000 graczy*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Przyspieszenie względem bbpPairings w najwolniejszej rundzie, według liczby graczy" width="840">
</picture>

*Rysunek 3. Przyspieszenie względem bbpPairings w najwolniejszej rundzie, według liczby graczy*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Przyspieszenie względem bbpPairings w pierwszej rundzie, według liczby graczy" width="840">
</picture>

*Rysunek 4. Przyspieszenie względem bbpPairings w pierwszej rundzie, według liczby graczy*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Szczytowe zużycie pamięci w MB według liczby graczy" width="840">
</picture>

*Rysunek 5. Szczytowe zużycie pamięci w MB według liczby graczy*

## 3. Weryfikacja

- **Porównanie z bbpPairings**, silnikiem C++ o otwartym kodzie, z którego przeniesiono ten silnik: 9999 symulowanych turniejów, 63538 rund; wszystkie pary i kolory identyczne.
- **Opublikowane przypadki testowe**: 498 przypadków z oczekiwanym kojarzeniem; 486 (do 12 graczy) sprawdzono programem kontroli przepisów i bbpPairings, a 12 większych — względem bbpPairings.
- **Niezależna kontrola**: program napisany na podstawie tekstu przepisów, bez wspólnego kodu z silnikiem; 60000 turniejów od 2 do 12 graczy, 268472 rundy, brak rozbieżności.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Odsetek rund z identycznym kojarzeniem: porównanie z bbpPairings (po lewej) i z programem kontroli przepisów (po prawej)" width="840">
</picture>

*Rysunek 6. Odsetek rund z identycznym kojarzeniem: porównanie z bbpPairings (po lewej) i z programem kontroli przepisów (po prawej)*

Silnik nie jest zatwierdzony ani certyfikowany przez FIDE.

## Bibliografia

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Pełna dokumentacja (w języku angielskim)](../../README.md)

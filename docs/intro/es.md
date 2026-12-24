# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
[繁體中文](zh-Hant.md) ·
**Español** ·
[Français](fr.md) ·
[Deutsch](de.md) ·
[Italiano](it.md) ·
[Português](pt.md) ·
[Русский](ru.md) ·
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

## Resumen

Ason-Chess-Engine es un motor de emparejamiento de código abierto para torneos de ajedrez. Implementa el sistema holandés de la FIDE (C.04.3) y determina los emparejamientos y colores de cada ronda. No es un motor de juego.

## 1. Características

- **Optimización exacta.** Los criterios del sistema holandés se codifican, en su orden oficial de prioridad, en un único peso para cada pareja posible. El emparejamiento de la ronda se obtiene mediante un emparejamiento de peso máximo, con una versión incremental del algoritmo de Edmonds.
- **Portabilidad.** Escrito en Rust, sin dependencias externas. El mismo código se ejecuta en aplicaciones de escritorio y, compilado a WebAssembly, en navegadores web. Todo el cálculo es local; no se requiere servidor.
- **Reglas de torneo.** Admite la aceleración Baku, ausencias, byes, parejas prohibidas y sistemas de puntuación configurables, como 3/1/0.
- **Determinismo y seguridad.** Una misma entrada produce siempre los mismos emparejamientos. La biblioteca no contiene código unsafe ni procesa nombres de jugadores.
- **Apoyo al árbitro.** Informa de la preferencia de color y los flotes de cada jugador para su verificación, y genera datos TRF para otros programas de emparejamiento.
- **Licencia.** Apache License 2.0, que permite el uso comercial.

## 2. Rendimiento

Comparación con bbpPairings en una máquina virtual Linux x86-64 (Intel Xeon, 2.1 GHz, un núcleo utilizado), en 51 rondas de 64 a 2000 jugadores (con 2000, las 4 primeras). Los emparejamientos coincidieron en las 51 rondas y este motor fue más rápido en todas. En la ronda más lenta de cada tamaño, la aceleración fue de entre 2.9 y 7.3. La memoria máxima fue menor en todos los tamaños: 19.7 MB frente a 129.9 MB con 1000 jugadores y 58.8 MB frente a 335.7 MB con 2000.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Tiempo por ronda con 1000 jugadores, en segundos" width="840">
</picture>

*Figura 1. Tiempo por ronda con 1000 jugadores, en segundos*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Tiempo total de emparejamiento de un torneo de 11 rondas con 1000 jugadores" width="840">
</picture>

*Figura 2. Tiempo total de emparejamiento de un torneo de 11 rondas con 1000 jugadores*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Aceleración respecto a bbpPairings en la ronda más lenta, por número de jugadores" width="840">
</picture>

*Figura 3. Aceleración respecto a bbpPairings en la ronda más lenta, por número de jugadores*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Aceleración respecto a bbpPairings en la primera ronda, por número de jugadores" width="840">
</picture>

*Figura 4. Aceleración respecto a bbpPairings en la primera ronda, por número de jugadores*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Memoria máxima en MB, por número de jugadores" width="840">
</picture>

*Figura 5. Memoria máxima en MB, por número de jugadores*

## 3. Verificación

- **Comparación con bbpPairings**, el motor C++ de código abierto del que procede este motor: 9999 torneos simulados, 63538 rondas; todos los emparejamientos y colores idénticos.
- **Casos de prueba publicados**: 498 casos con el emparejamiento esperado; 486 (hasta 12 jugadores) se contrastan con el verificador de reglas y con bbpPairings, y 12 mayores con bbpPairings.
- **Comprobación independiente**: un verificador escrito a partir del texto de las reglas, sin código común con el motor; 60000 torneos de 2 a 12 jugadores, 268472 rondas, sin discrepancias.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Proporción de rondas con emparejamientos idénticos: frente a bbpPairings (izquierda) y frente al verificador de reglas (derecha)" width="840">
</picture>

*Figura 6. Proporción de rondas con emparejamientos idénticos: frente a bbpPairings (izquierda) y frente al verificador de reglas (derecha)*

Este motor no cuenta con el aval ni la certificación de la FIDE.

## Referencias

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Documentación completa (en inglés)](../../README.md)

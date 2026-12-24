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

Un motor de código abierto que empareja torneos de ajedrez según el sistema suizo holandés de la FIDE. Decide quién juega contra quién; no juega al ajedrez.

## Por qué es potente

- **Óptimo exacto, no prueba y error.** Los criterios del sistema holandés se codifican, en su orden oficial de prioridad, en un solo peso por cada pareja posible; un emparejamiento de peso máximo da la mejor ronda.
- **Rápido.** Un algoritmo de Edmonds incremental continúa desde la solución anterior en lugar de empezar de cero. En nuestras mediciones, la ronda más lenta fue de 2.6 a 8 veces más rápida que en bbpPairings: con 1000 jugadores, 5.9 s frente a 49 s.
- **Funciona en todas partes.** Rust puro, sin dependencias. El mismo código sirve para aplicaciones de escritorio y, como WebAssembly, para el navegador. Todo se calcula localmente, sin servidor.
- **Hecho para torneos reales.** Aceleración Baku, ausencias, byes, parejas prohibidas y sistemas de puntos como 3/1/0.

**Segundos por ronda con 1000 jugadores (menos es mejor)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Segundos por ronda con 1000 jugadores (menos es mejor)" width="840">
</picture>

**Ronda más lenta: cuántas veces más rápida que bbpPairings, según el número de jugadores**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Ronda más lenta: cuántas veces más rápida que bbpPairings, según el número de jugadores" width="840">
</picture>

## Con qué se compara en las pruebas

- **bbpPairings**, el motor C++ de código abierto del que procede: 4000 torneos simulados, 25381 rondas, todas las parejas y colores idénticos.
- **Los casos de prueba del sistema holandés publicados con bbpPairings**: todos superados.
- **El verificador independiente de bbpPairings**: 1935 torneos aleatorios, 15482 rondas, ninguna diferencia.

No está avalado ni certificado por la FIDE.

[Documentación completa (en inglés)](../../README.md)

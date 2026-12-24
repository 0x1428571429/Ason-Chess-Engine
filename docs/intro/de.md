# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
[繁體中文](zh-Hant.md) ·
[Español](es.md) ·
[Français](fr.md) ·
**Deutsch** ·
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

Eine Open-Source-Engine, die Schachturniere nach dem niederländischen Schweizer System der FIDE auslost. Sie entscheidet, wer gegen wen spielt; sie spielt selbst kein Schach.

## Was sie stark macht

- **Exaktes Optimum statt Ausprobieren.** Die Kriterien des niederländischen Systems werden in ihrer offiziellen Rangfolge in ein einziges Gewicht je möglicher Paarung kodiert; ein Matching mit maximalem Gewicht liefert die beste Runde.
- **Schnell.** Ein inkrementeller Edmonds-Algorithmus rechnet von der letzten Lösung aus weiter, statt neu zu beginnen. In unseren Messungen war die langsamste Runde 2.6- bis 8-mal so schnell wie mit bbpPairings: 5.9 s gegenüber 49 s bei 1000 Spielern.
- **In jeder Runde vorn.** Schneller in allen 49 gemessenen Runden, immer mit identischen Paarungen; in der ersten Runde bis zu 39-mal so schnell.
- **Läuft überall.** Reines Rust ohne Abhängigkeiten. Derselbe Code läuft in Desktop-Programmen und als WebAssembly im Browser. Alles wird lokal berechnet, ohne Server.
- **Für echte Turniere gemacht.** Baku-Beschleunigung, Abwesenheiten, Freilose, verbotene Paarungen und Punktesysteme wie 3/1/0.
- **Verlässlich.** Gleiche Eingabe ergibt immer die gleiche Auslosung. Die Bibliothek enthält keinen unsafe-Code und sieht nie die Namen der Spieler.
- **Hilft dem Schiedsrichter.** Sie nennt Farbpräferenz und Floats jedes Spielers für die Kontrolle und schreibt TRF-Daten, die andere Programme lesen.
- **Frei nutzbar.** Apache 2.0, auch für kommerzielle Produkte. Automatisch getestet unter Linux, macOS und Windows.

**Sekunden pro Runde bei 1000 Spielern (weniger ist besser)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Sekunden pro Runde bei 1000 Spielern (weniger ist besser)" width="840">
</picture>

**Ein ganzes Turnier, 11 Runden mit 1000 Spielern: gesamte Auslosungszeit**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Ein ganzes Turnier, 11 Runden mit 1000 Spielern: gesamte Auslosungszeit" width="840">
</picture>

**Langsamste Runde: wievielmal so schnell wie bbpPairings, nach Spielerzahl**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Langsamste Runde: wievielmal so schnell wie bbpPairings, nach Spielerzahl" width="840">
</picture>

**Erste Runde: wievielmal so schnell wie bbpPairings, nach Spielerzahl**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Erste Runde: wievielmal so schnell wie bbpPairings, nach Spielerzahl" width="840">
</picture>

## Woran sie getestet wird

- **bbpPairings**, die Open-Source-Engine in C++, aus der sie portiert wurde: 4000 simulierte Turniere, 25381 Runden, alle Paarungen und Farben identisch.
- **Die mit bbpPairings veröffentlichten Testfälle zum niederländischen System**: alle bestanden.
- **Das unabhängige Prüfprogramm von bbpPairings**: 1935 zufällige Turniere, 15482 Runden, keine Abweichung.

**Runden mit identischen Paarungen: gegen bbpPairings (links), laut dessen unabhängigem Prüfprogramm (rechts)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Runden mit identischen Paarungen: gegen bbpPairings (links), laut dessen unabhängigem Prüfprogramm (rechts)" width="840">
</picture>

Sie ist von der FIDE weder anerkannt noch zertifiziert.

[Vollständige Dokumentation (Englisch)](../../README.md)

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

## Zusammenfassung

Ason-Chess-Engine ist eine quelloffene Auslosungs-Engine für Schachturniere. Sie implementiert das niederländische System der FIDE (C.04.3) und bestimmt Paarungen und Farben jeder Runde. Sie ist keine Schach spielende Engine.

## 1. Merkmale

- **Exakte Optimierung.** Die Kriterien des niederländischen Systems werden in ihrer offiziellen Rangfolge in einem einzigen Gewicht je möglicher Paarung kodiert. Die Auslosung ergibt sich aus einem Matching maximalen Gewichts, berechnet mit einer inkrementellen Form des Algorithmus von Edmonds.
- **Portabilität.** In Rust geschrieben, ohne externe Abhängigkeiten. Derselbe Code läuft in Desktop-Anwendungen und, zu WebAssembly kompiliert, in Webbrowsern. Alle Berechnungen erfolgen lokal; ein Server ist nicht erforderlich.
- **Turnierregeln.** Unterstützt Baku-Beschleunigung, Abwesenheiten, Freilose, verbotene Paarungen und konfigurierbare Punktesysteme wie 3/1/0.
- **Determinismus und Sicherheit.** Gleiche Eingaben führen stets zu gleichen Paarungen. Die Bibliothek enthält keinen unsafe-Code und verarbeitet keine Spielernamen.
- **Unterstützung für Schiedsrichter.** Gibt Farbpräferenz und Floats jedes Spielers zur Prüfung aus und erzeugt TRF-Daten für andere Auslosungsprogramme.
- **Lizenz.** Apache License 2.0; die kommerzielle Nutzung ist gestattet.

## 2. Leistung

Vergleich mit bbpPairings auf einer virtuellen Linux-x86-64-Maschine (Intel Xeon, 2.1 GHz, ein Kern genutzt) über 51 Runden mit 64 bis 2000 Spielern (bei 2000 die ersten 4 Runden). Die Paarungen waren in allen 51 Runden identisch, und diese Engine war in jeder schneller. In der langsamsten Runde jeder Feldgröße lag die Beschleunigung zwischen 2.9 und 7.3. Der Spitzenspeicher war bei jeder Größe geringer: 19.7 MB gegenüber 129.9 MB bei 1000 Spielern und 58.8 MB gegenüber 335.7 MB bei 2000.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Zeit pro Runde bei 1000 Spielern, in Sekunden" width="840">
</picture>

*Abbildung 1. Zeit pro Runde bei 1000 Spielern, in Sekunden*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Gesamte Auslosungszeit eines Turniers über 11 Runden mit 1000 Spielern" width="840">
</picture>

*Abbildung 2. Gesamte Auslosungszeit eines Turniers über 11 Runden mit 1000 Spielern*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Beschleunigung gegenüber bbpPairings in der langsamsten Runde, nach Spielerzahl" width="840">
</picture>

*Abbildung 3. Beschleunigung gegenüber bbpPairings in der langsamsten Runde, nach Spielerzahl*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Beschleunigung gegenüber bbpPairings in der ersten Runde, nach Spielerzahl" width="840">
</picture>

*Abbildung 4. Beschleunigung gegenüber bbpPairings in der ersten Runde, nach Spielerzahl*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Spitzenspeicher in MB nach Spielerzahl" width="840">
</picture>

*Abbildung 5. Spitzenspeicher in MB nach Spielerzahl*

## 3. Verifikation

- **Vergleich mit bbpPairings**, der quelloffenen C++-Engine, aus der diese Engine portiert ist: 9999 simulierte Turniere, 63538 Runden; alle Paarungen und Farben identisch.
- **Veröffentlichte Testfälle**: 498 Fälle mit der erwarteten Paarung; 486 (bis 12 Spieler) sind gegen den Regelprüfer und bbpPairings geprüft, 12 größere gegen bbpPairings.
- **Unabhängige Prüfung**: ein nach dem Regeltext geschriebenes Prüfprogramm ohne gemeinsamen Code mit der Engine; 60000 Turniere mit 2 bis 12 Spielern, 268472 Runden, keine Abweichungen.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Anteil der Runden mit identischen Paarungen: Vergleich mit bbpPairings (links) und mit dem Regelprüfer (rechts)" width="840">
</picture>

*Abbildung 6. Anteil der Runden mit identischen Paarungen: Vergleich mit bbpPairings (links) und mit dem Regelprüfer (rechts)*

Diese Engine ist von der FIDE weder anerkannt noch zertifiziert.

## Literatur

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Vollständige Dokumentation (Englisch)](../../README.md)

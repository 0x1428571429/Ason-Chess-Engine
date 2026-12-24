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
- **Läuft überall.** Reines Rust ohne Abhängigkeiten. Derselbe Code läuft in Desktop-Programmen und als WebAssembly im Browser. Alles wird lokal berechnet, ohne Server.
- **Für echte Turniere gemacht.** Baku-Beschleunigung, Abwesenheiten, Freilose, verbotene Paarungen und Punktesysteme wie 3/1/0.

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

## Woran sie getestet wird

- **bbpPairings**, die Open-Source-Engine in C++, aus der sie portiert wurde: 4000 simulierte Turniere, 25381 Runden, alle Paarungen und Farben identisch.
- **Die mit bbpPairings veröffentlichten Testfälle zum niederländischen System**: alle bestanden.
- **Das unabhängige Prüfprogramm von bbpPairings**: 1935 zufällige Turniere, 15482 Runden, keine Abweichung.

Sie ist von der FIDE weder anerkannt noch zertifiziert.

[Vollständige Dokumentation (Englisch)](../../README.md)

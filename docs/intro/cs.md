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
[Polski](pl.md) ·
[Nederlands](nl.md) ·
[Svenska](sv.md) ·
**Čeština** ·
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

Engine s otevřeným zdrojovým kódem, který losuje šachové turnaje podle holandského švýcarského systému FIDE. Rozhoduje, kdo s kým hraje; sám šachy nehraje.

## V čem je silný

- **Přesné optimum, ne pokus a omyl.** Kritéria holandského systému jsou ve svém oficiálním pořadí důležitosti zapsána do jediné váhy pro každou možnou dvojici; párování s největší vahou dává nejlepší kolo.
- **Rychlý.** Přírůstkový Edmondsův algoritmus pokračuje od předchozího řešení, místo aby začínal znovu. V našich měřeních bylo nejpomalejší kolo 2.6krát až 8krát rychlejší než u bbpPairings: 5.9 s proti 49 s při 1000 hráčích.
- **Běží všude.** Čistý Rust bez závislostí. Stejný kód běží v programech pro počítač i jako WebAssembly v prohlížeči. Vše se počítá lokálně, bez serveru.
- **Pro skutečné turnaje.** Zrychlení Baku, nepřítomnosti, volná kola, zakázané dvojice a bodové systémy jako 3/1/0.

**Sekundy na kolo při 1000 hráčích (méně je lépe)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Sekundy na kolo při 1000 hráčích (méně je lépe)" width="840">
</picture>

**Nejpomalejší kolo: kolikrát rychlejší než bbpPairings, podle počtu hráčů**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Nejpomalejší kolo: kolikrát rychlejší než bbpPairings, podle počtu hráčů" width="840">
</picture>

## S čím se v testech porovnává

- **bbpPairings**, engine v C++ s otevřeným kódem, ze kterého byl převeden: 4000 simulovaných turnajů, 25381 kol, všechny dvojice i barvy shodné.
- **Testovací případy holandského systému zveřejněné s bbpPairings**: všechny prošly.
- **Nezávislý kontrolní program z bbpPairings**: 1935 náhodných turnajů, 15482 kol, žádné rozdíly.

Není schválen ani certifikován FIDE.

[Úplná dokumentace (anglicky)](../../README.md)

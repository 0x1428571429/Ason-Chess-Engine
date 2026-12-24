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
**Nederlands** ·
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

Een opensource-engine die schaaktoernooien indeelt volgens het Nederlandse Zwitserse systeem van de FIDE. Hij bepaalt wie tegen wie speelt; zelf schaken doet hij niet.

## Waarom hij sterk is

- **Een exact optimum, geen gok- en probeerwerk.** De criteria van het Nederlandse systeem worden in hun officiële volgorde vastgelegd in één gewicht per mogelijke partij; een koppeling met maximaal gewicht geeft de beste ronde.
- **Snel.** Een incrementeel Edmonds-algoritme gaat verder vanaf de vorige oplossing in plaats van opnieuw te beginnen. In onze metingen was de traagste ronde 2.6 tot 8 keer zo snel als met bbpPairings: 5.9 s tegen 49 s bij 1000 spelers.
- **Werkt overal.** Puur Rust, zonder afhankelijkheden. Dezelfde code draait in desktopprogramma’s en als WebAssembly in de browser. Alles wordt lokaal berekend, zonder server.
- **Gemaakt voor echte toernooien.** Baku-versnelling, afwezigen, byes, verboden partijen en puntensystemen zoals 3/1/0.

**Seconden per ronde bij 1000 spelers (lager is beter)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Seconden per ronde bij 1000 spelers (lager is beter)" width="840">
</picture>

**Traagste ronde: hoeveel keer zo snel als bbpPairings, per aantal spelers**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Traagste ronde: hoeveel keer zo snel als bbpPairings, per aantal spelers" width="840">
</picture>

## Waarmee hij in de tests wordt vergeleken

- **bbpPairings**, de opensource-engine in C++ waaruit hij is overgezet: 4000 gesimuleerde toernooien, 25381 ronden, alle partijen en kleuren identiek.
- **De testgevallen voor het Nederlandse systeem die met bbpPairings zijn gepubliceerd**: allemaal geslaagd.
- **Het onafhankelijke controleprogramma van bbpPairings**: 1935 willekeurige toernooien, 15482 ronden, geen verschillen.

Hij is niet erkend of gecertificeerd door de FIDE.

[Volledige documentatie (Engels)](../../README.md)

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

## Samenvatting

Ason-Chess-Engine is een opensource-indelingsengine voor schaaktoernooien. De engine implementeert het Nederlandse systeem van de FIDE (C.04.3) en bepaalt de indeling en kleuren van elke ronde. Het is geen schaakspelende engine.

## 1. Kenmerken

- **Exacte optimalisatie.** De criteria van het Nederlandse systeem worden in hun officiële volgorde van prioriteit gecodeerd in één gewicht per mogelijke partij. De indeling volgt uit een koppeling met maximaal gewicht, berekend met een incrementele vorm van het algoritme van Edmonds.
- **Overdraagbaarheid.** Geschreven in Rust, zonder externe afhankelijkheden. Dezelfde code werkt in desktopprogramma’s en, gecompileerd naar WebAssembly, in webbrowsers. Alle berekeningen vinden lokaal plaats; een server is niet vereist.
- **Toernooiregels.** Ondersteunt Baku-versnelling, afwezigheid, byes, verboden partijen en instelbare puntensystemen zoals 3/1/0.
- **Determinisme en veiligheid.** Gelijke invoer leidt altijd tot gelijke indelingen. De bibliotheek bevat geen unsafe-code en verwerkt geen spelersnamen.
- **Ondersteuning voor arbiters.** Vermeldt de kleurvoorkeur en floats van elke speler ter controle en levert TRF-gegevens voor andere indelingsprogramma’s.
- **Licentie.** Apache License 2.0; commercieel gebruik is toegestaan.

## 2. Prestaties

Vergelijking met bbpPairings op een virtuele Linux x86-64-machine (Intel Xeon, 2.1 GHz, één kern gebruikt), over 51 ronden met 64 tot 2000 spelers (bij 2000 de eerste 4 ronden). De indelingen waren in alle 51 ronden identiek en deze engine was in elke ronde sneller. In de traagste ronde per veldgrootte lag de versnelling tussen 2.9 en 7.3. Het piekgeheugen was bij elke grootte lager: 19.7 MB tegenover 129.9 MB bij 1000 spelers en 58.8 MB tegenover 335.7 MB bij 2000.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Tijd per ronde bij 1000 spelers, in seconden" width="840">
</picture>

*Figuur 1. Tijd per ronde bij 1000 spelers, in seconden*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Totale indelingstijd van een toernooi van 11 ronden met 1000 spelers" width="840">
</picture>

*Figuur 2. Totale indelingstijd van een toernooi van 11 ronden met 1000 spelers*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Versnelling ten opzichte van bbpPairings in de traagste ronde, per aantal spelers" width="840">
</picture>

*Figuur 3. Versnelling ten opzichte van bbpPairings in de traagste ronde, per aantal spelers*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Versnelling ten opzichte van bbpPairings in de eerste ronde, per aantal spelers" width="840">
</picture>

*Figuur 4. Versnelling ten opzichte van bbpPairings in de eerste ronde, per aantal spelers*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Piekgeheugen in MB, naar aantal spelers" width="840">
</picture>

*Figuur 5. Piekgeheugen in MB, naar aantal spelers*

## 3. Verificatie

- **Vergelijking met bbpPairings**, de opensource-C++-engine waarvan deze engine is overgezet: 9999 gesimuleerde toernooien, 63538 ronden; alle paringen en kleuren identiek.
- **Gepubliceerde testgevallen**: 498 gevallen met de verwachte indeling; 486 (tot 12 spelers) zijn getoetst aan de regelcontrole en bbpPairings, 12 grotere aan bbpPairings.
- **Onafhankelijke controle**: een programma geschreven naar de regeltekst, zonder gedeelde code met de engine; 60000 toernooien van 2 tot 12 spelers, 268472 ronden, geen afwijkingen.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Aandeel ronden met identieke indeling: vergelijking met bbpPairings (links) en met de regelcontrole (rechts)" width="840">
</picture>

*Figuur 6. Aandeel ronden met identieke indeling: vergelijking met bbpPairings (links) en met de regelcontrole (rechts)*

Deze engine is niet erkend of gecertificeerd door de FIDE.

## Literatuur

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Volledige documentatie (Engels)](../../README.md)

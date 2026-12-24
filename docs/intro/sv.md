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
**Svenska** ·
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

## Sammanfattning

Ason-Chess-Engine är en lottningsmotor med öppen källkod för schackturneringar. Den implementerar FIDE:s holländska system (C.04.3) och bestämmer par och färger i varje rond. Den är inte en motor som spelar schack.

## 1. Egenskaper

- **Exakt optimering.** Det holländska systemets kriterier kodas i officiell prioritetsordning i en enda vikt för varje möjligt par. Rondens lottning erhålls genom en matchning med maximal vikt, beräknad med en inkrementell form av Edmonds algoritm.
- **Portabilitet.** Skriven i Rust, utan externa beroenden. Samma kod körs i skrivbordsprogram och, kompilerad till WebAssembly, i webbläsare. Alla beräkningar sker lokalt; ingen server krävs.
- **Turneringsregler.** Stöder Baku-acceleration, frånvaro, frironder, förbjudna par och konfigurerbara poängsystem som 3/1/0.
- **Determinism och säkerhet.** Samma indata ger alltid samma lottning. Biblioteket innehåller ingen unsafe-kod och behandlar inte spelarnas namn.
- **Stöd för domaren.** Redovisar varje spelares färgpreferens och flyt för kontroll och skapar TRF-data för andra lottningsprogram.
- **Licens.** Apache License 2.0, som tillåter kommersiell användning.

## 2. Prestanda

Jämförelse med bbpPairings på en MacBook med Apple-processor, över 49 ronder med 64 till 2000 spelare. Lottningen var identisk i alla 49 ronder och denna motor var snabbare i var och en av dem. I den långsammaste ronden för varje spelarantal var uppsnabbningen mellan 2.6 och 8.3 gånger.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Tid per rond med 1000 spelare, i sekunder" width="840">
</picture>

*Figur 1. Tid per rond med 1000 spelare, i sekunder*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Total lottningstid för en turnering med 11 ronder och 1000 spelare" width="840">
</picture>

*Figur 2. Total lottningstid för en turnering med 11 ronder och 1000 spelare*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Uppsnabbning jämfört med bbpPairings i den långsammaste ronden, efter antal spelare" width="840">
</picture>

*Figur 3. Uppsnabbning jämfört med bbpPairings i den långsammaste ronden, efter antal spelare*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Uppsnabbning jämfört med bbpPairings i den första ronden, efter antal spelare" width="840">
</picture>

*Figur 4. Uppsnabbning jämfört med bbpPairings i den första ronden, efter antal spelare*

## 3. Verifiering

- **Jämförelse med bbpPairings**, den C++-motor med öppen källkod som denna motor är porterad från: 4000 simulerade turneringar, 25381 ronder; alla par och färger identiska.
- **Publicerade testfall**: alla testfall för det holländska systemet som distribueras med bbpPairings godkänns.
- **Oberoende kontroll**: 1935 slumpmässigt genererade turneringar, 15482 ronder, granskade med kontrollprogrammet i bbpPairings; inga avvikelser.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Andel ronder med identisk lottning: jämförelse med bbpPairings (vänster) och dess kontrollprogram (höger)" width="840">
</picture>

*Figur 5. Andel ronder med identisk lottning: jämförelse med bbpPairings (vänster) och dess kontrollprogram (höger)*

Motorn är varken godkänd eller certifierad av FIDE.

## Referenser

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Fullständig dokumentation (på engelska)](../../README.md)

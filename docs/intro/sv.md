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

Jämförelse med bbpPairings på en virtuell Linux x86-64-maskin (Intel Xeon, 2.1 GHz, en kärna används) över 51 ronder med 64 till 2000 spelare (vid 2000 de första 4 ronderna). Lottningen var identisk i alla 51 ronder och den här motorn var snabbare i samtliga. I den långsammaste ronden för varje fältstorlek var uppsnabbningen mellan 2.9 och 7.3. Det högsta minnesbehovet var lägre vid alla storlekar: 19.7 MB mot 129.9 MB med 1000 spelare och 58.8 MB mot 335.7 MB med 2000.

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

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Högsta minnesbehov i MB, efter antal spelare" width="840">
</picture>

*Figur 5. Högsta minnesbehov i MB, efter antal spelare*

## 3. Verifiering

- **Jämförelse med bbpPairings**, den C++-motor med öppen källkod som denna motor är portad från: 9999 simulerade turneringar, 63538 ronder; alla par och färger identiska.
- **Publicerade testfall**: 498 fall med förväntad lottning; 486 (upp till 12 spelare) är kontrollerade mot regelgranskaren och bbpPairings, 12 större mot bbpPairings.
- **Oberoende kontroll**: ett program skrivet efter regeltexten, utan gemensam kod med motorn; 60000 turneringar med 2 till 12 spelare, 268472 ronder, inga avvikelser.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Andel ronder med identisk lottning: jämförelse med bbpPairings (vänster) och med regelgranskaren (höger)" width="840">
</picture>

*Figur 6. Andel ronder med identisk lottning: jämförelse med bbpPairings (vänster) och med regelgranskaren (höger)*

Motorn är varken godkänd eller certifierad av FIDE.

## Referenser

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Fullständig dokumentation (på engelska)](../../README.md)

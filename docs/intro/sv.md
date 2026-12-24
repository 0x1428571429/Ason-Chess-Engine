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

En motor med öppen källkod som lottar schackturneringar enligt FIDE:s holländska schweizersystem. Den avgör vem som möter vem; den spelar inte schack.

## Varför den är stark

- **Exakt optimum, inte försök och misstag.** Det holländska systemets kriterier kodas i sin officiella prioritetsordning i en enda vikt för varje möjligt par; en matchning med maximal vikt ger den bästa ronden.
- **Snabb.** En inkrementell Edmonds-algoritm fortsätter från den förra lösningen i stället för att börja om. I våra mätningar var den långsammaste ronden 2.6 till 8 gånger snabbare än med bbpPairings: 5.9 s mot 49 s för 1000 spelare.
- **Före i varje rond.** Snabbare i alla 49 uppmätta ronder, alltid med identiska par; i första ronden upp till 39 gånger snabbare.
- **Fungerar överallt.** Ren Rust utan beroenden. Samma kod körs i skrivbordsprogram och, som WebAssembly, i webbläsaren. Allt beräknas lokalt, utan server.
- **Gjord för riktiga turneringar.** Baku-acceleration, frånvaro, frironder, förbjudna par och poängsystem som 3/1/0.
- **Pålitlig.** Samma indata ger alltid samma lottning. Biblioteket innehåller ingen unsafe-kod och ser aldrig spelarnas namn.
- **Hjälper domaren.** Den visar varje spelares färgpreferens och flyt för kontroll och skriver TRF-data som andra program läser.
- **Fri att använda.** Apache 2.0, även i kommersiella produkter. Testas automatiskt på Linux, macOS och Windows.

**Sekunder per rond med 1000 spelare (lägre är bättre)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Sekunder per rond med 1000 spelare (lägre är bättre)" width="840">
</picture>

**En hel turnering, 11 ronder med 1000 spelare: total lottningstid**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="En hel turnering, 11 ronder med 1000 spelare: total lottningstid" width="840">
</picture>

**Långsammaste ronden: hur många gånger snabbare än bbpPairings, efter antal spelare**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Långsammaste ronden: hur många gånger snabbare än bbpPairings, efter antal spelare" width="840">
</picture>

**Första ronden: hur många gånger snabbare än bbpPairings, efter antal spelare**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Första ronden: hur många gånger snabbare än bbpPairings, efter antal spelare" width="840">
</picture>

## Vad den testas mot

- **bbpPairings**, C++-motorn med öppen källkod som den är porterad från: 4000 simulerade turneringar, 25381 ronder, alla par och färger identiska.
- **Testfallen för det holländska systemet som publicerats med bbpPairings**: alla godkända.
- **Det oberoende kontrollprogrammet i bbpPairings**: 1935 slumpade turneringar, 15482 ronder, inga skillnader.

**Ronder med identiska par: mot bbpPairings (vänster), enligt dess oberoende kontrollprogram (höger)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Ronder med identiska par: mot bbpPairings (vänster), enligt dess oberoende kontrollprogram (höger)" width="840">
</picture>

Den är varken godkänd eller certifierad av FIDE.

[Fullständig dokumentation (engelska)](../../README.md)

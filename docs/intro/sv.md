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
- **Fungerar överallt.** Ren Rust utan beroenden. Samma kod körs i skrivbordsprogram och, som WebAssembly, i webbläsaren. Allt beräknas lokalt, utan server.
- **Gjord för riktiga turneringar.** Baku-acceleration, frånvaro, frironder, förbjudna par och poängsystem som 3/1/0.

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

## Vad den testas mot

- **bbpPairings**, C++-motorn med öppen källkod som den är porterad från: 4000 simulerade turneringar, 25381 ronder, alla par och färger identiska.
- **Testfallen för det holländska systemet som publicerats med bbpPairings**: alla godkända.
- **Det oberoende kontrollprogrammet i bbpPairings**: 1935 slumpade turneringar, 15482 ronder, inga skillnader.

Den är varken godkänd eller certifierad av FIDE.

[Fullständig dokumentation (engelska)](../../README.md)

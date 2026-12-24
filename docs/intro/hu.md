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
[Čeština](cs.md) ·
**Magyar** ·
[Română](ro.md) ·
[Ελληνικά](el.md) ·
[Türkçe](tr.md) ·
[العربية](ar.md) ·
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

Nyílt forráskódú motor, amely a FIDE holland svájci rendszere szerint párosít sakkversenyeket. Azt dönti el, ki kivel játszik; sakkozni nem tud.

## Miben erős

- **Pontos optimum, nem próbálgatás.** A holland rendszer szempontjai hivatalos fontossági sorrendjükben egyetlen súlyba kerülnek minden lehetséges párnál; a legnagyobb súlyú párosítás adja a legjobb fordulót.
- **Gyors.** Az inkrementális Edmonds-algoritmus az előző megoldásból folytatja, nem kezdi elölről. Méréseinkben a leglassabb forduló 2.6–8-szor gyorsabb volt, mint a bbpPairings esetén: 1000 játékosnál 5.9 s a 49 s-mal szemben.
- **Mindenhol fut.** Tiszta Rust, függőségek nélkül. Ugyanaz a kód fut asztali programokban és WebAssemblyként a böngészőben. Minden helyben számolódik, kiszolgáló nélkül.
- **Valódi versenyekre.** Baku-gyorsítás, hiányzások, erőnyerők, tiltott párok és olyan pontrendszerek, mint a 3/1/0.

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

## Mihez mérik a tesztek

- **bbpPairings**, a nyílt forráskódú C++ motor, amelyből átültették: 4000 szimulált verseny, 25381 forduló, minden pár és szín azonos.
- **A bbpPairingsszel közzétett holland tesztesetek**: mind sikeres.
- **A bbpPairings független ellenőrző programja**: 1935 véletlenszerű verseny, 15482 forduló, nincs eltérés.

A FIDE nem hagyta jóvá és nem tanúsította.

[Teljes dokumentáció (angolul)](../../README.md)

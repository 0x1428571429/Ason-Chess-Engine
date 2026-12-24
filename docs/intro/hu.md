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

## Kivonat

Az Ason-Chess-Engine nyílt forráskódú párosítómotor sakkversenyekhez. A FIDE holland rendszerét (C.04.3) valósítja meg, és meghatározza az egyes fordulók párosítását és színeit. Nem sakkozó motor.

## 1. Jellemzők

- **Pontos optimalizálás.** A holland rendszer szempontjai hivatalos fontossági sorrendjükben egyetlen súlyba vannak kódolva minden lehetséges párnál. A forduló párosítását maximális súlyú párosítás adja, amelyet Edmonds algoritmusának inkrementális változata számít ki.
- **Hordozhatóság.** Rust nyelven készült, külső függőségek nélkül. Ugyanaz a kód fut asztali alkalmazásokban és WebAssembly formára fordítva webböngészőkben. Minden számítás helyben történik; kiszolgáló nem szükséges.
- **Versenyszabályok.** Támogatja a Baku-gyorsítást, a hiányzásokat, az erőnyerőket, a tiltott párokat és a beállítható pontrendszereket, például 3/1/0.
- **Determinizmus és biztonság.** Azonos bemenet mindig azonos párosítást eredményez. A könyvtár nem tartalmaz unsafe kódot, és nem kezeli a játékosok nevét.
- **Versenybírói támogatás.** Ellenőrzés céljából megadja minden játékos színpreferenciáját és lebegését, és TRF-adatokat állít elő más párosítóprogramok számára.
- **Licenc.** Apache License 2.0, amely engedélyezi a kereskedelmi felhasználást.

## 2. Teljesítmény

Összehasonlítás a bbpPairings programmal Apple processzoros MacBookon, 49 fordulóban, 64–2000 játékossal. A párosítások mind a 49 fordulóban megegyeztek, és ez a motor mindegyikben gyorsabb volt. Az egyes létszámok leglassabb fordulójában a gyorsulás 2.6 és 8.3 közötti volt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Fordulónkénti idő 1000 játékosnál, másodpercben" width="840">
</picture>

*1. ábra. Fordulónkénti idő 1000 játékosnál, másodpercben*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Egy 11 fordulós, 1000 játékosos verseny teljes párosítási ideje" width="840">
</picture>

*2. ábra. Egy 11 fordulós, 1000 játékosos verseny teljes párosítási ideje*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Gyorsulás a bbpPairings programhoz képest a leglassabb fordulóban, játékosszám szerint" width="840">
</picture>

*3. ábra. Gyorsulás a bbpPairings programhoz képest a leglassabb fordulóban, játékosszám szerint*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Gyorsulás a bbpPairings programhoz képest az első fordulóban, játékosszám szerint" width="840">
</picture>

*4. ábra. Gyorsulás a bbpPairings programhoz képest az első fordulóban, játékosszám szerint*

## 3. Ellenőrzés

- **Összehasonlítás a bbpPairings programmal**, azzal a nyílt forráskódú C++ motorral, amelyből ezt a motort átültették: 4000 szimulált verseny, 25381 forduló; minden pár és szín azonos.
- **Közzétett tesztesetek**: a bbpPairings programmal terjesztett összes holland rendszerű teszteset sikeres.
- **Független ellenőrzés**: 1935 véletlenszerűen előállított verseny, 15482 forduló, a bbpPairings ellenőrző programjával vizsgálva; eltérés nem volt.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Az azonos párosítású fordulók aránya: összehasonlítás a bbpPairings programmal (balra) és annak ellenőrző programja (jobbra)" width="840">
</picture>

*5. ábra. Az azonos párosítású fordulók aránya: összehasonlítás a bbpPairings programmal (balra) és annak ellenőrző programja (jobbra)*

A motort a FIDE nem hagyta jóvá és nem tanúsította.

## Irodalom

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Teljes dokumentáció (angol nyelven)](../../README.md)

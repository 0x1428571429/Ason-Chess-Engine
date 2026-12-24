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

Összehasonlítás a bbpPairings programmal Linux x86-64 virtuális gépen (Intel Xeon, 2.1 GHz, egy mag használatával), 51 fordulóban 64–2000 játékossal (2000 esetén az első 4 forduló). A párosítás mind az 51 fordulóban azonos volt, és ez a motor mindegyikben gyorsabb volt. Az egyes mezőnyméretek leglassabb fordulójában a gyorsulás 2.9 és 7.3 között volt. A csúcsmemória minden méretnél kisebb volt: 1000 játékosnál 19.7 MB a 129.9 MB-tal, 2000 játékosnál 58.8 MB a 335.7 MB-tal szemben.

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

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Csúcsmemória MB-ban a játékosok száma szerint" width="840">
</picture>

*5. ábra. Csúcsmemória MB-ban a játékosok száma szerint*

## 3. Ellenőrzés

- **Összehasonlítás a bbpPairings programmal**, azzal a nyílt forráskódú C++ motorral, amelyből ezt a motort átültették: 9999 szimulált verseny, 63538 forduló; minden pár és szín azonos.
- **Közzétett tesztesetek**: 498 eset az elvárt párosítással; közülük 486-ot (legfeljebb 12 játékos) a szabályellenőrző és a bbpPairings is igazol, 12 nagyobbat a bbpPairings.
- **Független ellenőrzés**: a szabályszöveg alapján írt program, amelynek nincs közös kódja a motorral; 60000 verseny 2–12 játékossal, 268472 forduló, eltérés nélkül.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Az azonos párosítású fordulók aránya: összehasonlítás a bbpPairings programmal (balra) és a szabályellenőrzővel (jobbra)" width="840">
</picture>

*6. ábra. Az azonos párosítású fordulók aránya: összehasonlítás a bbpPairings programmal (balra) és a szabályellenőrzővel (jobbra)*

A motort a FIDE nem hagyta jóvá és nem tanúsította.

## Irodalom

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Teljes dokumentáció (angol nyelven)](../../README.md)

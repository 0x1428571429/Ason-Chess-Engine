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
- **Minden fordulóban az élen.** Mind a 49 mért fordulóban gyorsabb, mindig azonos párosítással; az első fordulóban akár 39-szer gyorsabb.
- **Mindenhol fut.** Tiszta Rust, függőségek nélkül. Ugyanaz a kód fut asztali programokban és WebAssemblyként a böngészőben. Minden helyben számolódik, kiszolgáló nélkül.
- **Valódi versenyekre.** Baku-gyorsítás, hiányzások, erőnyerők, tiltott párok és olyan pontrendszerek, mint a 3/1/0.
- **Megbízható.** Ugyanaz a bemenet mindig ugyanazt a párosítást adja. A könyvtárban nincs unsafe kód, és sosem látja a játékosok nevét.
- **Segíti a versenybírót.** Megadja minden játékos színpreferenciáját és lebegését az ellenőrzéshez, és más programok által olvasható TRF-adatokat ír.
- **Szabadon használható.** Apache 2.0, kereskedelmi termékekben is. Automatikusan tesztelve Linuxon, macOS-en és Windowson.

**Másodperc fordulónként 1000 játékosnál (a kevesebb a jobb)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Másodperc fordulónként 1000 játékosnál (a kevesebb a jobb)" width="840">
</picture>

**Egy teljes verseny, 11 forduló 1000 játékossal: a párosítás összes ideje**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Egy teljes verseny, 11 forduló 1000 játékossal: a párosítás összes ideje" width="840">
</picture>

**A leglassabb forduló: hányszor gyorsabb a bbpPairingsnél, játékosszám szerint**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="A leglassabb forduló: hányszor gyorsabb a bbpPairingsnél, játékosszám szerint" width="840">
</picture>

**Első forduló: hányszor gyorsabb a bbpPairingsnél, játékosszám szerint**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Első forduló: hányszor gyorsabb a bbpPairingsnél, játékosszám szerint" width="840">
</picture>

## Mihez mérik a tesztek

- **bbpPairings**, a nyílt forráskódú C++ motor, amelyből átültették: 4000 szimulált verseny, 25381 forduló, minden pár és szín azonos.
- **A bbpPairingsszel közzétett holland tesztesetek**: mind sikeres.
- **A bbpPairings független ellenőrző programja**: 1935 véletlenszerű verseny, 15482 forduló, nincs eltérés.

**Azonos párosítású fordulók: a bbpPairingshez képest (balra), annak független ellenőrzője szerint (jobbra)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Azonos párosítású fordulók: a bbpPairingshez képest (balra), annak független ellenőrzője szerint (jobbra)" width="840">
</picture>

A FIDE nem hagyta jóvá és nem tanúsította.

[Teljes dokumentáció (angolul)](../../README.md)

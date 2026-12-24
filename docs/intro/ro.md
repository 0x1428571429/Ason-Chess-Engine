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
[Magyar](hu.md) ·
**Română** ·
[Ελληνικά](el.md) ·
[Türkçe](tr.md) ·
[العربية](ar.md) ·
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

Un motor open source care face împerecherile turneelor de șah după sistemul elvețian olandez al FIDE. Decide cine joacă împotriva cui; nu joacă șah.

## De ce este puternic

- **Optim exact, nu încercare și eroare.** Criteriile sistemului olandez sunt codificate, în ordinea lor oficială de prioritate, într-o singură pondere pentru fiecare pereche posibilă; un cuplaj de pondere maximă dă cea mai bună rundă.
- **Rapid.** Un algoritm Edmonds incremental continuă de la soluția anterioară în loc să o ia de la capăt. În măsurătorile noastre, cea mai lentă rundă a fost de 2.6 până la 8 ori mai rapidă decât cu bbpPairings: 5.9 s față de 49 s la 1000 de jucători.
- **În față în fiecare rundă.** Mai rapid în toate cele 49 de runde măsurate, mereu cu împerecheri identice; în prima rundă, de până la 39 de ori mai rapid.
- **Merge oriunde.** Rust pur, fără dependențe. Același cod rulează în programe de calculator și, ca WebAssembly, în browser. Totul se calculează local, fără server.
- **Făcut pentru turnee reale.** Accelerare Baku, absențe, runde libere, perechi interzise și sisteme de punctaj precum 3/1/0.
- **De încredere.** Aceleași date dau mereu aceeași împerechere. Biblioteca nu conține cod unsafe și nu vede niciodată numele jucătorilor.
- **Ajută arbitrul.** Arată preferința de culoare și flotările fiecărui jucător pentru verificare și scrie datele TRF citite de alte programe.
- **Liber de folosit.** Apache 2.0, inclusiv în produse comerciale. Testat automat pe Linux, macOS și Windows.

**Secunde pe rundă la 1000 de jucători (mai puțin este mai bine)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Secunde pe rundă la 1000 de jucători (mai puțin este mai bine)" width="840">
</picture>

**Un turneu întreg, 11 runde cu 1000 de jucători: timpul total de împerechere**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Un turneu întreg, 11 runde cu 1000 de jucători: timpul total de împerechere" width="840">
</picture>

**Cea mai lentă rundă: de câte ori mai rapidă decât bbpPairings, după numărul de jucători**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Cea mai lentă rundă: de câte ori mai rapidă decât bbpPairings, după numărul de jucători" width="840">
</picture>

**Prima rundă: de câte ori mai rapidă decât bbpPairings, după numărul de jucători**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Prima rundă: de câte ori mai rapidă decât bbpPairings, după numărul de jucători" width="840">
</picture>

## Cu ce este comparat în teste

- **bbpPairings**, motorul C++ open source din care a fost portat: 4000 de turnee simulate, 25381 de runde, toate perechile și culorile identice.
- **Cazurile de test pentru sistemul olandez publicate cu bbpPairings**: toate trecute.
- **Verificatorul independent din bbpPairings**: 1935 de turnee aleatorii, 15482 de runde, nicio diferență.

**Runde cu împerecheri identice: față de bbpPairings (stânga), după verificatorul său independent (dreapta)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Runde cu împerecheri identice: față de bbpPairings (stânga), după verificatorul său independent (dreapta)" width="840">
</picture>

Nu este aprobat și nici certificat de FIDE.

[Documentația completă (în engleză)](../../README.md)

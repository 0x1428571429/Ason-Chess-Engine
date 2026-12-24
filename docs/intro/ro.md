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

## Rezumat

Ason-Chess-Engine este un motor de împerechere open source pentru turnee de șah. Implementează sistemul olandez al FIDE (C.04.3) și stabilește perechile și culorile fiecărei runde. Nu este un motor care joacă șah.

## 1. Caracteristici

- **Optimizare exactă.** Criteriile sistemului olandez sunt codificate, în ordinea oficială de prioritate, într-o singură pondere pentru fiecare pereche posibilă. Împerecherea rundei se obține printr-un cuplaj de pondere maximă, calculat cu o variantă incrementală a algoritmului lui Edmonds.
- **Portabilitate.** Scris în Rust, fără dependențe externe. Același cod rulează în aplicații desktop și, compilat în WebAssembly, în browsere. Toate calculele sunt locale; nu este necesar un server.
- **Reguli de turneu.** Acceptă accelerarea Baku, absențele, rundele libere, perechile interzise și sisteme de punctaj configurabile, precum 3/1/0.
- **Determinism și siguranță.** Date identice produc întotdeauna aceleași împerecheri. Biblioteca nu conține cod unsafe și nu prelucrează numele jucătorilor.
- **Sprijin pentru arbitru.** Prezintă preferința de culoare și flotările fiecărui jucător pentru verificare și generează date TRF pentru alte programe de împerechere.
- **Licență.** Apache License 2.0, care permite utilizarea comercială.

## 2. Performanță

Comparație cu bbpPairings pe un MacBook cu procesor Apple, în 49 de runde cu 64 până la 2000 de jucători. Împerecherile au fost identice în toate cele 49 de runde, iar acest motor a fost mai rapid în fiecare dintre ele. În cea mai lentă rundă pentru fiecare număr de jucători, factorul de accelerare a fost între 2.6 și 8.3.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Timpul pe rundă la 1000 de jucători, în secunde" width="840">
</picture>

*Figura 1. Timpul pe rundă la 1000 de jucători, în secunde*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Timpul total de împerechere al unui turneu de 11 runde cu 1000 de jucători" width="840">
</picture>

*Figura 2. Timpul total de împerechere al unui turneu de 11 runde cu 1000 de jucători*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Accelerarea față de bbpPairings în cea mai lentă rundă, după numărul de jucători" width="840">
</picture>

*Figura 3. Accelerarea față de bbpPairings în cea mai lentă rundă, după numărul de jucători*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Accelerarea față de bbpPairings în prima rundă, după numărul de jucători" width="840">
</picture>

*Figura 4. Accelerarea față de bbpPairings în prima rundă, după numărul de jucători*

## 3. Verificare

- **Comparație cu bbpPairings**, motorul C++ open source din care a fost portat acest motor: 4000 de turnee simulate, 25381 de runde; toate perechile și culorile identice.
- **Cazuri de test publicate**: toate cazurile sistemului olandez distribuite cu bbpPairings sunt trecute.
- **Verificare independentă**: 1935 de turnee generate aleatoriu, 15482 de runde, examinate cu verificatorul bbpPairings; nicio discrepanță.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Ponderea rundelor cu împerecheri identice: comparația cu bbpPairings (stânga) și verificatorul acestuia (dreapta)" width="840">
</picture>

*Figura 5. Ponderea rundelor cu împerecheri identice: comparația cu bbpPairings (stânga) și verificatorul acestuia (dreapta)*

Acest motor nu este aprobat și nici certificat de FIDE.

## Bibliografie

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Documentația completă (în limba engleză)](../../README.md)

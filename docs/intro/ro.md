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
- **Merge oriunde.** Rust pur, fără dependențe. Același cod rulează în programe de calculator și, ca WebAssembly, în browser. Totul se calculează local, fără server.
- **Făcut pentru turnee reale.** Accelerare Baku, absențe, runde libere, perechi interzise și sisteme de punctaj precum 3/1/0.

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

## Cu ce este comparat în teste

- **bbpPairings**, motorul C++ open source din care a fost portat: 4000 de turnee simulate, 25381 de runde, toate perechile și culorile identice.
- **Cazurile de test pentru sistemul olandez publicate cu bbpPairings**: toate trecute.
- **Verificatorul independent din bbpPairings**: 1935 de turnee aleatorii, 15482 de runde, nicio diferență.

Nu este aprobat și nici certificat de FIDE.

[Documentația completă (în engleză)](../../README.md)

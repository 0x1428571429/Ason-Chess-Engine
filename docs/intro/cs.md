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
**Čeština** ·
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

## Abstrakt

Ason-Chess-Engine je losovací engine s otevřeným zdrojovým kódem pro šachové turnaje. Implementuje holandský systém FIDE (C.04.3) a určuje dvojice a barvy v každém kole. Nejde o engine hrající šachy.

## 1. Vlastnosti

- **Přesná optimalizace.** Kritéria holandského systému jsou v oficiálním pořadí priorit zakódována do jediné váhy pro každou možnou dvojici. Losování kola je dáno párováním s maximální vahou, které se počítá přírůstkovou variantou Edmondsova algoritmu.
- **Přenositelnost.** Napsán v jazyce Rust, bez externích závislostí. Stejný kód běží v desktopových aplikacích a po překladu do WebAssembly i ve webových prohlížečích. Veškeré výpočty probíhají lokálně; server není zapotřebí.
- **Turnajová pravidla.** Podporuje zrychlení Baku, nepřítomnosti, volná kola, zakázané dvojice a nastavitelné bodové systémy, například 3/1/0.
- **Determinismus a bezpečnost.** Stejný vstup dává vždy stejné losování. Knihovna neobsahuje kód unsafe a nezpracovává jména hráčů.
- **Podpora rozhodčího.** Uvádí barevnou preferenci a plavání každého hráče ke kontrole a vytváří data TRF pro jiné losovací programy.
- **Licence.** Apache License 2.0, která umožňuje komerční využití.

## 2. Výkon

Srovnání s bbpPairings na virtuálním stroji Linux x86-64 (Intel Xeon, 2.1 GHz, využito jedno jádro) v 51 kolech s 64 až 2000 hráči (u 2000 první 4 kola). Losování bylo shodné ve všech 51 kolech a tento engine byl rychlejší v každém z nich. V nejpomalejším kole každé velikosti bylo zrychlení 2.9 až 7.3. Špičková spotřeba paměti byla nižší u všech velikostí: 19.7 MB oproti 129.9 MB při 1000 hráčích a 58.8 MB oproti 335.7 MB při 2000.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Čas na kolo při 1000 hráčích, v sekundách" width="840">
</picture>

*Obrázek 1. Čas na kolo při 1000 hráčích, v sekundách*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Celkový čas losování turnaje na 11 kol s 1000 hráči" width="840">
</picture>

*Obrázek 2. Celkový čas losování turnaje na 11 kol s 1000 hráči*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Zrychlení oproti bbpPairings v nejpomalejším kole, podle počtu hráčů" width="840">
</picture>

*Obrázek 3. Zrychlení oproti bbpPairings v nejpomalejším kole, podle počtu hráčů*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Zrychlení oproti bbpPairings v prvním kole, podle počtu hráčů" width="840">
</picture>

*Obrázek 4. Zrychlení oproti bbpPairings v prvním kole, podle počtu hráčů*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Špičková spotřeba paměti v MB podle počtu hráčů" width="840">
</picture>

*Obrázek 5. Špičková spotřeba paměti v MB podle počtu hráčů*

## 3. Ověření

- **Srovnání s bbpPairings**, otevřeným enginem v C++, ze kterého je tento engine přenesen: 9999 simulovaných turnajů, 63538 kol; všechny dvojice i barvy shodné.
- **Zveřejněné testovací případy**: 498 případů s očekávaným losováním; 486 (do 12 hráčů) je ověřeno kontrolou pravidel i bbpPairings, 12 větších podle bbpPairings.
- **Nezávislá kontrola**: program napsaný podle textu pravidel, bez společného kódu s enginem; 60000 turnajů se 2 až 12 hráči, 268472 kol, žádné rozdíly.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Podíl kol se shodným losováním: srovnání s bbpPairings (vlevo) a s kontrolou pravidel (vpravo)" width="840">
</picture>

*Obrázek 6. Podíl kol se shodným losováním: srovnání s bbpPairings (vlevo) a s kontrolou pravidel (vpravo)*

Tento engine není schválen ani certifikován FIDE.

## Literatura

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Úplná dokumentace (v angličtině)](../../README.md)

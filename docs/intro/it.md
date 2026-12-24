# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
[繁體中文](zh-Hant.md) ·
[Español](es.md) ·
[Français](fr.md) ·
[Deutsch](de.md) ·
**Italiano** ·
[Português](pt.md) ·
[Русский](ru.md) ·
[Українська](uk.md) ·
[Polski](pl.md) ·
[Nederlands](nl.md) ·
[Svenska](sv.md) ·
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

Un motore open source che abbina i tornei di scacchi secondo il sistema svizzero olandese della FIDE. Decide chi gioca contro chi; non gioca a scacchi.

## I suoi punti di forza

- **Ottimo esatto, non per tentativi.** I criteri del sistema olandese sono codificati, nel loro ordine ufficiale di priorità, in un unico peso per ogni coppia possibile; un accoppiamento di peso massimo fornisce il turno migliore.
- **Veloce.** Un algoritmo di Edmonds incrementale riparte dall’ultima soluzione invece di ricominciare da capo. Nelle nostre misure il turno più lento è stato da 2.6 a 8 volte più veloce che con bbpPairings: con 1000 giocatori, 5.9 s contro 49 s.
- **Funziona ovunque.** Rust puro, senza dipendenze. Lo stesso codice serve per le applicazioni desktop e, come WebAssembly, per il browser. Tutto è calcolato in locale, senza server.
- **Fatto per tornei veri.** Accelerazione Baku, assenze, bye, coppie vietate e sistemi di punteggio come 3/1/0.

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

## Con che cosa è confrontato nei test

- **bbpPairings**, il motore C++ open source da cui deriva: 4000 tornei simulati, 25381 turni, tutti gli abbinamenti e i colori identici.
- **I casi di test del sistema olandese pubblicati con bbpPairings**: tutti superati.
- **Il verificatore indipendente di bbpPairings**: 1935 tornei casuali, 15482 turni, nessuna differenza.

Non è approvato né certificato dalla FIDE.

[Documentazione completa (in inglese)](../../README.md)

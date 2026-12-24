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

## Sommario

Ason-Chess-Engine è un motore di abbinamento open source per tornei di scacchi. Implementa il sistema olandese della FIDE (C.04.3) e determina gli abbinamenti e i colori di ogni turno. Non è un motore di gioco.

## 1. Caratteristiche

- **Ottimizzazione esatta.** I criteri del sistema olandese sono codificati, nel loro ordine ufficiale di priorità, in un unico peso per ogni coppia possibile. L’abbinamento del turno si ottiene con un accoppiamento di peso massimo, mediante una versione incrementale dell’algoritmo di Edmonds.
- **Portabilità.** Scritto in Rust, senza dipendenze esterne. Lo stesso codice funziona nelle applicazioni desktop e, compilato in WebAssembly, nei browser. Tutti i calcoli sono locali; non è richiesto alcun server.
- **Regole di torneo.** Supporta l’accelerazione Baku, le assenze, i bye, le coppie vietate e sistemi di punteggio configurabili come 3/1/0.
- **Determinismo e sicurezza.** Dati identici producono sempre gli stessi abbinamenti. La libreria non contiene codice unsafe e non tratta i nomi dei giocatori.
- **Supporto all’arbitro.** Riporta la preferenza di colore e i float di ogni giocatore per la verifica e produce dati TRF per altri programmi di abbinamento.
- **Licenza.** Apache License 2.0, che consente l’uso commerciale.

## 2. Prestazioni

Confronto con bbpPairings su un MacBook con processore Apple, su 49 turni con un numero di giocatori da 64 a 2000. Gli abbinamenti sono risultati identici in tutti i 49 turni e questo motore è stato più veloce in ciascuno di essi. Nel turno più lento di ogni dimensione, il fattore di accelerazione è compreso tra 2.6 e 8.3.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Tempo per turno con 1000 giocatori, in secondi" width="840">
</picture>

*Figura 1. Tempo per turno con 1000 giocatori, in secondi*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Tempo totale di abbinamento di un torneo di 11 turni con 1000 giocatori" width="840">
</picture>

*Figura 2. Tempo totale di abbinamento di un torneo di 11 turni con 1000 giocatori*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Accelerazione rispetto a bbpPairings nel turno più lento, per numero di giocatori" width="840">
</picture>

*Figura 3. Accelerazione rispetto a bbpPairings nel turno più lento, per numero di giocatori*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Accelerazione rispetto a bbpPairings nel primo turno, per numero di giocatori" width="840">
</picture>

*Figura 4. Accelerazione rispetto a bbpPairings nel primo turno, per numero di giocatori*

## 3. Verifica

- **Confronto con bbpPairings**, il motore C++ open source da cui deriva questo motore: 4000 tornei simulati, 25381 turni; tutti gli abbinamenti e i colori identici.
- **Casi di test pubblicati**: tutti i casi del sistema olandese distribuiti con bbpPairings sono superati.
- **Controllo indipendente**: 1935 tornei generati casualmente, 15482 turni, esaminati con il verificatore di bbpPairings; nessuna discrepanza.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Quota di turni con abbinamenti identici: confronto con bbpPairings (a sinistra) e il suo verificatore (a destra)" width="840">
</picture>

*Figura 5. Quota di turni con abbinamenti identici: confronto con bbpPairings (a sinistra) e il suo verificatore (a destra)*

Questo motore non è approvato né certificato dalla FIDE.

## Riferimenti bibliografici

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Documentazione completa (in inglese)](../../README.md)

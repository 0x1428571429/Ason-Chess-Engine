# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
[繁體中文](zh-Hant.md) ·
[Español](es.md) ·
[Français](fr.md) ·
[Deutsch](de.md) ·
[Italiano](it.md) ·
**Português** ·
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

## Resumo

O Ason-Chess-Engine é um motor de emparceiramento de código aberto para torneios de xadrez. Implementa o sistema holandês da FIDE (C.04.3) e determina os emparceiramentos e as cores de cada ronda. Não é um motor de jogo.

## 1. Características

- **Otimização exata.** Os critérios do sistema holandês são codificados, na ordem oficial de prioridade, num único peso para cada par possível. O emparceiramento da ronda é obtido por um emparelhamento de peso máximo, com uma versão incremental do algoritmo de Edmonds.
- **Portabilidade.** Escrito em Rust, sem dependências externas. O mesmo código é executado em aplicações de computador e, compilado para WebAssembly, em navegadores. Todos os cálculos são locais; não é necessário servidor.
- **Regras de torneio.** Suporta a aceleração Baku, ausências, byes, pares proibidos e sistemas de pontuação configuráveis, como 3/1/0.
- **Determinismo e segurança.** Dados idênticos produzem sempre os mesmos emparceiramentos. A biblioteca não contém código unsafe nem processa nomes de jogadores.
- **Apoio ao árbitro.** Indica a preferência de cor e as flutuações de cada jogador para verificação e gera dados TRF para outros programas de emparceiramento.
- **Licença.** Apache License 2.0, que permite a utilização comercial.

## 2. Desempenho

Comparação com o bbpPairings num MacBook com processador Apple, em 49 rondas de 64 a 2000 jogadores. Os emparceiramentos foram idênticos nas 49 rondas e este motor foi mais rápido em todas elas. Na ronda mais lenta de cada dimensão, o fator de aceleração situou-se entre 2.6 e 8.3.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Tempo por ronda com 1000 jogadores, em segundos" width="840">
</picture>

*Figura 1. Tempo por ronda com 1000 jogadores, em segundos*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Tempo total de emparceiramento de um torneio de 11 rondas com 1000 jogadores" width="840">
</picture>

*Figura 2. Tempo total de emparceiramento de um torneio de 11 rondas com 1000 jogadores*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Aceleração face ao bbpPairings na ronda mais lenta, por número de jogadores" width="840">
</picture>

*Figura 3. Aceleração face ao bbpPairings na ronda mais lenta, por número de jogadores*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Aceleração face ao bbpPairings na primeira ronda, por número de jogadores" width="840">
</picture>

*Figura 4. Aceleração face ao bbpPairings na primeira ronda, por número de jogadores*

## 3. Verificação

- **Comparação com o bbpPairings**, o motor C++ de código aberto de que este motor deriva: 4000 torneios simulados, 25381 rondas; todos os emparceiramentos e cores idênticos.
- **Casos de teste publicados**: todos os casos do sistema holandês distribuídos com o bbpPairings são aprovados.
- **Verificação independente**: 1935 torneios gerados aleatoriamente, 15482 rondas, examinados com o verificador do bbpPairings; sem discrepâncias.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Proporção de rondas com emparceiramentos idênticos: comparação com o bbpPairings (à esquerda) e o seu verificador (à direita)" width="840">
</picture>

*Figura 5. Proporção de rondas com emparceiramentos idênticos: comparação com o bbpPairings (à esquerda) e o seu verificador (à direita)*

Este motor não é reconhecido nem certificado pela FIDE.

## Referências

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Documentação completa (em inglês)](../../README.md)

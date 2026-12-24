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

Comparação com o bbpPairings numa máquina virtual Linux x86-64 (Intel Xeon, 2.1 GHz, um núcleo utilizado), em 51 rondas de 64 a 2000 jogadores (com 2000, as 4 primeiras). Os emparceiramentos foram idênticos nas 51 rondas e este motor foi mais rápido em todas. Na ronda mais lenta de cada dimensão, a aceleração situou-se entre 2.9 e 7.3. A memória máxima foi menor em todas as dimensões: 19.7 MB contra 129.9 MB com 1000 jogadores e 58.8 MB contra 335.7 MB com 2000.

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

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Memória máxima em MB, por número de jogadores" width="840">
</picture>

*Figura 5. Memória máxima em MB, por número de jogadores*

## 3. Verificação

- **Comparação com o bbpPairings**, o motor C++ de código aberto a partir do qual este motor foi portado: 9999 torneios simulados, 63538 rondas; todos os emparceiramentos e cores idênticos.
- **Casos de teste publicados**: 498 casos com o emparceiramento esperado; 486 (até 12 jogadores) são conferidos com o verificador de regras e o bbpPairings, e 12 maiores com o bbpPairings.
- **Verificação independente**: um verificador escrito a partir do texto das regras, sem código comum com o motor; 60000 torneios de 2 a 12 jogadores, 268472 rondas, sem discrepâncias.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Proporção de rondas com emparceiramentos idênticos: face ao bbpPairings (esquerda) e ao verificador de regras (direita)" width="840">
</picture>

*Figura 6. Proporção de rondas com emparceiramentos idênticos: face ao bbpPairings (esquerda) e ao verificador de regras (direita)*

Este motor não é reconhecido nem certificado pela FIDE.

## Referências

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Documentação completa (em inglês)](../../README.md)

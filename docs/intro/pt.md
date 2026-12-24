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

Um motor de código aberto que emparceira torneios de xadrez segundo o sistema suíço holandês da FIDE. Decide quem joga contra quem; não joga xadrez.

## O que o torna forte

- **Ótimo exato, não tentativa e erro.** Os critérios do sistema holandês são codificados, na ordem oficial de prioridade, num único peso por cada par possível; um emparelhamento de peso máximo dá a melhor ronda.
- **Rápido.** Um algoritmo de Edmonds incremental continua a partir da última solução em vez de recomeçar do zero. Nas nossas medições, a ronda mais lenta foi 2.6 a 8 vezes mais rápida do que no bbpPairings: com 1000 jogadores, 5.9 s contra 49 s.
- **Funciona em todo o lado.** Rust puro, sem dependências. O mesmo código serve aplicações de computador e, como WebAssembly, o navegador. Tudo é calculado localmente, sem servidor.
- **Feito para torneios reais.** Aceleração Baku, ausências, byes, pares proibidos e sistemas de pontos como 3/1/0.

**Segundos por ronda com 1000 jogadores (menos é melhor)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Segundos por ronda com 1000 jogadores (menos é melhor)" width="840">
</picture>

**Ronda mais lenta: quantas vezes mais rápida do que o bbpPairings, por número de jogadores**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Ronda mais lenta: quantas vezes mais rápida do que o bbpPairings, por número de jogadores" width="840">
</picture>

## Com o que é comparado nos testes

- **bbpPairings**, o motor C++ de código aberto de que deriva: 4000 torneios simulados, 25381 rondas, todos os pares e cores idênticos.
- **Os casos de teste do sistema holandês publicados com o bbpPairings**: todos passaram.
- **O verificador independente do bbpPairings**: 1935 torneios aleatórios, 15482 rondas, nenhuma diferença.

Não é reconhecido nem certificado pela FIDE.

[Documentação completa (em inglês)](../../README.md)

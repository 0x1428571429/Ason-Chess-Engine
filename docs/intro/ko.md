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
[Română](ro.md) ·
[Ελληνικά](el.md) ·
[Türkçe](tr.md) ·
[العربية](ar.md) ·
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
**한국어**

FIDE 더치 스위스 방식으로 체스 대회의 대진을 짜는 오픈소스 엔진입니다. 누가 누구와 둘지를 정하며, 체스를 두지는 않습니다.

## 강점

- **시행착오가 아닌 정확한 최적해.** 더치 방식의 기준을 공식 우선순위 그대로 가능한 대진마다 하나의 가중치로 담고, 최대 가중치 매칭으로 가장 좋은 라운드를 구합니다.
- **빠릅니다.** 증분식 Edmonds 알고리즘이 처음부터 다시 하지 않고 이전 해에서 이어서 계산합니다. 자체 측정에서 가장 느린 라운드가 bbpPairings보다 2.6~8배 빨랐습니다. 1000명일 때 49초 대 5.9초입니다.
- **모든 라운드에서 앞섭니다.** 측정한 49개 라운드 모두에서 더 빠르고 대진은 항상 같습니다. 첫 라운드에서는 최대 39배 빠릅니다.
- **어디서나 실행됩니다.** 의존성이 없는 순수 Rust입니다. 같은 코드가 데스크톱 앱에서도, WebAssembly로 브라우저에서도 실행됩니다. 모든 계산은 기기에서 이루어지며 서버가 필요 없습니다.
- **실제 대회를 위해.** 바쿠 가속, 결석, 부전승, 금지된 대진, 3/1/0 같은 점수 방식을 지원합니다.
- **믿을 수 있습니다.** 같은 입력은 항상 같은 대진을 만듭니다. 라이브러리에는 unsafe 코드가 없고 선수 이름을 전혀 보지 않습니다.
- **심판을 돕습니다.** 점검을 위해 선수별 색 선호와 플로트를 알려 주고, 다른 프로그램이 읽는 TRF 데이터를 씁니다.
- **자유롭게 쓸 수 있습니다.** Apache 2.0이며 상용 제품에도 가능합니다. Linux, macOS, Windows에서 자동으로 테스트합니다.

**1000명일 때 라운드당 시간(초, 낮을수록 좋음)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000명일 때 라운드당 시간(초, 낮을수록 좋음)" width="840">
</picture>

**대회 전체(1000명, 11라운드)의 총 대진 시간**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="대회 전체(1000명, 11라운드)의 총 대진 시간" width="840">
</picture>

**가장 느린 라운드가 bbpPairings보다 몇 배 빠른지(참가자 수별)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="가장 느린 라운드가 bbpPairings보다 몇 배 빠른지(참가자 수별)" width="840">
</picture>

**첫 라운드가 bbpPairings보다 몇 배 빠른지(참가자 수별)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="첫 라운드가 bbpPairings보다 몇 배 빠른지(참가자 수별)" width="840">
</picture>

## 무엇과 비교해 테스트하나

- **bbpPairings**(이 엔진의 원본인 오픈소스 C++ 엔진): 모의 대회 4000개, 25381라운드에서 대진과 색이 모두 일치.
- **bbpPairings와 함께 공개된 더치 방식 테스트 사례**: 모두 통과.
- **bbpPairings의 독립 검사 프로그램**: 무작위 대회 1935개, 15482라운드에서 차이 없음.

**대진이 완전히 일치한 라운드: bbpPairings와 비교(왼쪽), 그 독립 검사 프로그램으로 확인(오른쪽)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="대진이 완전히 일치한 라운드: bbpPairings와 비교(왼쪽), 그 독립 검사 프로그램으로 확인(오른쪽)" width="840">
</picture>

FIDE의 승인이나 인증을 받지 않았습니다.

[전체 문서(영어)](../../README.md)

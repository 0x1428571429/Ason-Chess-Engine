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

## 초록

Ason-Chess-Engine은 체스 대회를 위한 오픈소스 대진 엔진입니다. FIDE 더치 방식(C.04.3)을 구현하며, 각 라운드의 대진과 색을 결정합니다. 체스를 두는 엔진이 아닙니다.

## 1. 주요 특징

- **정확한 최적화.** 더치 방식의 기준을 공식 우선순위에 따라 가능한 대진마다 하나의 가중치로 부호화합니다. 라운드의 대진은 Edmonds 알고리즘의 증분 형태로 계산한 최대 가중치 매칭에서 얻습니다.
- **이식성.** Rust로 작성되었으며 외부 의존성이 없습니다. 동일한 코드가 데스크톱 애플리케이션에서 실행되고, WebAssembly로 컴파일하면 웹 브라우저에서도 실행됩니다. 모든 계산은 로컬에서 수행되며 서버가 필요하지 않습니다.
- **대회 규정.** 바쿠 가속, 결석, 부전승, 금지된 대진 및 3/1/0과 같은 설정 가능한 점수 방식을 지원합니다.
- **결정성과 안전성.** 동일한 입력은 항상 동일한 대진을 산출합니다. 라이브러리에는 unsafe 코드가 없으며 선수 이름을 처리하지 않습니다.
- **심판 지원.** 검증을 위해 선수별 색 선호와 플로트를 제공하고, 다른 대진 프로그램에서 사용할 TRF 데이터를 생성합니다.
- **라이선스.** 상업적 사용을 허용하는 Apache License 2.0입니다.

## 2. 성능

Linux x86-64 가상 머신(Intel Xeon 2.1 GHz, 코어 1개 사용)에서 bbpPairings와 비교하였다. 64명에서 2000명까지 총 51라운드이며 2000명은 처음 4라운드이다. 51라운드 모두에서 대진이 일치했고, 본 엔진이 모든 라운드에서 더 빨랐다. 각 규모에서 가장 오래 걸린 라운드의 속도 향상은 2.9~7.3배였다. 최대 메모리는 모든 규모에서 더 적었으며, 1000명에서 129.9 MB 대비 19.7 MB, 2000명에서 335.7 MB 대비 58.8 MB였다.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000명 규모의 라운드별 소요 시간(초)" width="840">
</picture>

*그림 1. 1000명 규모의 라운드별 소요 시간(초)*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="1000명, 11라운드 대회의 총 대진 소요 시간" width="840">
</picture>

*그림 2. 1000명, 11라운드 대회의 총 대진 소요 시간*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="가장 오래 걸린 라운드의 bbpPairings 대비 속도 향상(참가자 수별)" width="840">
</picture>

*그림 3. 가장 오래 걸린 라운드의 bbpPairings 대비 속도 향상(참가자 수별)*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="첫 라운드의 bbpPairings 대비 속도 향상(참가자 수별)" width="840">
</picture>

*그림 4. 첫 라운드의 bbpPairings 대비 속도 향상(참가자 수별)*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="인원별 최대 메모리(MB)" width="840">
</picture>

*그림 5. 인원별 최대 메모리(MB)*

## 3. 검증

- **bbpPairings와의 비교**(본 엔진의 이식 원본인 오픈 소스 C++ 엔진): 모의 대회 9999개, 63538라운드에서 모든 대진과 색이 일치하였다.
- **공개 테스트 사례**: 기대 대진이 포함된 498건. 이 중 486건(12명 이하)은 규칙 검사 프로그램과 bbpPairings 모두로, 더 큰 12건은 bbpPairings로 확인하였다.
- **독립 검증**: 규칙 조문에 따라 작성되고 엔진과 코드를 공유하지 않는 검사 프로그램. 2~12명 대회 60000개, 268472라운드에서 차이가 없었다.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="대진이 일치한 라운드의 비율: bbpPairings와의 비교(왼쪽), 규칙 검사 프로그램과의 비교(오른쪽)" width="840">
</picture>

*그림 6. 대진이 일치한 라운드의 비율: bbpPairings와의 비교(왼쪽), 규칙 검사 프로그램과의 비교(오른쪽)*

본 엔진은 FIDE의 승인이나 인증을 받지 않았습니다.

## 참고 문헌

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[전체 문서(영어)](../../README.md)

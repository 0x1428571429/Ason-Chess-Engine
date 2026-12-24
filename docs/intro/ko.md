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
- **어디서나 실행됩니다.** 의존성이 없는 순수 Rust입니다. 같은 코드가 데스크톱 앱에서도, WebAssembly로 브라우저에서도 실행됩니다. 모든 계산은 기기에서 이루어지며 서버가 필요 없습니다.
- **실제 대회를 위해.** 바쿠 가속, 결석, 부전승, 금지된 대진, 3/1/0 같은 점수 방식을 지원합니다.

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

## 무엇과 비교해 테스트하나

- **bbpPairings**(이 엔진의 원본인 오픈소스 C++ 엔진): 모의 대회 4000개, 25381라운드에서 대진과 색이 모두 일치.
- **bbpPairings와 함께 공개된 더치 방식 테스트 사례**: 모두 통과.
- **bbpPairings의 독립 검사 프로그램**: 무작위 대회 1935개, 15482라운드에서 차이 없음.

FIDE의 승인이나 인증을 받지 않았습니다.

[전체 문서(영어)](../../README.md)

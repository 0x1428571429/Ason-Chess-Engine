# Ason-Chess-Engine

[English](../../README.md) ·
**简体中文** ·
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
[한국어](ko.md)

开源的国际象棋赛事编排引擎，按 FIDE 荷兰制瑞士制规则决定每一轮谁对谁。它只负责编排，不会下棋。

## 强在哪里

- **精确求最优，不靠试凑。** 荷兰制的各条准则按官方优先级写进每个可能对阵的一个权重，再用最大权匹配求出整轮的最优编排。
- **快。** 增量式 Edmonds 带花树算法：情况变化后从上一次的解继续算，不必从头再来。实测最慢一轮比 bbpPairings 快 2.6 到 8 倍：1000 人时 5.9 秒，对方 49 秒。
- **每一轮都领先。** 实测的 49 轮全部更快，编排结果全部一致；第一轮最多快 39 倍。
- **到处能跑。** 纯 Rust，无依赖。同一套代码既用于桌面软件，也能编译成 WebAssembly 在浏览器里运行。全部在本地计算，不需要服务器。
- **适应真实比赛。** 支持 Baku 加速、缺席、轮空、禁止对阵，以及 3/1/0 等计分方式。
- **可靠。** 同样的输入永远得到同样的编排。库中没有 unsafe 代码，也从不接触棋手姓名。
- **帮裁判核对。** 给出每位棋手的颜色倾向和升降组情况供检查，并能导出其他编排软件可读的 TRF 数据。
- **免费可用。** Apache 2.0 许可，商业产品也能用。在 Linux、macOS 和 Windows 上自动测试。

**1000 人时每一轮的用时（秒，越低越好）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 人时每一轮的用时（秒，越低越好）" width="840">
</picture>

**1000 人、11 轮整场比赛的编排总用时**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="1000 人、11 轮整场比赛的编排总用时" width="840">
</picture>

**最慢一轮比 bbpPairings 快多少倍（按人数）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="最慢一轮比 bbpPairings 快多少倍（按人数）" width="840">
</picture>

**第一轮比 bbpPairings 快多少倍（按人数）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="第一轮比 bbpPairings 快多少倍（按人数）" width="840">
</picture>

## 测试对标什么

- **bbpPairings**，本引擎移植所依据的开源 C++ 引擎：4000 场模拟赛事、25381 轮，对阵和颜色全部一致。
- **随 bbpPairings 发布的荷兰制测试用例**：全部通过。
- **bbpPairings 的独立检查程序**：检查了 1935 场随机赛事、15482 轮，没有差异。

**编排完全一致的轮数：与 bbpPairings 对比（左），由其独立检查程序核对（右）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="编排完全一致的轮数：与 bbpPairings 对比（左），由其独立检查程序核对（右）" width="840">
</picture>

本引擎未获 FIDE 认可或认证。

[完整文档（英文）](../../README.md)

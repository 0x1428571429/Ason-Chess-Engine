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

## 摘要

Ason-Chess-Engine 是一款开源的国际象棋赛事编排引擎，实现了 FIDE 荷兰制（C.04.3），用于确定每一轮的对阵与执棋颜色。本引擎不具备对弈功能。

## 1. 主要特性

- **精确优化。** 荷兰制的各项准则按官方规定的优先级编码为每个可能对阵的单一权重，再以增量式 Edmonds 带花树算法求解最大权匹配，得出该轮编排。
- **可移植性。** 采用 Rust 编写，无外部依赖。同一套代码可用于桌面应用，亦可编译为 WebAssembly 在浏览器中运行。全部计算在本地完成，无需服务器。
- **赛事规则。** 支持 Baku 加速、缺席、轮空、禁止对阵，以及 3/1/0 等可配置的计分方式。
- **确定性与安全性。** 相同输入始终产生相同编排。库中不含 unsafe 代码，且不处理棋手姓名。
- **裁判支持。** 提供每位棋手的颜色倾向与升降组信息以供核查，并可生成供其他编排软件使用的 TRF 数据。
- **许可协议。** Apache License 2.0，允许商业使用。

## 2. 性能

在搭载 Apple 芯片的 MacBook 上与 bbpPairings 进行对比，规模为 64 至 2000 人，共 49 轮。两者在全部 49 轮中的编排结果一致，且本引擎每一轮用时均更短。以各规模下用时最长的一轮计，加速比为 2.6 至 8.3。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 人规模下各轮用时（秒）" width="840">
</picture>

*图 1　1000 人规模下各轮用时（秒）*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="1000 人、11 轮赛事的编排总用时" width="840">
</picture>

*图 2　1000 人、11 轮赛事的编排总用时*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="用时最长一轮相对 bbpPairings 的加速比（按人数）" width="840">
</picture>

*图 3　用时最长一轮相对 bbpPairings 的加速比（按人数）*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="第一轮相对 bbpPairings 的加速比（按人数）" width="840">
</picture>

*图 4　第一轮相对 bbpPairings 的加速比（按人数）*

## 3. 验证

- **与 bbpPairings 对比**（本引擎移植所依据的开源 C++ 引擎）：4000 场模拟赛事，共 25381 轮，对阵与颜色全部一致。
- **公开测试用例**：随 bbpPairings 发布的荷兰制测试用例全部通过。
- **独立检查**：使用 bbpPairings 的检查程序核验 1935 场随机生成的赛事，共 15482 轮，未发现差异。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="编排结果一致的轮次占比：与 bbpPairings 对比（左）；经其检查程序核验（右）" width="840">
</picture>

*图 5　编排结果一致的轮次占比：与 bbpPairings 对比（左）；经其检查程序核验（右）*

本引擎未获 FIDE 认可或认证。

## 参考文献

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[完整文档（英文）](../../README.md)

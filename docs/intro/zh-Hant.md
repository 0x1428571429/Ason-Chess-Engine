# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
**繁體中文** ·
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

Ason-Chess-Engine 是一款開源的西洋棋賽事編排引擎，實作 FIDE 荷蘭制（C.04.3），用於決定每一輪的對陣與執棋顏色。本引擎不具備對弈功能。

## 1. 主要特性

- **精確最佳化。** 荷蘭制的各項準則依官方規定的優先順序編碼為每個可能對陣的單一權重，再以增量式 Edmonds 帶花樹演算法求解最大權匹配，得出該輪編排。
- **可攜性。** 以 Rust 撰寫，無外部相依套件。同一套程式碼可用於桌面應用程式，亦可編譯為 WebAssembly 在瀏覽器中執行。全部計算於本機完成，無需伺服器。
- **賽事規則。** 支援 Baku 加速、缺席、輪空、禁止對陣，以及 3/1/0 等可設定的計分方式。
- **確定性與安全性。** 相同輸入始終產生相同編排。函式庫不含 unsafe 程式碼，且不處理棋手姓名。
- **裁判支援。** 提供每位棋手的顏色傾向與升降組資訊以供核查，並可產生供其他編排軟體使用的 TRF 資料。
- **授權條款。** Apache License 2.0，允許商業使用。

## 2. 效能

在 Linux x86-64 虛擬機器（Intel Xeon 2.1 GHz，僅使用一個核心）上與 bbpPairings 進行比較，規模為 64 至 2000 人，共 51 輪（2000 人測前 4 輪）。兩者在全部 51 輪中的編排結果一致，且本引擎每一輪用時均較短。以各規模下用時最長的一輪計，加速比為 2.9 至 7.3。各規模下峰值記憶體均較低：1000 人時為 19.7 MB 對 129.9 MB，2000 人時為 58.8 MB 對 335.7 MB。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 人規模下各輪用時（秒）" width="840">
</picture>

*圖 1　1000 人規模下各輪用時（秒）*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="1000 人、11 輪賽事的編排總用時" width="840">
</picture>

*圖 2　1000 人、11 輪賽事的編排總用時*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="用時最長一輪相對 bbpPairings 的加速比（依人數）" width="840">
</picture>

*圖 3　用時最長一輪相對 bbpPairings 的加速比（依人數）*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="第一輪相對 bbpPairings 的加速比（依人數）" width="840">
</picture>

*圖 4　第一輪相對 bbpPairings 的加速比（依人數）*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="各規模下的峰值記憶體（MB）" width="840">
</picture>

*圖 5　各規模下的峰值記憶體（MB）*

## 3. 驗證

- **與 bbpPairings 比較**（本引擎移植所依據的開源 C++ 引擎）：9999 場模擬賽事，共 63538 輪，對陣與顏色全部一致。
- **公開測試案例**：共 498 個，每個給出應有的下一輪對陣；其中 486 個（12 人以內）同時經規則核對程式與 bbpPairings 核對，其餘 12 個較大規模的案例以 bbpPairings 為準。
- **獨立核對**：依據規則條文撰寫、與本引擎不共用任何程式碼的核對程式；60000 場 2 至 12 人賽事，共 268472 輪，未發現差異。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="編排結果一致的輪次占比：與 bbpPairings 比較（左）；與規則核對程式比較（右）" width="840">
</picture>

*圖 6　編排結果一致的輪次占比：與 bbpPairings 比較（左）；與規則核對程式比較（右）*

本引擎未獲 FIDE 認可或認證。

## 參考文獻

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[完整文件（英文）](../../README.md)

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

開源的西洋棋賽事編排引擎，依 FIDE 荷蘭制瑞士制規則決定每一輪誰對誰。它只負責編排，不會下棋。

## 強在哪裡

- **精確求最佳解，不靠試湊。** 荷蘭制的各條準則依官方優先順序寫進每個可能對陣的一個權重，再以最大權匹配求出整輪的最佳編排。
- **快。** 增量式 Edmonds 帶花樹演算法：情況改變後從上一次的解繼續計算，不必從頭再來。實測最慢一輪比 bbpPairings 快 2.6 到 8 倍：1000 人時 5.9 秒，對方 49 秒。
- **每一輪都領先。** 實測的 49 輪全部更快，編排結果全部一致；第一輪最多快 39 倍。
- **到處能跑。** 純 Rust，無相依套件。同一套程式碼既用於桌面軟體，也能編譯成 WebAssembly 在瀏覽器中執行。全部在本機計算，不需要伺服器。
- **適應真實比賽。** 支援 Baku 加速、缺席、輪空、禁止對陣，以及 3/1/0 等計分方式。
- **可靠。** 同樣的輸入永遠得到同樣的編排。函式庫中沒有 unsafe 程式碼，也從不接觸棋手姓名。
- **幫裁判核對。** 給出每位棋手的顏色傾向與升降組情況供檢查，並能匯出其他編排軟體可讀的 TRF 資料。
- **免費可用。** Apache 2.0 授權，商業產品也能用。在 Linux、macOS 和 Windows 上自動測試。

**1000 人時每一輪的用時（秒，越低越好）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 人時每一輪的用時（秒，越低越好）" width="840">
</picture>

**1000 人、11 輪整場比賽的編排總用時**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="1000 人、11 輪整場比賽的編排總用時" width="840">
</picture>

**最慢一輪比 bbpPairings 快多少倍（按人數）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="最慢一輪比 bbpPairings 快多少倍（按人數）" width="840">
</picture>

**第一輪比 bbpPairings 快多少倍（按人數）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="第一輪比 bbpPairings 快多少倍（按人數）" width="840">
</picture>

## 測試以什麼為基準

- **bbpPairings**，本引擎移植所依據的開源 C++ 引擎：4000 場模擬賽事、25381 輪，對陣與顏色全部一致。
- **隨 bbpPairings 發布的荷蘭制測試案例**：全部通過。
- **bbpPairings 的獨立檢查程式**：檢查了 1935 場隨機賽事、15482 輪，沒有差異。

**編排完全一致的輪數：與 bbpPairings 對比（左），由其獨立檢查程式核對（右）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="編排完全一致的輪數：與 bbpPairings 對比（左），由其獨立檢查程式核對（右）" width="840">
</picture>

本引擎未獲 FIDE 認可或認證。

[完整文件（英文）](../../README.md)

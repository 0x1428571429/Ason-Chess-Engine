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
- **到處能跑。** 純 Rust，無相依套件。同一套程式碼既用於桌面軟體，也能編譯成 WebAssembly 在瀏覽器中執行。全部在本機計算，不需要伺服器。
- **適應真實比賽。** 支援 Baku 加速、缺席、輪空、禁止對陣，以及 3/1/0 等計分方式。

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

## 測試以什麼為基準

- **bbpPairings**，本引擎移植所依據的開源 C++ 引擎：4000 場模擬賽事、25381 輪，對陣與顏色全部一致。
- **隨 bbpPairings 發布的荷蘭制測試案例**：全部通過。
- **bbpPairings 的獨立檢查程式**：檢查了 1935 場隨機賽事、15482 輪，沒有差異。

本引擎未獲 FIDE 認可或認證。

[完整文件（英文）](../../README.md)

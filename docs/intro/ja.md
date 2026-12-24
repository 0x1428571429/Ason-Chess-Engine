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
**日本語** ·
[한국어](ko.md)

FIDE のダッチ方式スイス式ルールでチェス大会の組み合わせを決めるオープンソースのエンジンです。誰と誰が対戦するかを決めるもので、チェスは指しません。

## 強み

- **試行錯誤ではなく、厳密な最適解。** ダッチ方式の各基準を公式の優先順位のまま、ありうる対戦ごとに一つの重みに符号化し、最大重みマッチングで最良のラウンドを求めます。
- **速い。** 差分更新型の Edmonds アルゴリズムが、最初からやり直さず前回の解から続けて計算します。当方の測定では、最も遅いラウンドで bbpPairings の 2.6～8 倍の速さでした。1000 人で 49 秒に対し 5.9 秒です。
- **どこでも動く。** 依存ライブラリのない純粋な Rust です。同じコードがデスクトップアプリでも、WebAssembly としてブラウザーでも動きます。計算はすべて手元で行い、サーバーは不要です。
- **実際の大会のために。** バクー方式の加速、欠席、不戦（バイ）、禁止された対戦、3/1/0 などの得点方式に対応します。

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

## テストの比較対象

- **bbpPairings**（移植元であるオープンソースの C++ エンジン）：模擬大会 4000、25381 ラウンドで、対戦と色がすべて一致。
- **bbpPairings とともに公開されているダッチ方式のテストケース**：すべて合格。
- **bbpPairings の独立した検査プログラム**：ランダムな大会 1935、15482 ラウンドで相違なし。

FIDE の承認や認証は受けていません。

[詳しい文書（英語）](../../README.md)

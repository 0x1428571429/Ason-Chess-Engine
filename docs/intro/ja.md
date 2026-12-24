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
- **すべてのラウンドで先行。** 測定した 49 ラウンドすべてで速く、組み合わせは常に一致。第 1 ラウンドでは最大 39 倍の速さです。
- **どこでも動く。** 依存ライブラリのない純粋な Rust です。同じコードがデスクトップアプリでも、WebAssembly としてブラウザーでも動きます。計算はすべて手元で行い、サーバーは不要です。
- **実際の大会のために。** バクー方式の加速、欠席、不戦（バイ）、禁止された対戦、3/1/0 などの得点方式に対応します。
- **確実。** 同じ入力からは常に同じ組み合わせが得られます。ライブラリに unsafe コードはなく、選手の名前を扱うこともありません。
- **審判を助ける。** 確認用に各選手の色の優先度とフロートを示し、他のソフトが読める TRF データを書き出します。
- **自由に使える。** Apache 2.0 で、商用製品にも使えます。Linux、macOS、Windows で自動テストしています。

**1000 人のときの 1 ラウンドあたりの秒数（少ないほど良い）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 人のときの 1 ラウンドあたりの秒数（少ないほど良い）" width="840">
</picture>

**大会全体（1000 人、11 ラウンド）の組み合わせにかかる合計時間**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="大会全体（1000 人、11 ラウンド）の組み合わせにかかる合計時間" width="840">
</picture>

**最も遅いラウンドが bbpPairings の何倍速いか（参加人数別）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="最も遅いラウンドが bbpPairings の何倍速いか（参加人数別）" width="840">
</picture>

**第 1 ラウンドが bbpPairings の何倍速いか（参加人数別）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="第 1 ラウンドが bbpPairings の何倍速いか（参加人数別）" width="840">
</picture>

## テストの比較対象

- **bbpPairings**（移植元であるオープンソースの C++ エンジン）：模擬大会 4000、25381 ラウンドで、対戦と色がすべて一致。
- **bbpPairings とともに公開されているダッチ方式のテストケース**：すべて合格。
- **bbpPairings の独立した検査プログラム**：ランダムな大会 1935、15482 ラウンドで相違なし。

**組み合わせが完全に一致したラウンド：bbpPairings との比較（左）、その独立検査プログラムによる確認（右）**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="組み合わせが完全に一致したラウンド：bbpPairings との比較（左）、その独立検査プログラムによる確認（右）" width="840">
</picture>

FIDE の承認や認証は受けていません。

[詳しい文書（英語）](../../README.md)

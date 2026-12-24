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

## 要旨

Ason-Chess-Engine は、チェス大会のためのオープンソースの組み合わせエンジンです。FIDE ダッチ方式（C.04.3）を実装し、各ラウンドの対戦と色を決定します。チェスを指すエンジンではありません。

## 1. 特長

- **厳密な最適化。** ダッチ方式の各基準を、公式の優先順位に従い、可能な対戦ごとに単一の重みへ符号化します。ラウンドの組み合わせは、Edmonds のアルゴリズムの増分型により計算した最大重みマッチングから得られます。
- **移植性。** Rust で記述され、外部依存はありません。同一のコードがデスクトップアプリケーションで動作し、WebAssembly にコンパイルすることで Web ブラウザーでも動作します。計算はすべてローカルで行われ、サーバーは不要です。
- **大会規則。** バクー方式の加速、欠席、不戦（バイ）、対戦の禁止、および 3/1/0 などの設定可能な得点方式に対応します。
- **決定性と安全性。** 同一の入力からは常に同一の組み合わせが得られます。ライブラリは unsafe コードを含まず、選手の氏名を処理しません。
- **審判への支援。** 検証のために各選手の色の優先度とフロートを出力し、他の組み合わせソフトウェア向けの TRF データを生成します。
- **ライセンス。** Apache License 2.0。商用利用が可能です。

## 2. 性能

Linux x86-64 仮想マシン（Intel Xeon 2.1 GHz、使用コアは 1 つ）上で bbpPairings と比較した。64 名から 2000 名まで計 51 ラウンド（2000 名は最初の 4 ラウンド）。全 51 ラウンドで組み合わせは一致し、本エンジンはすべてのラウンドでより高速だった。各規模で最も時間のかかったラウンドの高速化率は 2.9〜7.3 倍。ピークメモリはすべての規模で少なく、1000 名では 129.9 MB に対し 19.7 MB、2000 名では 335.7 MB に対し 58.8 MB だった。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 人における各ラウンドの所要時間（秒）" width="840">
</picture>

*図 1　1000 人における各ラウンドの所要時間（秒）*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="1000 人、11 ラウンドの大会における組み合わせの総所要時間" width="840">
</picture>

*図 2　1000 人、11 ラウンドの大会における組み合わせの総所要時間*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="最も時間を要したラウンドの bbpPairings に対する高速化率（参加人数別）" width="840">
</picture>

*図 3　最も時間を要したラウンドの bbpPairings に対する高速化率（参加人数別）*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="第 1 ラウンドの bbpPairings に対する高速化率（参加人数別）" width="840">
</picture>

*図 4　第 1 ラウンドの bbpPairings に対する高速化率（参加人数別）*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="人数別のピークメモリ（MB）" width="840">
</picture>

*図 5　人数別のピークメモリ（MB）*

## 3. 検証

- **bbpPairings との比較**（本エンジンの移植元であるオープンソースの C++ エンジン）：シミュレーション大会 9999 件、63538 ラウンドで、組み合わせと手番はすべて一致。
- **公開テストケース**：期待される組み合わせを付けた 498 件。うち 486 件（12 名以下）はルール検査プログラムと bbpPairings の両方で、より大きい 12 件は bbpPairings で確認している。
- **独立した検査**：ルールの条文から書かれ、本エンジンとコードを共有しない検査プログラム。2〜12 名の大会 60000 件、268472 ラウンドで相違なし。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="組み合わせが一致したラウンドの割合：bbpPairings との比較（左）とルール検査プログラムとの比較（右）" width="840">
</picture>

*図 6　組み合わせが一致したラウンドの割合：bbpPairings との比較（左）とルール検査プログラムとの比較（右）*

本エンジンは FIDE の承認または認証を受けていません。

## 参考文献

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[詳細な文書（英語）](../../README.md)

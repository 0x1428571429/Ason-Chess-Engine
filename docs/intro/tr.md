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
**Türkçe** ·
[العربية](ar.md) ·
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

## Özet

Ason-Chess-Engine, satranç turnuvaları için açık kaynaklı bir eşleştirme motorudur. FIDE Hollanda sistemini (C.04.3) uygular ve her turun eşleşmelerini ve renklerini belirler. Satranç oynayan bir motor değildir.

## 1. Özellikler

- **Kesin eniyileme.** Hollanda sisteminin ölçütleri, resmî öncelik sırasıyla, olası her eşleşme için tek bir ağırlıkta kodlanır. Turun eşleştirmesi, Edmonds algoritmasının artımlı bir biçimiyle hesaplanan en büyük ağırlıklı eşlemeden elde edilir.
- **Taşınabilirlik.** Rust ile yazılmıştır, dış bağımlılığı yoktur. Aynı kod masaüstü uygulamalarında ve WebAssembly olarak derlendiğinde web tarayıcılarında çalışır. Tüm hesaplamalar yerel olarak yapılır; sunucu gerekmez.
- **Turnuva kuralları.** Bakü hızlandırmasını, katılmamaları, bye durumlarını, yasak eşleşmeleri ve 3/1/0 gibi ayarlanabilir puan sistemlerini destekler.
- **Belirlenimcilik ve güvenlik.** Aynı girdi her zaman aynı eşleştirmeyi üretir. Kitaplık unsafe kod içermez ve oyuncu adlarını işlemez.
- **Hakem desteği.** Denetim için her oyuncunun renk tercihini ve kaymalarını bildirir, diğer eşleştirme programları için TRF verisi üretir.
- **Lisans.** Ticari kullanıma izin veren Apache License 2.0.

## 2. Başarım

bbpPairings ile karşılaştırma, Apple işlemcili bir MacBook üzerinde, 64 ile 2000 arası oyuncuyla toplam 49 turda yapılmıştır. Eşleşmeler 49 turun tamamında aynıdır ve bu motor her turda daha hızlıdır. Her oyuncu sayısındaki en yavaş turda hızlanma 2.6 ile 8.3 kat arasındadır.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 oyuncuda tur başına süre, saniye" width="840">
</picture>

*Şekil 1. 1000 oyuncuda tur başına süre, saniye*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="1000 oyunculu, 11 turluk bir turnuvanın toplam eşleştirme süresi" width="840">
</picture>

*Şekil 2. 1000 oyunculu, 11 turluk bir turnuvanın toplam eşleştirme süresi*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="En yavaş turda bbpPairings’e göre hızlanma, oyuncu sayısına göre" width="840">
</picture>

*Şekil 3. En yavaş turda bbpPairings’e göre hızlanma, oyuncu sayısına göre*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="İlk turda bbpPairings’e göre hızlanma, oyuncu sayısına göre" width="840">
</picture>

*Şekil 4. İlk turda bbpPairings’e göre hızlanma, oyuncu sayısına göre*

## 3. Doğrulama

- **bbpPairings ile karşılaştırma** (bu motorun uyarlandığı açık kaynaklı C++ motoru): 4000 simüle turnuva, 25381 tur; tüm eşleşmeler ve renkler aynıdır.
- **Yayımlanmış testler**: bbpPairings ile dağıtılan tüm Hollanda sistemi testleri başarılıdır.
- **Bağımsız denetim**: Rastgele üretilen 1935 turnuva, 15482 tur, bbpPairings denetim programıyla incelenmiştir; fark bulunmamıştır.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Aynı eşleştirmeye sahip turların oranı: bbpPairings ile karşılaştırma (solda) ve onun denetim programı (sağda)" width="840">
</picture>

*Şekil 5. Aynı eşleştirmeye sahip turların oranı: bbpPairings ile karşılaştırma (solda) ve onun denetim programı (sağda)*

Bu motor FIDE tarafından onaylanmamış ve sertifikalandırılmamıştır.

## Kaynakça

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Tüm belgeler (İngilizce)](../../README.md)

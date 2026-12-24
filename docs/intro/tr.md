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

bbpPairings ile Linux x86-64 sanal makinesinde (Intel Xeon, 2.1 GHz, tek çekirdek kullanıldı) 64 ile 2000 oyuncu arasında 51 turda karşılaştırma yapılmıştır (2000 oyuncuda ilk 4 tur). Eşleştirmeler 51 turun tamamında aynı çıkmış ve bu motor her turda daha hızlı olmuştur. Her büyüklüğün en yavaş turunda hızlanma 2.9 ile 7.3 arasındadır. En yüksek bellek kullanımı her büyüklükte daha düşüktür: 1000 oyuncuda 129.9 MB yerine 19.7 MB, 2000 oyuncuda 335.7 MB yerine 58.8 MB.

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

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Oyuncu sayısına göre en yüksek bellek kullanımı (MB)" width="840">
</picture>

*Şekil 5. Oyuncu sayısına göre en yüksek bellek kullanımı (MB)*

## 3. Doğrulama

- **bbpPairings ile karşılaştırma** (bu motorun taşındığı açık kaynaklı C++ motoru): 9999 benzetilmiş turnuva, 63538 tur; tüm eşleştirmeler ve renkler aynı.
- **Yayımlanmış test durumları**: beklenen eşleştirmeyi içeren 498 durum; 486’sı (en çok 12 oyuncu) kural denetleyicisi ve bbpPairings ile, daha büyük 12’si bbpPairings ile doğrulanmıştır.
- **Bağımsız denetim**: kural metnine göre yazılmış, motorla ortak kodu olmayan bir program; 2 ile 12 oyunculu 60000 turnuva, 268472 tur, fark yok.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Aynı eşleştirmeye sahip turların oranı: bbpPairings ile (solda) ve kural denetleyicisiyle (sağda) karşılaştırma" width="840">
</picture>

*Şekil 6. Aynı eşleştirmeye sahip turların oranı: bbpPairings ile (solda) ve kural denetleyicisiyle (sağda) karşılaştırma*

Bu motor FIDE tarafından onaylanmamış ve sertifikalandırılmamıştır.

## Kaynakça

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Tüm belgeler (İngilizce)](../../README.md)

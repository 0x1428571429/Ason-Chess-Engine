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

Satranç turnuvalarını FIDE’nin Hollanda İsviçre sistemine göre eşleştiren açık kaynaklı bir motor. Kimin kiminle oynayacağına karar verir; satranç oynamaz.

## Gücü nereden geliyor

- **Deneme yanılma değil, kesin en iyi çözüm.** Hollanda sisteminin ölçütleri resmî öncelik sırasıyla her olası eşleşme için tek bir ağırlığa yazılır; en büyük ağırlıklı eşleme en iyi turu verir.
- **Hızlı.** Artımlı Edmonds algoritması baştan başlamak yerine önceki çözümden devam eder. Ölçümlerimizde en yavaş tur bbpPairings’e göre 2.6 ila 8 kat hızlıydı: 1000 oyuncuda 49 sn yerine 5.9 sn.
- **Her turda önde.** Ölçülen 49 turun hepsinde daha hızlı, eşleşmeler her zaman aynı; ilk turda 39 kata kadar daha hızlı.
- **Her yerde çalışır.** Bağımlılığı olmayan saf Rust. Aynı kod masaüstü programlarında ve WebAssembly olarak tarayıcıda çalışır. Her şey yerelde hesaplanır, sunucu gerekmez.
- **Gerçek turnuvalar için.** Bakü hızlandırması, katılmayanlar, bye, yasak eşleşmeler ve 3/1/0 gibi puan sistemleri.
- **Güvenilir.** Aynı girdi her zaman aynı eşleştirmeyi verir. Kitaplıkta unsafe kod yoktur ve oyuncu adlarını hiç görmez.
- **Hakeme yardımcı olur.** Denetim için her oyuncunun renk tercihini ve kaymalarını bildirir, diğer programların okuduğu TRF verisini yazar.
- **Serbestçe kullanılır.** Apache 2.0, ticari ürünlerde de. Linux, macOS ve Windows’ta otomatik test edilir.

**1000 oyuncuda tur başına saniye (az olan daha iyi)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 oyuncuda tur başına saniye (az olan daha iyi)" width="840">
</picture>

**Bütün bir turnuva, 1000 oyuncuyla 11 tur: toplam eşleştirme süresi**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Bütün bir turnuva, 1000 oyuncuyla 11 tur: toplam eşleştirme süresi" width="840">
</picture>

**En yavaş tur: oyuncu sayısına göre bbpPairings’ten kaç kat hızlı**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="En yavaş tur: oyuncu sayısına göre bbpPairings’ten kaç kat hızlı" width="840">
</picture>

**İlk tur: oyuncu sayısına göre bbpPairings’ten kaç kat hızlı**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="İlk tur: oyuncu sayısına göre bbpPairings’ten kaç kat hızlı" width="840">
</picture>

## Testlerde neyle karşılaştırılıyor

- **bbpPairings**, uyarlandığı açık kaynaklı C++ motoru: 4000 simüle turnuva, 25381 tur, tüm eşleşmeler ve renkler aynı.
- **bbpPairings ile yayımlanan Hollanda sistemi testleri**: hepsi geçti.
- **bbpPairings’in bağımsız denetim programı**: 1935 rastgele turnuva, 15482 tur, hiçbir fark yok.

**Eşleşmeleri aynı çıkan turlar: bbpPairings ile karşılaştırma (solda), onun bağımsız denetim programı (sağda)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Eşleşmeleri aynı çıkan turlar: bbpPairings ile karşılaştırma (solda), onun bağımsız denetim programı (sağda)" width="840">
</picture>

FIDE tarafından onaylanmamış ve sertifikalandırılmamıştır.

[Tüm belgeler (İngilizce)](../../README.md)

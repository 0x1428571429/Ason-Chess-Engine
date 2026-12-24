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
- **Her yerde çalışır.** Bağımlılığı olmayan saf Rust. Aynı kod masaüstü programlarında ve WebAssembly olarak tarayıcıda çalışır. Her şey yerelde hesaplanır, sunucu gerekmez.
- **Gerçek turnuvalar için.** Bakü hızlandırması, katılmayanlar, bye, yasak eşleşmeler ve 3/1/0 gibi puan sistemleri.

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

## Testlerde neyle karşılaştırılıyor

- **bbpPairings**, uyarlandığı açık kaynaklı C++ motoru: 4000 simüle turnuva, 25381 tur, tüm eşleşmeler ve renkler aynı.
- **bbpPairings ile yayımlanan Hollanda sistemi testleri**: hepsi geçti.
- **bbpPairings’in bağımsız denetim programı**: 1935 rastgele turnuva, 15482 tur, hiçbir fark yok.

FIDE tarafından onaylanmamış ve sertifikalandırılmamıştır.

[Tüm belgeler (İngilizce)](../../README.md)

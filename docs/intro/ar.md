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
**العربية** ·
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

<div dir="rtl">

محرك مفتوح المصدر لقرعة بطولات الشطرنج وفق النظام السويسري الهولندي للاتحاد الدولي FIDE. يحدد من يلعب ضد من، ولا يلعب الشطرنج.

## ما يميزه

- **حل أمثل دقيق، لا تجربة وخطأ.** تُرمَّز معايير النظام الهولندي، بترتيب أولويتها الرسمي، في وزن واحد لكل مواجهة ممكنة، ثم تعطي المطابقة ذات الوزن الأكبر أفضل جولة.
- **سريع.** خوارزمية Edmonds تزايدية تتابع من الحل السابق بدل البدء من جديد. في قياساتنا كانت أبطأ جولة أسرع من bbpPairings بمقدار 2.6 إلى 8 مرات: 5.9 ثانية مقابل 49 ثانية لـ 1000 لاعب.
- **يعمل في كل مكان.** مكتوب بلغة Rust وحدها دون اعتماديات. الشيفرة نفسها تعمل في برامج الحاسوب، وفي المتصفح بصيغة WebAssembly. كل الحساب محلي دون خادم.
- **للبطولات الحقيقية.** تسريع باكو، والغياب، والإعفاء من الجولة، والمواجهات الممنوعة، وأنظمة نقاط مثل 3/1/0.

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

## بماذا يُقارن في الاختبارات

- **bbpPairings**، محرك C++ المفتوح المصدر الذي نُقل عنه: 4000 بطولة محاكاة و25381 جولة، وكل المواجهات والألوان متطابقة.
- **حالات اختبار النظام الهولندي المنشورة مع bbpPairings**: نجحت كلها.
- **برنامج التحقق المستقل في bbpPairings**: 1935 بطولة عشوائية و15482 جولة دون أي فرق.

المحرك غير معتمد ولا مصدَّق من الاتحاد الدولي FIDE.

[التوثيق الكامل (بالإنجليزية)](../../README.md)

</div>

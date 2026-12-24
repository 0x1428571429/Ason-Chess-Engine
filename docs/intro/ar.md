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
- **متقدم في كل جولة.** أسرع في الجولات الـ 49 المقاسة كلها مع مواجهات متطابقة دائمًا، وفي الجولة الأولى أسرع حتى 39 مرة.
- **يعمل في كل مكان.** مكتوب بلغة Rust وحدها دون اعتماديات. الشيفرة نفسها تعمل في برامج الحاسوب، وفي المتصفح بصيغة WebAssembly. كل الحساب محلي دون خادم.
- **للبطولات الحقيقية.** تسريع باكو، والغياب، والإعفاء من الجولة، والمواجهات الممنوعة، وأنظمة نقاط مثل 3/1/0.
- **موثوق.** المدخلات نفسها تعطي القرعة نفسها دائمًا. لا تحتوي المكتبة على شيفرة unsafe ولا ترى أسماء اللاعبين أبدًا.
- **يساعد الحكم.** يعرض تفضيل اللون وحالات الانتقال بين المجموعات لكل لاعب للمراجعة، ويكتب بيانات TRF التي تقرؤها البرامج الأخرى.
- **حر الاستخدام.** رخصة Apache 2.0، حتى في المنتجات التجارية. يُختبر تلقائيًا على Linux وmacOS وWindows.

**عدد الثواني لكل جولة مع 1000 لاعب (الأقل أفضل)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="عدد الثواني لكل جولة مع 1000 لاعب (الأقل أفضل)" width="840">
</picture>

**بطولة كاملة من 11 جولة مع 1000 لاعب: إجمالي وقت القرعة**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="بطولة كاملة من 11 جولة مع 1000 لاعب: إجمالي وقت القرعة" width="840">
</picture>

**أبطأ جولة: كم مرة أسرع من bbpPairings بحسب عدد اللاعبين**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="أبطأ جولة: كم مرة أسرع من bbpPairings بحسب عدد اللاعبين" width="840">
</picture>

**الجولة الأولى: كم مرة أسرع من bbpPairings بحسب عدد اللاعبين**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="الجولة الأولى: كم مرة أسرع من bbpPairings بحسب عدد اللاعبين" width="840">
</picture>

## بماذا يُقارن في الاختبارات

- **bbpPairings**، محرك C++ المفتوح المصدر الذي نُقل عنه: 4000 بطولة محاكاة و25381 جولة، وكل المواجهات والألوان متطابقة.
- **حالات اختبار النظام الهولندي المنشورة مع bbpPairings**: نجحت كلها.
- **برنامج التحقق المستقل في bbpPairings**: 1935 بطولة عشوائية و15482 جولة دون أي فرق.

**الجولات ذات المواجهات المتطابقة: مقارنةً بـ bbpPairings (يسارًا)، وبحسب برنامج التحقق المستقل فيه (يمينًا)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="الجولات ذات المواجهات المتطابقة: مقارنةً بـ bbpPairings (يسارًا)، وبحسب برنامج التحقق المستقل فيه (يمينًا)" width="840">
</picture>

المحرك غير معتمد ولا مصدَّق من الاتحاد الدولي FIDE.

[التوثيق الكامل (بالإنجليزية)](../../README.md)

</div>

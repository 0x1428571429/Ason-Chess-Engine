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

## الملخص

‏Ason-Chess-Engine محرك مفتوح المصدر لإجراء قرعة بطولات الشطرنج. يطبق النظام الهولندي للاتحاد الدولي للشطرنج FIDE (C.04.3)، ويحدد المواجهات والألوان في كل جولة. وهو ليس محركًا للعب الشطرنج.

## 1. الخصائص

- **تحسين دقيق.** تُرمَّز معايير النظام الهولندي، وفق ترتيب أولويتها الرسمي، في وزن واحد لكل مواجهة ممكنة. وتُستخرج قرعة الجولة من مطابقة ذات وزن أعظم تُحسب بصيغة تزايدية من خوارزمية Edmonds.
- **قابلية النقل.** مكتوب بلغة Rust دون اعتماديات خارجية. تعمل الشيفرة نفسها في تطبيقات سطح المكتب، وفي متصفحات الويب بعد تحويلها إلى WebAssembly. تُجرى جميع الحسابات محليًا، ولا يلزم خادم.
- **قواعد البطولات.** يدعم تسريع باكو، والغياب، والإعفاء من الجولة، والمواجهات الممنوعة، وأنظمة نقاط قابلة للضبط مثل 3/1/0.
- **الحتمية والأمان.** تعطي المدخلات المتطابقة القرعة نفسها دائمًا. لا تحتوي المكتبة على شيفرة unsafe ولا تعالج أسماء اللاعبين.
- **دعم الحكام.** يعرض تفضيل اللون وحالات الانتقال بين المجموعات لكل لاعب لأغراض التحقق، وينتج بيانات TRF لبرامج القرعة الأخرى.
- **الترخيص.** رخصة Apache License 2.0 التي تسمح بالاستخدام التجاري.

## 2. الأداء

أُجريت المقارنة مع bbpPairings على آلة افتراضية Linux x86-64 (معالج Intel Xeon بتردد 2.1 GHz، باستخدام نواة واحدة) في 51 جولة، بعدد لاعبين من 64 إلى 2000 (مع 2000 لاعب: الجولات الأربع الأولى). تطابقت المواجهات في الجولات الـ 51 كلها، وكان هذا المحرك أسرع في كل منها. وفي أبطأ جولة لكل عدد من اللاعبين تراوح معامل التسريع بين 2.9 و7.3. وكانت ذروة الذاكرة أقل عند كل حجم: 19.7 MB مقابل 129.9 MB مع 1000 لاعب، و58.8 MB مقابل 335.7 MB مع 2000.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="الزمن لكل جولة مع 1000 لاعب، بالثواني" width="840">
</picture>

*الشكل 1. الزمن لكل جولة مع 1000 لاعب، بالثواني*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="إجمالي زمن القرعة لبطولة من 11 جولة مع 1000 لاعب" width="840">
</picture>

*الشكل 2. إجمالي زمن القرعة لبطولة من 11 جولة مع 1000 لاعب*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="معامل التسريع مقارنةً بـ bbpPairings في أبطأ جولة، بحسب عدد اللاعبين" width="840">
</picture>

*الشكل 3. معامل التسريع مقارنةً بـ bbpPairings في أبطأ جولة، بحسب عدد اللاعبين*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="معامل التسريع مقارنةً بـ bbpPairings في الجولة الأولى، بحسب عدد اللاعبين" width="840">
</picture>

*الشكل 4. معامل التسريع مقارنةً بـ bbpPairings في الجولة الأولى، بحسب عدد اللاعبين*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="ذروة الذاكرة بالميغابايت بحسب عدد اللاعبين" width="840">
</picture>

*الشكل 5. ذروة الذاكرة بالميغابايت بحسب عدد اللاعبين*

## 3. التحقق

- **المقارنة مع bbpPairings**، محرك C++ المفتوح المصدر الذي نُقل عنه هذا المحرك: 9999 بطولة محاكاة، و63538 جولة؛ جميع المواجهات والألوان متطابقة.
- **حالات الاختبار المنشورة**: 498 حالة مع القرعة المتوقعة؛ 486 منها (حتى 12 لاعبًا) مدققة ببرنامج فحص القواعد وببرنامج bbpPairings، و12 أكبر منها ببرنامج bbpPairings.
- **التدقيق المستقل**: برنامج كُتب من نص القواعد ولا يشترك في أي شيفرة مع المحرك؛ 60000 بطولة من 2 إلى 12 لاعبًا، و268472 جولة، دون أي اختلاف.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="نسبة الجولات ذات القرعة المتطابقة: المقارنة مع bbpPairings (يسارًا) ومع برنامج فحص القواعد (يمينًا)" width="840">
</picture>

*الشكل 6. نسبة الجولات ذات القرعة المتطابقة: المقارنة مع bbpPairings (يسارًا) ومع برنامج فحص القواعد (يمينًا)*

هذا المحرك غير معتمد ولا مصدَّق من الاتحاد الدولي للشطرنج FIDE.

## المراجع

<div dir="ltr">

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

</div>

[التوثيق الكامل (بالإنجليزية)](../../README.md)

</div>

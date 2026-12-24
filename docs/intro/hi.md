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
**हिन्दी** ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

शतरंज टूर्नामेंटों की जोड़ियाँ FIDE की डच स्विस प्रणाली से बनाने वाला ओपन-सोर्स इंजन। यह तय करता है कि कौन किससे खेलेगा; यह खुद शतरंज नहीं खेलता।

## इसकी ताकत

- **सटीक सर्वोत्तम हल, अटकल नहीं।** डच प्रणाली के मानदंड अपनी आधिकारिक प्राथमिकता के क्रम में हर संभव जोड़ी के एक ही भार में लिखे जाते हैं; अधिकतम भार वाला मिलान सबसे अच्छा राउंड देता है।
- **तेज़।** Edmonds का इंक्रिमेंटल एल्गोरिदम शुरू से गिनने के बजाय पिछले हल से आगे बढ़ता है। हमारे मापन में सबसे धीमा राउंड bbpPairings से 2.6 से 8 गुना तेज़ रहा: 1000 खिलाड़ियों पर 49 सेकंड के मुकाबले 5.9 सेकंड।
- **हर जगह चलता है।** शुद्ध Rust, कोई निर्भरता नहीं। वही कोड डेस्कटॉप ऐप में और WebAssembly के रूप में ब्राउज़र में चलता है। सारी गणना आपके डिवाइस पर होती है, सर्वर नहीं चाहिए।
- **असली टूर्नामेंटों के लिए।** बाकू एक्सेलेरेशन, अनुपस्थिति, बाई, वर्जित जोड़ियाँ और 3/1/0 जैसी अंक प्रणालियाँ।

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

## जाँच किससे की जाती है

- **bbpPairings**, वह ओपन-सोर्स C++ इंजन जिससे इसे पोर्ट किया गया: 4000 सिम्युलेटेड टूर्नामेंट, 25381 राउंड, सभी जोड़ियाँ और रंग समान।
- **bbpPairings के साथ प्रकाशित डच प्रणाली के टेस्ट केस**: सभी सफल।
- **bbpPairings का स्वतंत्र जाँच प्रोग्राम**: 1935 यादृच्छिक टूर्नामेंट, 15482 राउंड, कोई अंतर नहीं।

इसे FIDE की मान्यता या प्रमाणन प्राप्त नहीं है।

[पूरा दस्तावेज़ (अंग्रेज़ी में)](../../README.md)

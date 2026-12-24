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

## सारांश

Ason-Chess-Engine शतरंज टूर्नामेंटों के लिए एक ओपन-सोर्स पेयरिंग इंजन है। यह FIDE की डच प्रणाली (C.04.3) लागू करता है और प्रत्येक राउंड की जोड़ियाँ तथा रंग निर्धारित करता है। यह शतरंज खेलने वाला इंजन नहीं है।

## 1. विशेषताएँ

- **सटीक इष्टतमीकरण।** डच प्रणाली के मानदंड, आधिकारिक प्राथमिकता क्रम में, प्रत्येक संभावित जोड़ी के एकल भार में कूटबद्ध किए जाते हैं। राउंड की जोड़ियाँ अधिकतम भार मिलान से प्राप्त होती हैं, जिसकी गणना Edmonds के एल्गोरिदम के इंक्रिमेंटल रूप से होती है।
- **सुवाह्यता।** Rust में लिखित, बिना बाहरी निर्भरता के। वही कोड डेस्कटॉप अनुप्रयोगों में और WebAssembly में संकलित होकर वेब ब्राउज़रों में चलता है। सभी गणनाएँ स्थानीय रूप से होती हैं; सर्वर की आवश्यकता नहीं है।
- **टूर्नामेंट नियम।** बाकू एक्सेलेरेशन, अनुपस्थिति, बाई, वर्जित जोड़ियाँ तथा 3/1/0 जैसी विन्यास योग्य अंक प्रणालियाँ समर्थित हैं।
- **नियतता और सुरक्षा।** समान इनपुट से सदैव समान जोड़ियाँ प्राप्त होती हैं। लाइब्रेरी में unsafe कोड नहीं है और वह खिलाड़ियों के नाम संसाधित नहीं करती।
- **आर्बिटर सहायता।** सत्यापन हेतु प्रत्येक खिलाड़ी की रंग वरीयता और फ़्लोट बताता है तथा अन्य पेयरिंग प्रोग्रामों के लिए TRF डेटा तैयार करता है।
- **लाइसेंस।** Apache License 2.0, जो व्यावसायिक उपयोग की अनुमति देता है।

## 2. प्रदर्शन

Apple प्रोसेसर वाले MacBook पर bbpPairings से तुलना, 64 से 2000 खिलाड़ियों के साथ कुल 49 राउंड में। सभी 49 राउंड में जोड़ियाँ समान रहीं और यह इंजन प्रत्येक राउंड में तेज़ रहा। प्रत्येक खिलाड़ी संख्या के सबसे धीमे राउंड में गति-वृद्धि 2.6 से 8.3 गुना रही।

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="1000 खिलाड़ियों पर प्रति राउंड समय, सेकंड में" width="840">
</picture>

*चित्र 1. 1000 खिलाड़ियों पर प्रति राउंड समय, सेकंड में*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="1000 खिलाड़ियों के 11 राउंड वाले टूर्नामेंट का कुल पेयरिंग समय" width="840">
</picture>

*चित्र 2. 1000 खिलाड़ियों के 11 राउंड वाले टूर्नामेंट का कुल पेयरिंग समय*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="सबसे धीमे राउंड में bbpPairings की तुलना में गति-वृद्धि, खिलाड़ियों की संख्या के अनुसार" width="840">
</picture>

*चित्र 3. सबसे धीमे राउंड में bbpPairings की तुलना में गति-वृद्धि, खिलाड़ियों की संख्या के अनुसार*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="पहले राउंड में bbpPairings की तुलना में गति-वृद्धि, खिलाड़ियों की संख्या के अनुसार" width="840">
</picture>

*चित्र 4. पहले राउंड में bbpPairings की तुलना में गति-वृद्धि, खिलाड़ियों की संख्या के अनुसार*

## 3. सत्यापन

- **bbpPairings से तुलना**, वह ओपन-सोर्स C++ इंजन जिससे यह इंजन पोर्ट किया गया है: 4000 सिम्युलेटेड टूर्नामेंट, 25381 राउंड; सभी जोड़ियाँ और रंग समान।
- **प्रकाशित परीक्षण**: bbpPairings के साथ वितरित डच प्रणाली के सभी परीक्षण सफल हैं।
- **स्वतंत्र जाँच**: यादृच्छिक रूप से निर्मित 1935 टूर्नामेंट, 15482 राउंड, bbpPairings के जाँच प्रोग्राम से परखे गए; कोई विसंगति नहीं मिली।

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="समान जोड़ियों वाले राउंड का अनुपात: bbpPairings से तुलना (बाएँ) और उसका जाँच प्रोग्राम (दाएँ)" width="840">
</picture>

*चित्र 5. समान जोड़ियों वाले राउंड का अनुपात: bbpPairings से तुलना (बाएँ) और उसका जाँच प्रोग्राम (दाएँ)*

इस इंजन को FIDE की मान्यता या प्रमाणन प्राप्त नहीं है।

## संदर्भ

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[पूर्ण दस्तावेज़ (अंग्रेज़ी में)](../../README.md)

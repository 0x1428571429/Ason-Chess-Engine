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

bbpPairings से तुलना एक Linux x86-64 वर्चुअल मशीन (Intel Xeon, 2.1 GHz, एक कोर का उपयोग) पर 64 से 2000 खिलाड़ियों के साथ 51 राउंड में की गई (2000 के लिए पहले 4 राउंड)। सभी 51 राउंड में जोड़ियाँ एक समान रहीं और यह इंजन हर राउंड में तेज़ रहा। हर आकार के सबसे धीमे राउंड में गति-वृद्धि 2.9 से 7.3 के बीच रही। हर आकार पर अधिकतम मेमोरी कम रही: 1000 खिलाड़ियों पर 129.9 MB के मुकाबले 19.7 MB, और 2000 पर 335.7 MB के मुकाबले 58.8 MB।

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

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="खिलाड़ियों की संख्या के अनुसार अधिकतम मेमोरी (MB)" width="840">
</picture>

*चित्र 5. खिलाड़ियों की संख्या के अनुसार अधिकतम मेमोरी (MB)*

## 3. सत्यापन

- **bbpPairings से तुलना**, वह ओपन-सोर्स C++ इंजन जिससे यह इंजन पोर्ट किया गया है: 9999 अनुकरित टूर्नामेंट, 63538 राउंड; सभी जोड़ियाँ और रंग एक समान।
- **प्रकाशित परीक्षण मामले**: अपेक्षित जोड़ियों सहित 498 मामले; इनमें 486 (12 खिलाड़ियों तक) नियम-जाँचक और bbpPairings दोनों से, तथा 12 बड़े मामले bbpPairings से जाँचे गए हैं।
- **स्वतंत्र जाँच**: नियमों के पाठ से लिखा गया प्रोग्राम, जिसका इंजन से कोई साझा कोड नहीं है; 2 से 12 खिलाड़ियों के 60000 टूर्नामेंट, 268472 राउंड, कोई अंतर नहीं।

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="एक समान जोड़ियों वाले राउंड का अनुपात: bbpPairings से (बाएँ) और नियम-जाँचक से (दाएँ) तुलना" width="840">
</picture>

*चित्र 6. एक समान जोड़ियों वाले राउंड का अनुपात: bbpPairings से (बाएँ) और नियम-जाँचक से (दाएँ) तुलना*

इस इंजन को FIDE की मान्यता या प्रमाणन प्राप्त नहीं है।

## संदर्भ

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[पूर्ण दस्तावेज़ (अंग्रेज़ी में)](../../README.md)

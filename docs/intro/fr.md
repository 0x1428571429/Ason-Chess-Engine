# Ason-Chess-Engine

[English](../../README.md) ·
[简体中文](zh-Hans.md) ·
[繁體中文](zh-Hant.md) ·
[Español](es.md) ·
**Français** ·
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
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

Un moteur open source qui apparie les tournois d’échecs selon le système suisse néerlandais de la FIDE. Il décide qui joue contre qui ; il ne joue pas aux échecs.

## Ses points forts

- **Un optimum exact, pas des essais successifs.** Les critères du système néerlandais sont codés, dans leur ordre de priorité officiel, en un seul poids par paire possible ; un couplage de poids maximum donne la meilleure ronde.
- **Rapide.** Un algorithme d’Edmonds incrémental repart de la solution précédente au lieu de tout recommencer. Dans nos mesures, la ronde la plus lente est 2.6 à 8 fois plus rapide qu’avec bbpPairings : 5.9 s contre 49 s pour 1000 joueurs.
- **Fonctionne partout.** Du Rust pur, sans dépendance. Le même code sert aux applications de bureau et, en WebAssembly, au navigateur. Tout est calculé localement, sans serveur.
- **Pensé pour les vrais tournois.** Accélération de Bakou, absences, exemptions, paires interdites et barèmes comme 3/1/0.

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

## À quoi il est comparé dans les tests

- **bbpPairings**, le moteur C++ open source dont il est issu : 4000 tournois simulés, 25381 rondes, toutes les paires et couleurs identiques.
- **Les cas de test du système néerlandais publiés avec bbpPairings** : tous réussis.
- **Le vérificateur indépendant de bbpPairings** : 1935 tournois aléatoires, 15482 rondes, aucune différence.

Il n’est ni approuvé ni certifié par la FIDE.

[Documentation complète (en anglais)](../../README.md)

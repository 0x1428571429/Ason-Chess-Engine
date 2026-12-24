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
- **En tête à chaque ronde.** Plus rapide dans les 49 rondes mesurées, toujours avec des appariements identiques ; jusqu’à 39 fois plus rapide à la première ronde.
- **Fonctionne partout.** Du Rust pur, sans dépendance. Le même code sert aux applications de bureau et, en WebAssembly, au navigateur. Tout est calculé localement, sans serveur.
- **Pensé pour les vrais tournois.** Accélération de Bakou, absences, exemptions, paires interdites et barèmes comme 3/1/0.
- **Fiable.** Les mêmes données donnent toujours le même appariement. La bibliothèque ne contient pas de code unsafe et ne voit jamais le nom des joueurs.
- **Aide l’arbitre.** Il indique la préférence de couleur et les flottements de chaque joueur pour la vérification, et écrit les données TRF lues par d’autres logiciels.
- **Libre d’utilisation.** Apache 2.0, y compris pour des produits commerciaux. Testé automatiquement sous Linux, macOS et Windows.

**Secondes par ronde avec 1000 joueurs (moins, c’est mieux)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Secondes par ronde avec 1000 joueurs (moins, c’est mieux)" width="840">
</picture>

**Un tournoi entier, 11 rondes avec 1000 joueurs : temps total d’appariement**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Un tournoi entier, 11 rondes avec 1000 joueurs : temps total d’appariement" width="840">
</picture>

**Ronde la plus lente : combien de fois plus rapide que bbpPairings, selon le nombre de joueurs**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Ronde la plus lente : combien de fois plus rapide que bbpPairings, selon le nombre de joueurs" width="840">
</picture>

**Première ronde : combien de fois plus rapide que bbpPairings, selon le nombre de joueurs**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Première ronde : combien de fois plus rapide que bbpPairings, selon le nombre de joueurs" width="840">
</picture>

## À quoi il est comparé dans les tests

- **bbpPairings**, le moteur C++ open source dont il est issu : 4000 tournois simulés, 25381 rondes, toutes les paires et couleurs identiques.
- **Les cas de test du système néerlandais publiés avec bbpPairings** : tous réussis.
- **Le vérificateur indépendant de bbpPairings** : 1935 tournois aléatoires, 15482 rondes, aucune différence.

**Rondes aux appariements identiques : face à bbpPairings (à gauche), selon son vérificateur indépendant (à droite)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Rondes aux appariements identiques : face à bbpPairings (à gauche), selon son vérificateur indépendant (à droite)" width="840">
</picture>

Il n’est ni approuvé ni certifié par la FIDE.

[Documentation complète (en anglais)](../../README.md)

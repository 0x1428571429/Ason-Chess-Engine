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

## Résumé

Ason-Chess-Engine est un moteur d’appariement open source pour les tournois d’échecs. Il met en œuvre le système néerlandais de la FIDE (C.04.3) et détermine les appariements et les couleurs de chaque ronde. Ce n’est pas un moteur de jeu.

## 1. Caractéristiques

- **Optimisation exacte.** Les critères du système néerlandais sont codés, dans leur ordre de priorité officiel, en un poids unique pour chaque paire possible. L’appariement de la ronde est obtenu par un couplage de poids maximum, au moyen d’une version incrémentale de l’algorithme d’Edmonds.
- **Portabilité.** Écrit en Rust, sans dépendance externe. Le même code s’exécute dans les applications de bureau et, compilé en WebAssembly, dans les navigateurs. Tous les calculs sont locaux ; aucun serveur n’est requis.
- **Règles de tournoi.** Prend en charge l’accélération de Bakou, les absences, les exemptions, les paires interdites et des barèmes configurables tels que 3/1/0.
- **Déterminisme et sûreté.** Des données identiques produisent toujours les mêmes appariements. La bibliothèque ne contient pas de code unsafe et ne traite pas les noms des joueurs.
- **Assistance à l’arbitre.** Indique la préférence de couleur et les flottements de chaque joueur à des fins de vérification, et produit des données TRF destinées à d’autres logiciels d’appariement.
- **Licence.** Apache License 2.0, qui autorise l’usage commercial.

## 2. Performances

Comparaison avec bbpPairings sur un MacBook à puce Apple, sur 49 rondes de 64 à 2000 joueurs. Les appariements étaient identiques dans les 49 rondes et ce moteur a été plus rapide dans chacune d’elles. Pour la ronde la plus lente de chaque effectif, le facteur d’accélération est compris entre 2.6 et 8.3.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Temps par ronde avec 1000 joueurs, en secondes" width="840">
</picture>

*Figure 1. Temps par ronde avec 1000 joueurs, en secondes*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Temps total d’appariement d’un tournoi de 11 rondes avec 1000 joueurs" width="840">
</picture>

*Figure 2. Temps total d’appariement d’un tournoi de 11 rondes avec 1000 joueurs*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Accélération par rapport à bbpPairings pour la ronde la plus lente, selon le nombre de joueurs" width="840">
</picture>

*Figure 3. Accélération par rapport à bbpPairings pour la ronde la plus lente, selon le nombre de joueurs*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Accélération par rapport à bbpPairings pour la première ronde, selon le nombre de joueurs" width="840">
</picture>

*Figure 4. Accélération par rapport à bbpPairings pour la première ronde, selon le nombre de joueurs*

## 3. Vérification

- **Comparaison avec bbpPairings**, le moteur C++ open source dont ce moteur est issu : 4000 tournois simulés, 25381 rondes ; tous les appariements et couleurs sont identiques.
- **Cas de test publiés** : tous les cas du système néerlandais distribués avec bbpPairings sont réussis.
- **Contrôle indépendant** : 1935 tournois générés aléatoirement, 15482 rondes, examinés par le vérificateur de bbpPairings ; aucune divergence.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Part des rondes aux appariements identiques : comparaison avec bbpPairings (à gauche) et son vérificateur (à droite)" width="840">
</picture>

*Figure 5. Part des rondes aux appariements identiques : comparaison avec bbpPairings (à gauche) et son vérificateur (à droite)*

Ce moteur n’est ni approuvé ni certifié par la FIDE.

## Références

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Documentation complète (en anglais)](../../README.md)

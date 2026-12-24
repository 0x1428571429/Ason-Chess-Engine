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

Comparaison avec bbpPairings sur une machine virtuelle Linux x86-64 (Intel Xeon, 2.1 GHz, un cœur utilisé), sur 51 rondes de 64 à 2000 joueurs (les 4 premières pour 2000). Les appariements sont identiques dans les 51 rondes et ce moteur a été plus rapide dans chacune. Pour la ronde la plus lente de chaque taille, l’accélération va de 2.9 à 7.3. La mémoire maximale est plus faible à toutes les tailles : 19.7 Mo contre 129.9 Mo avec 1000 joueurs, et 58.8 Mo contre 335.7 Mo avec 2000.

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

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Mémoire maximale en Mo, selon le nombre de joueurs" width="840">
</picture>

*Figure 5. Mémoire maximale en Mo, selon le nombre de joueurs*

## 3. Vérification

- **Comparaison avec bbpPairings**, le moteur C++ open source dont ce moteur est le portage : 9999 tournois simulés, 63538 rondes ; tous les appariements et couleurs identiques.
- **Cas de test publiés** : 498 cas avec l’appariement attendu ; 486 (jusqu’à 12 joueurs) sont vérifiés par le contrôleur de règles et par bbpPairings, et 12 plus grands par bbpPairings.
- **Contrôle indépendant** : un contrôleur écrit d’après le texte des règles, sans code commun avec le moteur ; 60000 tournois de 2 à 12 joueurs, 268472 rondes, aucun écart.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Part des rondes aux appariements identiques : comparaison avec bbpPairings (à gauche) et avec le contrôleur de règles (à droite)" width="840">
</picture>

*Figure 6. Part des rondes aux appariements identiques : comparaison avec bbpPairings (à gauche) et avec le contrôleur de règles (à droite)*

Ce moteur n’est ni approuvé ni certifié par la FIDE.

## Références

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Documentation complète (en anglais)](../../README.md)

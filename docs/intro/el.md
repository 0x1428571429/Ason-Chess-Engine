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
**Ελληνικά** ·
[Türkçe](tr.md) ·
[العربية](ar.md) ·
[हिन्दी](hi.md) ·
[Bahasa Indonesia](id.md) ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

## Περίληψη

Το Ason-Chess-Engine είναι μηχανή κληρώσεων ανοιχτού κώδικα για σκακιστικά τουρνουά. Υλοποιεί το ολλανδικό σύστημα της FIDE (C.04.3) και καθορίζει τα ζευγάρια και τα χρώματα κάθε γύρου. Δεν είναι μηχανή που παίζει σκάκι.

## 1. Χαρακτηριστικά

- **Ακριβής βελτιστοποίηση.** Τα κριτήρια του ολλανδικού συστήματος κωδικοποιούνται, με την επίσημη σειρά προτεραιότητας, σε ένα ενιαίο βάρος για κάθε πιθανό ζευγάρι. Η κλήρωση του γύρου προκύπτει από ταίριασμα μέγιστου βάρους, με αυξητική μορφή του αλγορίθμου του Edmonds.
- **Φορητότητα.** Γραμμένο σε Rust, χωρίς εξωτερικές εξαρτήσεις. Ο ίδιος κώδικας εκτελείται σε εφαρμογές υπολογιστή και, μεταγλωττισμένος σε WebAssembly, σε προγράμματα περιήγησης. Όλοι οι υπολογισμοί γίνονται τοπικά· δεν απαιτείται διακομιστής.
- **Κανόνες τουρνουά.** Υποστηρίζει επιτάχυνση Baku, απουσίες, bye, απαγορευμένα ζευγάρια και ρυθμιζόμενα συστήματα βαθμολογίας, όπως 3/1/0.
- **Ντετερμινισμός και ασφάλεια.** Τα ίδια δεδομένα δίνουν πάντα την ίδια κλήρωση. Η βιβλιοθήκη δεν περιέχει κώδικα unsafe και δεν επεξεργάζεται ονόματα παικτών.
- **Υποστήριξη διαιτητή.** Αναφέρει την προτίμηση χρώματος και τα float κάθε παίκτη για έλεγχο και παράγει δεδομένα TRF για άλλα προγράμματα κληρώσεων.
- **Άδεια.** Apache License 2.0, η οποία επιτρέπει την εμπορική χρήση.

## 2. Επιδόσεις

Σύγκριση με το bbpPairings σε MacBook με επεξεργαστή Apple, σε 49 γύρους με 64 έως 2000 παίκτες. Οι κληρώσεις ήταν ίδιες και στους 49 γύρους και η μηχανή αυτή ήταν ταχύτερη σε καθέναν από αυτούς. Στον πιο αργό γύρο κάθε μεγέθους, ο συντελεστής επιτάχυνσης ήταν μεταξύ 2.6 και 8.3.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Χρόνος ανά γύρο με 1000 παίκτες, σε δευτερόλεπτα" width="840">
</picture>

*Σχήμα 1. Χρόνος ανά γύρο με 1000 παίκτες, σε δευτερόλεπτα*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Συνολικός χρόνος κλήρωσης τουρνουά 11 γύρων με 1000 παίκτες" width="840">
</picture>

*Σχήμα 2. Συνολικός χρόνος κλήρωσης τουρνουά 11 γύρων με 1000 παίκτες*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Επιτάχυνση έναντι του bbpPairings στον πιο αργό γύρο, ανά αριθμό παικτών" width="840">
</picture>

*Σχήμα 3. Επιτάχυνση έναντι του bbpPairings στον πιο αργό γύρο, ανά αριθμό παικτών*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Επιτάχυνση έναντι του bbpPairings στον πρώτο γύρο, ανά αριθμό παικτών" width="840">
</picture>

*Σχήμα 4. Επιτάχυνση έναντι του bbpPairings στον πρώτο γύρο, ανά αριθμό παικτών*

## 3. Επαλήθευση

- **Σύγκριση με το bbpPairings**, τη μηχανή C++ ανοιχτού κώδικα από την οποία μεταφέρθηκε η παρούσα: 4000 προσομοιωμένα τουρνουά, 25381 γύροι· όλα τα ζευγάρια και τα χρώματα ίδια.
- **Δημοσιευμένες δοκιμές**: επιτυχείς όλες οι δοκιμές του ολλανδικού συστήματος που διανέμονται με το bbpPairings.
- **Ανεξάρτητος έλεγχος**: 1935 τυχαία τουρνουά, 15482 γύροι, εξετάστηκαν με το πρόγραμμα ελέγχου του bbpPairings· καμία απόκλιση.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Ποσοστό γύρων με ίδια κλήρωση: σύγκριση με το bbpPairings (αριστερά) και το πρόγραμμα ελέγχου του (δεξιά)" width="840">
</picture>

*Σχήμα 5. Ποσοστό γύρων με ίδια κλήρωση: σύγκριση με το bbpPairings (αριστερά) και το πρόγραμμα ελέγχου του (δεξιά)*

Η μηχανή δεν έχει εγκριθεί ούτε πιστοποιηθεί από τη FIDE.

## Βιβλιογραφία

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Πλήρης τεκμηρίωση (στα αγγλικά)](../../README.md)

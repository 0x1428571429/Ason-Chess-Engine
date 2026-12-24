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
[हिन्दी](hi.md) ·
**Bahasa Indonesia** ·
[Tiếng Việt](vi.md) ·
[日本語](ja.md) ·
[한국어](ko.md)

## Abstrak

Ason-Chess-Engine adalah mesin penyusun pasangan sumber terbuka untuk turnamen catur. Mesin ini menerapkan sistem Belanda FIDE (C.04.3) serta menentukan pasangan dan warna pada setiap babak. Mesin ini bukan mesin yang bermain catur.

## 1. Fitur

- **Optimasi eksak.** Kriteria sistem Belanda dikodekan, menurut urutan prioritas resminya, dalam satu bobot untuk setiap pasangan yang mungkin. Pasangan babak diperoleh dari pencocokan berbobot maksimum yang dihitung dengan bentuk inkremental algoritma Edmonds.
- **Portabilitas.** Ditulis dalam Rust, tanpa dependensi eksternal. Kode yang sama berjalan di aplikasi desktop dan, setelah dikompilasi ke WebAssembly, di peramban web. Seluruh perhitungan dilakukan secara lokal; server tidak diperlukan.
- **Peraturan turnamen.** Mendukung akselerasi Baku, ketidakhadiran, bye, pasangan terlarang, dan sistem poin yang dapat diatur seperti 3/1/0.
- **Determinisme dan keamanan.** Masukan yang sama selalu menghasilkan pasangan yang sama. Pustaka ini tidak memuat kode unsafe dan tidak memproses nama pemain.
- **Dukungan bagi wasit.** Melaporkan preferensi warna dan float setiap pemain untuk verifikasi, serta menghasilkan data TRF untuk program penyusun pasangan lain.
- **Lisensi.** Apache License 2.0, yang mengizinkan penggunaan komersial.

## 2. Kinerja

Perbandingan dengan bbpPairings pada mesin virtual Linux x86-64 (Intel Xeon, 2.1 GHz, satu inti digunakan), dalam 51 babak dengan 64 hingga 2000 pemain (untuk 2000, 4 babak pertama). Pasangan identik di seluruh 51 babak dan mesin ini lebih cepat di setiap babak. Pada babak paling lambat untuk tiap ukuran, percepatannya antara 2.9 dan 7.3. Memori puncak lebih rendah di semua ukuran: 19.7 MB berbanding 129.9 MB dengan 1000 pemain, dan 58.8 MB berbanding 335.7 MB dengan 2000.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Waktu per babak dengan 1000 pemain, dalam detik" width="840">
</picture>

*Gambar 1. Waktu per babak dengan 1000 pemain, dalam detik*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Total waktu penyusunan pasangan turnamen 11 babak dengan 1000 pemain" width="840">
</picture>

*Gambar 2. Total waktu penyusunan pasangan turnamen 11 babak dengan 1000 pemain*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Percepatan terhadap bbpPairings pada babak paling lambat, menurut jumlah pemain" width="840">
</picture>

*Gambar 3. Percepatan terhadap bbpPairings pada babak paling lambat, menurut jumlah pemain*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Percepatan terhadap bbpPairings pada babak pertama, menurut jumlah pemain" width="840">
</picture>

*Gambar 4. Percepatan terhadap bbpPairings pada babak pertama, menurut jumlah pemain*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/memory-dark.svg">
  <img src="charts/memory-light.svg" alt="Memori puncak dalam MB menurut jumlah pemain" width="840">
</picture>

*Gambar 5. Memori puncak dalam MB menurut jumlah pemain*

## 3. Verifikasi

- **Perbandingan dengan bbpPairings**, mesin C++ sumber terbuka yang menjadi asal porting mesin ini: 9999 turnamen simulasi, 63538 babak; semua pasangan dan warna identik.
- **Kasus uji yang dipublikasikan**: 498 kasus beserta pasangan yang diharapkan; 486 (hingga 12 pemain) diperiksa dengan pemeriksa aturan dan bbpPairings, dan 12 yang lebih besar dengan bbpPairings.
- **Pemeriksaan independen**: program yang ditulis dari teks aturan, tanpa kode bersama dengan mesin; 60000 turnamen berisi 2 hingga 12 pemain, 268472 babak, tanpa perbedaan.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Proporsi babak dengan pasangan identik: dibandingkan dengan bbpPairings (kiri) dan dengan pemeriksa aturan (kanan)" width="840">
</picture>

*Gambar 6. Proporsi babak dengan pasangan identik: dibandingkan dengan bbpPairings (kiri) dan dengan pemeriksa aturan (kanan)*

Mesin ini tidak didukung atau disertifikasi oleh FIDE.

## Daftar pustaka

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason-Chess-Engine. [Test cases](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/tests/cases) and [measurements](https://github.com/0x1428571429/Ason-Chess-Engine/tree/main/bench/results).

[Dokumentasi lengkap (dalam bahasa Inggris)](../../README.md)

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

Mesin sumber terbuka yang menyusun pasangan turnamen catur dengan sistem Swiss Belanda FIDE. Mesin ini menentukan siapa melawan siapa; bukan mesin yang bermain catur.

## Keunggulannya

- **Optimum yang pasti, bukan coba-coba.** Kriteria sistem Belanda dikodekan, sesuai urutan prioritas resminya, menjadi satu bobot untuk setiap pasangan yang mungkin; pencocokan berbobot maksimum memberikan babak terbaik.
- **Cepat.** Algoritma Edmonds inkremental melanjutkan dari solusi sebelumnya, tidak mengulang dari awal. Dalam pengukuran kami, babak paling lambat 2.6 sampai 8 kali lebih cepat daripada bbpPairings: 5.9 detik berbanding 49 detik untuk 1000 pemain.
- **Berjalan di mana saja.** Rust murni tanpa dependensi. Kode yang sama berjalan di aplikasi desktop dan, sebagai WebAssembly, di peramban. Semua dihitung secara lokal, tanpa server.
- **Untuk turnamen nyata.** Akselerasi Baku, ketidakhadiran, bye, pasangan terlarang, dan sistem poin seperti 3/1/0.

**Detik per babak dengan 1000 pemain (lebih rendah lebih baik)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Detik per babak dengan 1000 pemain (lebih rendah lebih baik)" width="840">
</picture>

**Babak paling lambat: berapa kali lebih cepat daripada bbpPairings, menurut jumlah pemain**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Babak paling lambat: berapa kali lebih cepat daripada bbpPairings, menurut jumlah pemain" width="840">
</picture>

## Pembanding dalam pengujian

- **bbpPairings**, mesin C++ sumber terbuka yang menjadi asalnya: 4000 turnamen simulasi, 25381 babak, semua pasangan dan warna sama.
- **Kasus uji sistem Belanda yang diterbitkan bersama bbpPairings**: semuanya lulus.
- **Program pemeriksa independen dari bbpPairings**: 1935 turnamen acak, 15482 babak, tidak ada perbedaan.

Mesin ini tidak didukung atau disertifikasi oleh FIDE.

[Dokumentasi lengkap (bahasa Inggris)](../../README.md)

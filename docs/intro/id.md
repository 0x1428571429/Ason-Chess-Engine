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

Perbandingan dengan bbpPairings pada MacBook berprosesor Apple, dalam 49 babak dengan 64 hingga 2000 pemain. Pasangan yang dihasilkan identik pada seluruh 49 babak, dan mesin ini lebih cepat pada setiap babak. Pada babak paling lambat untuk setiap jumlah pemain, percepatannya antara 2.6 dan 8.3 kali.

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

## 3. Verifikasi

- **Perbandingan dengan bbpPairings**, mesin C++ sumber terbuka yang menjadi asal mesin ini: 4000 turnamen simulasi, 25381 babak; semua pasangan dan warna identik.
- **Kasus uji yang dipublikasikan**: semua kasus uji sistem Belanda yang disertakan dalam bbpPairings lulus.
- **Pemeriksaan independen**: 1935 turnamen yang dibuat secara acak, 15482 babak, diperiksa dengan program pemeriksa bbpPairings; tidak ada perbedaan.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Proporsi babak dengan pasangan identik: perbandingan dengan bbpPairings (kiri) dan program pemeriksanya (kanan)" width="840">
</picture>

*Gambar 5. Proporsi babak dengan pasangan identik: perbandingan dengan bbpPairings (kiri) dan program pemeriksanya (kanan)*

Mesin ini tidak didukung atau disertifikasi oleh FIDE.

## Daftar pustaka

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

[Dokumentasi lengkap (dalam bahasa Inggris)](../../README.md)

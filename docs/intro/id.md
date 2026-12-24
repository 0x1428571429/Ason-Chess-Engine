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
- **Unggul di setiap babak.** Lebih cepat di semua 49 babak yang diukur, selalu dengan pasangan identik; di babak pertama hingga 39 kali lebih cepat.
- **Berjalan di mana saja.** Rust murni tanpa dependensi. Kode yang sama berjalan di aplikasi desktop dan, sebagai WebAssembly, di peramban. Semua dihitung secara lokal, tanpa server.
- **Untuk turnamen nyata.** Akselerasi Baku, ketidakhadiran, bye, pasangan terlarang, dan sistem poin seperti 3/1/0.
- **Andal.** Masukan yang sama selalu menghasilkan pasangan yang sama. Pustaka ini tidak berisi kode unsafe dan tidak pernah melihat nama pemain.
- **Membantu wasit.** Menampilkan preferensi warna dan float setiap pemain untuk pemeriksaan, serta menulis data TRF yang dibaca program lain.
- **Bebas digunakan.** Apache 2.0, juga untuk produk komersial. Diuji otomatis di Linux, macOS, dan Windows.

**Detik per babak dengan 1000 pemain (lebih rendah lebih baik)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/rounds-dark.svg">
  <img src="charts/rounds-light.svg" alt="Detik per babak dengan 1000 pemain (lebih rendah lebih baik)" width="840">
</picture>

**Satu turnamen penuh, 11 babak dengan 1000 pemain: total waktu penyusunan pasangan**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/event-dark.svg">
  <img src="charts/event-light.svg" alt="Satu turnamen penuh, 11 babak dengan 1000 pemain: total waktu penyusunan pasangan" width="840">
</picture>

**Babak paling lambat: berapa kali lebih cepat daripada bbpPairings, menurut jumlah pemain**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/speedup-dark.svg">
  <img src="charts/speedup-light.svg" alt="Babak paling lambat: berapa kali lebih cepat daripada bbpPairings, menurut jumlah pemain" width="840">
</picture>

**Babak pertama: berapa kali lebih cepat daripada bbpPairings, menurut jumlah pemain**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/first-dark.svg">
  <img src="charts/first-light.svg" alt="Babak pertama: berapa kali lebih cepat daripada bbpPairings, menurut jumlah pemain" width="840">
</picture>

## Pembanding dalam pengujian

- **bbpPairings**, mesin C++ sumber terbuka yang menjadi asalnya: 4000 turnamen simulasi, 25381 babak, semua pasangan dan warna sama.
- **Kasus uji sistem Belanda yang diterbitkan bersama bbpPairings**: semuanya lulus.
- **Program pemeriksa independen dari bbpPairings**: 1935 turnamen acak, 15482 babak, tidak ada perbedaan.

**Babak dengan pasangan identik: dibandingkan bbpPairings (kiri), menurut program pemeriksa independennya (kanan)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="charts/identical-dark.svg">
  <img src="charts/identical-light.svg" alt="Babak dengan pasangan identik: dibandingkan bbpPairings (kiri), menurut program pemeriksa independennya (kanan)" width="840">
</picture>

Mesin ini tidak didukung atau disertifikasi oleh FIDE.

[Dokumentasi lengkap (bahasa Inggris)](../../README.md)

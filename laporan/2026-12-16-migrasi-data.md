# iOS hidup di Pad 6, dan migrasi data yang kehabisan waktu

1. **Pekerjaan:** mencari penyebab *kernel panic* iOS di boot pertama dengan 0.8.4.
2. **File dibuat:** `android/patches/pad6/qemu/0001-guest-clock-divisor.patch`, `create/vm/panic.rs`, laporan ini.
3. **File dimodifikasi:** `create/{vm,engine,steps,logview}.rs`, `create/installer/src/{steps,firstboot,guest}.rs`, versi.
4. **Arsitektur:** jam guest (`QEMU_CLOCK_VIRTUAL`) dapat dijalankan 1/n kecepatan jam tablet (`VPHONE_CLOCK_DIV`).
   Dipakai hanya saat penyiapan iOS di perangkat 8 GB, dengan n = 4. Pemakaian biasa tetap n = 1.
5. **Hasil kompilasi:** lihat rilis 0.8.5.
6. **Hasil pengujian (QEMU lokal, program bare-metal di mesin `virt`):**

   | `VPHONE_CLOCK_DIV` | Timer 2 s | 200 × 10 ms | CPU |
   |---|---|---|---|
   | tidak ada / 1 | 2,00 s | 2,00 s | 0,06 s |
   | 4 | 8,01 s | 8,00 s | 0,07 s |
   | 16 | 32,03 s | 32,00 s | 0,07 s |

   Belum diuji di Pad 6.
7. **Status GPU Adreno 650:** impor RAM guest tidak lagi menghentikan VM di 0.8.4 (Pad 6, laporan pengguna). iOS mencatat
   1.222 percobaan menyalakan ulang GPU; sebabnya belum diketahui, karena pesan mesin GPU baru dicatat sejak 0.8.5.
   Rendering iOS tetap EXPERIMENTAL.
8. **Penggunaan RAM (Pad 6):** proses 1,2 sampai 1,7 GiB, tersedia 1,6 sampai 2,6 GiB.
9. **Berfungsi di Pad 6 (laporan pengguna, 0.8.4), VERIFIED:** userland iOS 26.6.2 berjalan (sampai 271 proses), agen guest
   menjawab, `installd` memasang aplikasi sistem.
10. **Sebagian:** migrasi data. `SpringBoard.migrator` mulai sekitar menit ke-52 dan dihentikan iOS di sekitar menit ke-62.
11. **Belum:** SpringBoard tampil, sentuhan.
12. **Kendala:** `userspace panic: datamigrator plugin SpringBoard.migrator hang`. Bagian itu menunggu migrasi wallpaper, yang
    memakai GPU, dan selesai 27 sampai 67 detik di Mac (catatan vphone-cli).
13. **Langkah berikutnya:** ulangi langkah 9 dengan 0.8.5 dan baca baris `[gpu]`.

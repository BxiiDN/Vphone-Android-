# Langkah "Patch the firmware" berhenti dengan status 137

1. **Pekerjaan:** mencari dan memperbaiki penyebab `fw patch` dihentikan Android di Xiaomi Pad 6.
2. **File dibuat:** `linux-create/edits/VPhonePatchKit.txt`, laporan ini.
3. **File dimodifikasi:** `exec.rs`, `engine.rs`, `steps.rs` (ulang otomatis dan catatan memori, 0.8.2); `main.swift`
   Android (log per baris, 0.8.2); `build-apk.sh` (ulang unduhan Gradle); versi dan catatan perubahan.
4. **Arsitektur:** tidak berubah. Perbaikan diterapkan saat build lewat mekanisme `edits/`, sumber vphone-cli tetap asli.
5. **Hasil kompilasi:** lihat rilis 0.8.3.
6. **Hasil pengujian (VERIFIED di runner Linux x86-64, belum di Pad 6):** patch kernelcache cloudOS 26.4 dengan preset
   `standard` dan basis iOS 26.6.2, 92 patch CFW sesudah 28 patch dasar.

   | | Sebelum | Sesudah |
   |---|---|---|
   | Puncak memori anonim | 5.014 MiB | 210 MiB |
   | Puncak RSS (VmHWM) | 5.190.000 kB | 297.208 kB |
   | SHA-256 hasil | `948290c5…78926d` | sama |

   Berkas hasil identik (`cmp`) dan log patch identik. Kernel diambil dari server Apple di runner lalu dihapus;
   tidak diunggah dan tidak di-cache.
7. **Status GPU Adreno 650:** tidak berubah. Rendering uji VERIFIED, rendering iOS EXPERIMENTAL.
8. **Penggunaan RAM:** lihat tabel.
9. **Fitur berfungsi:** langkah 1 sampai 5 pembuatan VM di Pad 6 (laporan pengguna, 0.8.1).
10. **Sebagian:** langkah 6, menunggu uji 0.8.3 di Pad 6.
11. **Belum:** restore, custom firmware, boot pertama.
12. **Kendala:** tiap `PatchRecord` menyimpan 4 byte asli sebagai potongan (`slice`) dari buffer kernel. Potongan menahan
    seluruh buffer, dan penulisan berikutnya menyalinnya lagi, sehingga tiap patch menahan satu salinan 43 MB.
    Angka di Pad 6 sendiri tidak terukur; penyebab SIGKILL di sana disimpulkan dari pengukuran ini.
13. **Langkah berikutnya:** ulangi dari langkah yang gagal dengan 0.8.3, lalu restore.

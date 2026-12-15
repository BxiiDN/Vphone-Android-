# Boot pertama iOS 26.6.2 di Pad 6, dan layar yang ditolak GPU

1. **Pekerjaan:** mencari penyebab QEMU berhenti (SIGABRT) di langkah 9, *First boot and setup*, pada 0.8.3.
2. **File dibuat:** `android/patches/mesa/0010-tu-kgsl-import-host-memory-of-open-files-on-Linux-4.19.patch`,
   `android/mesa/tests/userptr_thread_test.c`, `android/scripts/test-turnip-userptr.sh`, laporan ini.
3. **File dimodifikasi:** `diagnostics/gpu.rs` (uji *RAM guest dipakai langsung oleh GPU*), `android/mesa/README.md`,
   `.github/workflows/android.yml`, versi dan catatan perubahan.
4. **Arsitektur:** RAM guest diimpor ke GPU tanpa disalin (`VK_EXT_external_memory_host`). Di kernel yang menolaknya,
   Turnip kini mengimpor lewat satu thread dengan tabel berkas sendiri. Kernel lain tidak memakai thread itu.
5. **Hasil kompilasi:** lihat rilis 0.8.4.
6. **Hasil pengujian:** thread impor diuji di Linux terhadap tiruan aturan kernel 4.19 (juga dengan ThreadSanitizer);
   uji diagnostik baru lulus di lavapipe. **Belum diuji di Pad 6.**
7. **Status GPU Adreno 650:** rendering uji VERIFIED. Layar iOS BLOCKED di 0.8.3, EXPERIMENTAL di 0.8.4.
8. **Penggunaan RAM (Pad 6, laporan pengguna):** proses 1,9 GiB RSS, 2,3 GiB masih tersedia saat berhenti.
9. **Berfungsi di Pad 6 (laporan pengguna, 0.8.3), VERIFIED:** patch firmware (5 menit 52 detik), restore
   (39 menit 25 detik), custom firmware (9 menit 22 detik), kernel iOS berjalan dan proses userland aktif
   (`AppleSEPKeyStore: pid 113`, APFS, IOMobileFramebuffer).
10. **Sebagian:** boot pertama. Berhenti 2 menit 52 detik setelah mulai, saat gambar pertama dikirim ke layar.
11. **Belum:** agen guest menjawab, SpringBoard, sentuhan.
12. **Kendala:** KGSL msm-4.19 (`kgsl_setup_dmabuf_useraddr`) mencari berkas yang dipetakan di antara berkas terbuka
    milik proses, menganggapnya dma-buf, lalu menggagalkan impor dengan `-EINVAL`. QEMU selalu membuka berkas RAM guest.
    Dibaca dari sumber kernel Xiaomi `pipa-t-oss` dan LineageOS sm8250 (4.19.325). Log 0.8.3 tidak memuat kode galat
    kernel, jadi kecocokannya disimpulkan. Log 0.8.4 memuatnya.
13. **Langkah berikutnya:** jalankan Diagnostik di 0.8.4, lalu *Retry from the failed step*.

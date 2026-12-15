# Laporan diagnostik Xiaomi Pad 6, 16 Desember 2026

**Ringkasan:** VPhone-Android 0.8.1 (release) terpasang dan berjalan di Xiaomi Pad 6. Tidak ada pemeriksaan yang
gagal, dan Adreno 650 terbukti menggambar lewat Turnip. **iOS belum dicoba boot**: diagnostik menguji perangkat dan driver, bukan guest.

## Perangkat

Xiaomi 23043RP34C (`pipa`), SM8250, Android 17 (API 37), kernel 4.19.325, halaman 4 KiB.

## Hasil

| Pemeriksaan | Hasil | Terukur |
|---|---|---|
| CPU | Info | 1× 3,19 GHz + 3× 2,42 GHz + 4× 1,80 GHz; LSE dan RCPC ada, **LSE2 tidak ada** |
| Instruksi atomik | Lulus | Memakai jalur CASPAL dari patch Pad 6 |
| JIT | Lulus | 1000 fungsi dibuat dan dijalankan dengan benar |
| KVM | Info | Tidak ada, sesuai dugaan; CPU guest diemulasikan |
| RAM | Lulus | Total 7594 MiB, tersedia 1427 MiB, swap kosong 6689 MiB |
| RAM guest (memfd) | Lulus | 256 MiB benar |
| RAM guest di penyimpanan | Lulus | 64 MiB benar, ditulis balik 191 MiB/s |
| Virtual disk | Lulus | Sparse, 471 MiB/s, ruang kosong 154 GiB |
| GPU dan driver | Lulus | Turnip Adreno 650, Vulkan 1.3.367, Mesa 27.0.0-devel |
| Fitur Vulkan | Perhatian | Tidak ada `storageBuffer8BitAccess` dan `fragment_shader_interlock` |
| Rendering GPU | Lulus | 65.536 piksel sesuai, shader dikompilasi 1,2 ms |
| Kecepatan GPU | Info | 15,85 gigapiksel/s |
| Engine VM | Lulus | QEMU termuat di proses aplikasi |

## Yang dibuktikan

- Ketiadaan LSE2 memastikan patch atomik memang diperlukan di tablet ini.
- RAM guest dapat dibagikan langsung ke GPU (`VK_EXT_external_memory_host` tersedia di driver). Impor RAM guest yang
  sebenarnya baru teruji saat VM berjalan.

## Status yang berubah

| Fitur | Sebelum | Sekarang |
|---|---|---|
| APK native ARM64 tanpa root di Pad 6 | PARTIAL | **VERIFIED** |
| Diagnostik perangkat | PARTIAL | **VERIFIED** |
| Driver Turnip dan rendering Vulkan di Adreno 650 | EXPERIMENTAL | **VERIFIED** (uji segitiga bertekstur) |
| Rendering iOS di Adreno 650 | EXPERIMENTAL | EXPERIMENTAL |
| Membuat VM dan boot iOS | EXPERIMENTAL | EXPERIMENTAL |

## Langkah berikutnya

Buat VM pertama dengan iPhone17,3 dan iOS 26.6.2, lalu baca log langkah dan log boot-nya.

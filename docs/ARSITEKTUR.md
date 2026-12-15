# Arsitektur

```text
VPhone-Android.apk
├─ Kotlin + Jetpack Compose      daftar VM, pembuatan VM, pengaturan, log, diagnostik, layar VM
├─ libvphone_native.so (Rust)    konfigurasi, peluncuran, unduhan, langkah pembuatan VM, diagnostik  ← JNI
├─ libqemu-vphone.so (C)         QEMU TCG: mesin vresearch101, CPU apple-gxf, SEP, USB, virtio
│   └─ reims-vgpu + metal2vulkan (Rust, statis)   Metal guest → SPIR-V dan perintah Vulkan
├─ libvulkan_freedreno.so        Mesa Turnip, dimuat lewat libadrenotools
└─ libvphone_cli.so (Swift)      patch firmware dan restore dari vphone-cli
```

Spesifikasi awal meminta engine C/C++ lewat CMake. QEMU dan Turnip memang C dan C++, tetapi memakai sistem build
mereka sendiri (meson), dan engine GPU serta pustaka native upstream ditulis dalam Rust. Menulis ulang semuanya ke
C++ tidak menambah apa pun, jadi bahasa aslinya dipertahankan. CMake dipakai untuk libadrenotools.

## Urutan boot

OpenAVB → LLB/iBoot → SPTM dan TXM → kernel XNU → launchd → SpringBoard, dengan OpenSEP → sepOS berjalan di core
SEP. Keluaran serial tiap tahap ada di log VM. Aplikasi menandai iOS "berjalan" hanya setelah vphoned, agen di
dalam iOS, menjawab.

## Memori di perangkat 8 GB

Profil dipilih dari `MemTotal` (`vphone-native/src/config.rs`, `for_phone`):

| | Di bawah 10 GiB | 12 GB | 16 GB | 24 GB |
|---|---|---|---|---|
| RAM guest | 2 GiB | 4 GiB | 6 GiB | 8 GiB |
| Cache JIT | 512 MiB | 1024 MiB | 2048 MiB | 2048 MiB |
| vCPU | 4 | 6 | 6 | 6 |
| Layar | 60 Hz | 120 Hz | 120 Hz | 120 Hz |
| Layanan iOS | dipangkas | apa adanya | apa adanya | apa adanya |

- **Cache JIT** bisa diatur 64 sampai 2048 MiB. Bawaannya 512 MiB, bukan 128 MiB: cache yang penuh dibuang seluruhnya dan
  semua kode diterjemahkan ulang, dan memori hanya terpakai sebanyak yang terisi.
- **RAM in storage** memetakan RAM guest dari berkas tanpa nama di penyimpanan aplikasi
  (`memory-backend-file`). Android dapat menulis halaman yang jarang dipakai ke UFS, alih-alih menghentikan
  aplikasi. Lebih lambat dan menambah penulisan ke penyimpanan. Otomatis aktif hanya selama pembuatan VM, yang butuh 6 GiB.
- Balon memori belum dipasang pada mesin ini.

## Akses atomik tanpa LSE2

Struktur antrean GPU dibaca dan ditulis bersama oleh iOS dan host. Di Apple Silicon dan ARMv9, akses atomik 4 byte boleh
tidak sejajar selama berada dalam 16 byte (FEAT_LSE2). Di ARMv8.2 akses itu menghasilkan SIGBUS. Patch
`android/patches/pad6/reims-vgpu/0001` memeriksa CPU saat berjalan; tanpa LSE2, keempat operasi memakai CASPAL
atas 16 byte sejajar yang memuat kata tersebut, sehingga tetap atomik. Muat dan simpan biasa yang tidak sejajar dibiarkan:
ARMv8.2 menjalankannya tanpa fault, hanya tidak dijamin utuh terhadap penulisan bersamaan.

QEMU tidak perlu diubah: ia sudah memeriksa LSE2 saat berjalan.

## Diagnostik

*Diagnostik perangkat* (`vphone-native/src/diagnostics`) melakukan apa yang dilaporkannya:

| Pemeriksaan | Cara |
|---|---|
| JIT | Membuat 1000 fungsi di memori yang dapat dieksekusi, menjalankannya, memeriksa hasilnya |
| RAM | Menulis dan membaca kembali 256 MiB memfd, dan 64 MiB RAM berbasis berkas |
| Disk | Berkas sparse 64 GiB dengan 64 MiB data pada posisi 40 GiB, dibaca ulang |
| GPU | Membuka Turnip, menggambar segitiga bertekstur, membandingkan setiap piksel dengan hasil hitungan |
| Kecepatan GPU | 400 lapis pada target 2048×2048, diukur dengan jam GPU |
| Engine | Memuat QEMU ke proses aplikasi |

GPU perangkat lunak dilaporkan sebagai gagal. Diagnostik ini menguji perangkat dan driver; rendering iOS
baru terbukti dari VM yang berjalan. Audio, jaringan, dan input diuji dari log VM, bukan di sini.

# VPhone-Android

Aplikasi Android ARM64 yang menjalankan iPhone virtual dari [vphone-cli](https://github.com/Lakr233/vphone-cli)
langsung di perangkat, tanpa root, tanpa komputer, dan tanpa cloud. Target utamanya **Xiaomi Pad 6**
(Snapdragon 870, Adreno 650, RAM 8 GB).

iOS di sini adalah iOS asli di dalam mesin virtual `vresearch101`: CPU-nya diemulasikan QEMU, dan
perintah Metal dari iOS diterjemahkan ke Vulkan lalu digambar GPU Adreno. Ini bukan launcher, tema,
atau streaming.

> **Status: eksperimental.** iOS **belum terbukti boot di Xiaomi Pad 6**. Yang sudah terbukti di tablet itu:
> aplikasi berjalan tanpa root dan Adreno 650 menggambar lewat Turnip ([diagnostik 16 Desember 2026](laporan/2026-12-16-diagnostik-pad-6.md)). Engine yang sama sudah
> menjalankan iOS di PC Linux dan ditargetkan upstream untuk ponsel Snapdragon 8 Gen 3 dan 8 Elite
> Gen 5. Status tiap bagian ada di [laporan terbaru](laporan/).

## Memasang

1. Unduh `VPhone-Android.apk` dari [Releases](https://github.com/BxiiDN/Vphone-Android-/releases) dan pasang. Butuh Android 15 ke atas.
2. Buka aplikasi, ketuk ikon papan klip di kanan atas, lalu **Jalankan diagnostik**.
3. Bila ada yang gagal, ketuk **Bagikan laporan** dan kirimkan hasilnya.
4. Untuk membuat VM: tombol **+** → *Create a VM on this phone*. Aplikasi mengunduh firmware dari server
   Apple, menyiapkannya, dan memulihkannya di perangkat.

Membuat VM butuh sekitar 60 GB ruang kosong dan berjalan **berjam-jam**. Sambungkan pengisi daya dan tutup
aplikasi lain. Alternatifnya, VM yang dibuat di perangkat lain bisa diimpor sebagai berkas `.vphone`.

## Yang perlu diketahui

- **Lambat.** Snapdragon 870 tidak memberi akses virtualisasi ke aplikasi biasa, jadi setiap instruksi
  iOS diterjemahkan. Jangan mengharapkan kecepatan iPhone.
- **RAM 8 GB sempit.** Bawaannya guest 2 GB. iPhone dengan RAM terkecil yang didukung iOS 26 punya 3 GB, jadi 1 GB dan
  1,5 GB tersedia sebagai pilihan tetapi kecil kemungkinannya sampai ke Home Screen.
- **Firmware tidak disertakan.** iOS diunduh pengguna dari Apple. Lisensi Apple membatasi perangkat tempat
  iOS boleh dijalankan; mematuhinya tanggung jawab pengguna.

## Dokumentasi

| Dokumen | Isi |
|---|---|
| [docs/AUDIT.md](docs/AUDIT.md) | Audit vphone-cli, ketergantungan macOS, dan apa yang dipakai ulang |
| [docs/ARSITEKTUR.md](docs/ARSITEKTUR.md) | Susunan aplikasi, perubahan untuk Pad 6, memori, GPU |
| [docs/MEMBANGUN.md](docs/MEMBANGUN.md) | GitHub Actions, kunci tanda tangan, build lokal |
| [laporan/](laporan/) | Laporan pekerjaan dan status |
| [CHANGELOG.md](CHANGELOG.md) | Catatan perubahan |
| [docs/UPSTREAM-ANDROID.md](docs/UPSTREAM-ANDROID.md) | Dokumentasi teknis port Android upstream (bahasa Inggris) |

## Atribusi dan lisensi

VPhone-Android berdiri di atas pekerjaan orang lain:

- [Lakr233/vphone-cli](https://github.com/Lakr233/vphone-cli): iPhone virtual, patch firmware, vphoned (MIT)
- [YahiaAngelo/vphone-linux](https://github.com/YahiaAngelo/vphone-linux) dan [qemu-vphone](https://github.com/YahiaAngelo/qemu-vphone): mesin `vresearch101` di QEMU, pembuatan VM di Linux (MIT; QEMU GPL/AGPL)
- [akshaynexus/vphone-android](https://github.com/akshaynexus/vphone-android): port Android yang menjadi basis repositori ini (MIT)
- [ChefKissInc/QEMUAppleSilicon](https://github.com/ChefKissInc/QEMUAppleSilicon), [steelbrain/reims-vgpu](https://github.com/steelbrain/reims-vgpu) dan [metal2vulkan](https://github.com/steelbrain/metal2vulkan), [OpenAVB](https://github.com/owngoal-dev/OpenAVB), [OpenSEP](https://github.com/owngoal-dev/OpenSEP), [Mesa Turnip](https://gitlab.freedesktop.org/mesa/mesa), [libadrenotools](https://github.com/bylaws/libadrenotools)

Riwayat Git upstream disimpan utuh; tiap commit lama mencantumkan `Upstream-Commit`. Kode di repositori ini
MIT ([LICENSE](LICENSE)), tetapi APK menggabungkan QEMU, sehingga distribusinya tunduk pada GPL-3.0/AGPL-3.0:
lihat [docs/LICENSING.md](docs/LICENSING.md).

Apple, iPhone, dan iOS adalah merek Apple Inc. Proyek ini tidak berafiliasi dengan Apple.

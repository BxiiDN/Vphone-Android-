# Catatan perubahan

## 0.8.5

- **Jam iOS berjalan 4 kali lebih lambat selama penyiapan** di perangkat 8 GB (`VPHONE_CLOCK_DIV`). Di Pad 6
  migrasi data iOS melewati batas waktunya sendiri, lalu iOS berhenti dengan
  `datamigrator plugin SpringBoard.migrator hang`. Semua batas waktu iOS kini ikut lebih panjang. Setelah
  penyiapan selesai, jam kembali normal.
- Bila migrasi tetap kehabisan waktu, iOS dijalankan lagi sendiri untuk melanjutkannya, paling banyak 4 kali.
- *Kernel panic* dikenali langsung beserta kalimat penyebabnya, tidak lagi menunggu 15 menit.
- Pesan mesin GPU masuk ke log langkah (`[gpu]`), termasuk akhir pesan dari boot sebelumnya.
- Agen guest ditanya lebih jarang bila jawabannya lambat; di Pad 6 pertanyaan itu memakan setengah CPU iOS.
- Pengaturan tampilan ringan dan batas peluncuran aplikasi dipasang sejak agen menjawab, bukan di akhir.

## 0.8.4

- **GPU memakai RAM guest di kernel 4.19** (Xiaomi Pad 6). Boot pertama berhenti saat iOS mengirim gambar
  pertamanya: driver kernel menolak RAM yang berkasnya masih dibuka QEMU. Turnip kini mengimpornya lewat
  thread dengan tabel berkas sendiri. Kernel lain tidak berubah. Belum diuji di Pad 6.
- Diagnostik menguji hal yang sama dalam hitungan detik: *RAM guest dipakai langsung oleh GPU*.
- Bila kernel masih menolak, log kini memuat alasannya.

## 0.8.3

- **Patch firmware tidak lagi menghabiskan RAM.** Puncaknya turun dari 5.014 MiB menjadi 210 MiB untuk
  kernelcache yang sama, dengan hasil yang identik byte demi byte (diukur di runner Linux). Inilah sebab
  *Patch the firmware* dihentikan dengan status 137 di tablet 8 GB. Pengulangan dari 0.8.2 tetap ada.
- VM yang gagal di versi sebelumnya bisa dilanjutkan dengan *Retry from the failed step*.

## 0.8.2

- **Langkah offline yang dihentikan Android diulang sendiri** (membaca driver GPU, menggabungkan, dan
  mem-patch firmware), paling banyak dua kali, setelah jeda 20 detik. Di Pad 6, *Patch the firmware*
  berhenti dengan status 137, yaitu dihentikan dari luar aplikasi. Firmware digabungkan ulang lebih dulu,
  jadi tidak pernah di-patch dua kali, dan tidak ada yang diunduh ulang.
- Penyebab penghentian itu belum terbukti. Log kini mencatat memori alat, memori tersisa, dan prioritas
  proses saat itu, dan ditulis per baris sehingga titik berhentinya terlihat.
- VM yang gagal di 0.8.1 bisa dilanjutkan dengan *Retry from the failed step*.

## 0.8.1

- **Layar pembuatan VM tidak lagi terpotong di lanskap.** Layar itu dikunci ke potret, sehingga tablet
  menampilkannya sebagai jendela sempit dengan sisi hitam. Kini mengisi seluruh layar dan mengikuti orientasi.
- Layar pembuatan VM dan pengaturan memakai dua kolom di lanskap. Penyimpanan dan diagnostik mengisi lebar layar.
- Memutar tablet saat memilih perangkat dan versi iOS tidak menghapus pilihan.
- Proses pembuatan VM, engine, dan format data tidak berubah.

## 0.8.0

Rilis pertama VPhone-Android, berbasis port Android `akshaynexus/vphone-android` 0.7.2.
**Belum diuji di Xiaomi Pad 6.** Jalankan *Diagnostik perangkat* lebih dulu dan kirimkan laporannya.

- **Snapdragon 870 (ARMv8.2):** engine GPU tidak lagi membutuhkan instruksi LSE2. Build sebelumnya
  dikompilasi untuk ARMv9 dan akan berhenti dengan SIGBUS pada akses atomik yang tidak sejajar.
- **Profil 8 GB:** guest 2 GB, cache JIT 512 MB, 4 vCPU (satu per core besar), 60 Hz, dan layanan iOS
  yang dipangkas. Pilihan RAM 1, 1,5, 2, 3, dan 4 GB; cache JIT mulai 64 MB.
- **Membuat VM di perangkat 8 GB:** sebelumnya ditolak, karena perangkat "8 GB" melaporkan kurang dari
  8 GiB. RAM guest selama restore (6 GB) kini berada di berkas yang bisa ditulis balik Android.
- **RAM in storage:** pilihan yang sama untuk boot biasa, bila VM perlu RAM lebih besar daripada yang muat.
- **Diagnostik perangkat:** CPU, JIT, RAM, disk, fitur Vulkan, dan rendering GPU yang diperiksa piksel
  demi piksel, dengan laporan yang bisa dibagikan.
- Layar VM mengikuti orientasi tablet. iOS sendiri tetap potret.
- Nama, ID aplikasi (`com.bxiidn.vphone`), pembaruan dari repositori ini, APK debug dan release.

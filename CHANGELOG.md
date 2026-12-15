# Catatan perubahan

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

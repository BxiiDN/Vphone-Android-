# Audit vphone-cli untuk Android

Diperiksa 15 Desember 2026 pada commit `10e4fad4`. Jumlah baris dihitung dari berkas Swift, C, dan Objective-C.

## Isi dan nasib tiap komponen

| Komponen | Baris | Ketergantungan macOS | Di Android |
|---|---:|---|---|
| `FirmwarePatcher` (patch iBoot, TXM, kernel, SEP) | 62.735 | Sedikit: Foundation, CryptoKit | **Dipakai ulang**, dikompilasi dengan Swift SDK untuk Android |
| `VPhoneRestore` (DFU, restore, TSS) | 28.431 | Sedikit: IOKit USB | **Dipakai ulang**; USB diganti USB virtual QEMU |
| `VPhoneCommand` | 19.125 | Sebagian | **Dipakai ulang** untuk `fw`, `restore`, `cfw`, `sign` |
| `VPhoneKit` | 50.544 | Sebagian (Network, Security) | Sebagian |
| `VPhoneDaemon` (vphoned, berjalan di iOS) | 36.406 | Tidak ada: kode guest | **Dipakai apa adanya** dari rilis upstream |
| `VPhoneGuestComponents` (dylib guest) | 39.447 | Tidak ada: kode guest | **Dipakai apa adanya** |
| `VPhoneVirtualization` | 39.944 | **Total**: Virtualization.framework, AppKit | **Diganti QEMU** dan aplikasi Android |
| `VPhoneLaunchpad` | 24.573 | Total: SwiftUI macOS, SMJobBless | **Diganti** antarmuka Compose |
| `VPhoneEscalator` | 1.196 | Total: amfid | Tidak diperlukan |

## Yang tidak bisa dibawa dari macOS

`VPhoneVirtualization` memakai API privat Virtualization.framework: model perangkat keras PV=3,
koprosesor SEP, layar sentuh USB, batere sintetis, GPU paravirtual, video, dan Neural Engine. Semuanya
hanya ada di macOS dan butuh entitlement Apple. Penggantinya:

| Fungsi di macOS | Pengganti di Android |
|---|---|
| Virtualization.framework (hypervisor) | QEMU TCG, mesin `vresearch101`, CPU `apple-gxf` |
| SEP | Core kedua di QEMU dengan ruang alamat dan GIC sendiri |
| AVPBooter, AVPSEPBooter | OpenAVB dan OpenSEP (open source) |
| ParavirtualizedGraphics + Metal | reims-vgpu + metal2vulkan → Vulkan (Turnip) |
| Layar sentuh `_VZUSBTouchScreen` | `usb-touchscreen` QEMU dengan deskriptor HID yang sama |
| Jaringan vmnet | NAT mode pengguna (libslirp) |
| Audio | `virtio-sound` → AAudio |
| Video Toolbox, Neural Engine, kamera | Belum ada |

## Arsitektur guest

Guest adalah **ARM64e**, bukan x86_64. Eksekusi langsung di CPU host tidak dimungkinkan untuk jalur ini:

- Kernel guest berjalan di EL1 di bawah SPTM dan TXM, yang memakai level eksekusi khusus Apple (GXF) dan
  izin memori SPRR. Kedua fitur itu tidak ada di Snapdragon.
- Aplikasi Android tanpa root tidak mendapat KVM; EL2 di Snapdragon 870 dipegang hypervisor Qualcomm.
- Guest memakai PAC dan ekstensi ARMv8.5 ke atas; Snapdragon 870 adalah ARMv8.2.

Karena itu dipilih **penerjemahan instruksi ARM64 ke ARM64 (QEMU TCG)**. Jalur lain yang menjalankan userland
iOS langsung di CPU, tanpa kernel Apple, sudah ada di proyek iDroid. Itu arsitektur yang berbeda: lebih cepat, tetapi bukan
mesin virtual vphone-cli dan tidak menjalankan kernel iOS.

## Temuan khusus Xiaomi Pad 6

Port Android upstream ditulis untuk ponsel 12 sampai 24 GB dengan CPU ARMv9. Empat hal menghalanginya di Pad 6:

1. **LSE2.** Engine GPU dikompilasi dengan `+lse2` dan memakai `ldar`, `ldapr`, `stlr`, `ldsetal` pada
   alamat tak sejajar. Cortex-A77 dan A55 memberi SIGBUS di sana. *Diperbaiki.*
2. **Batas 8192 MiB.** Pembuatan VM ditolak di bawah 8 GiB, padahal perangkat "8 GB" melaporkan sekitar 7,3 GiB. *Diperbaiki.*
3. **RAM guest.** Bawaannya 4 GB, dan 6 GB saat restore. Keduanya tidak muat di RAM tablet ini. *Diperbaiki dengan profil
   8 GB dan RAM berbasis berkas.*
4. **Fitur Adreno 6xx.** Beberapa tambahan Turnip upstream hanya aktif untuk Adreno 7xx ke atas: input/output
   16 bit antar tahap shader, push constant 8/16 bit, dan `fragment_shader_interlock`. Adreno 650 juga tidak punya
   `storageBuffer8BitAccess`. metal2vulkan punya jalur untuk perangkat tanpa fitur-fitur ini, tetapi **belum dibuktikan** dengan
   iOS di Adreno 650 lewat engine ini.

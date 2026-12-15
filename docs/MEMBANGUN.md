# Membangun

## GitHub Actions

`.github/workflows/android.yml` berjalan pada setiap push ke `main`:

| Job | Hasil |
|---|---|
| Unit test native | Tes Rust, termasuk menggambar dengan driver Vulkan perangkat lunak |
| Atomik tanpa LSE2 | Tes patch Pad 6 di runner ARM64 asli |
| Engine | `libqemu-vphone.so` |
| Turnip | `libvulkan_freedreno.so` |
| Alat pembuatan VM | `libvphone_cli.so`, USB virtual, APFS |
| APK | `VPhone-Android.apk` dan `VPhone-Android-debug.apk` |
| Terbitkan | Rilis GitHub (prerelease) |
| Laporan | Status dan akhir log tiap langkah di branch `ci-status` |

Engine, Turnip, dan alat pembuatan VM disimpan di cache dan hanya dibangun ulang bila sumbernya berubah.

## Kunci tanda tangan

Android hanya memasang pembaruan yang ditandatangani kunci yang sama, dan uninstall menghapus semua VM. Simpan
keystore (base64) sebagai secret repositori `ANDROID_KEYSTORE`. Bila kata sandinya bukan `android` atau aliasnya bukan
`vphone`, tambahkan `ANDROID_KEYSTORE_PASSWORD` dan `ANDROID_KEY_ALIAS`.

Tanpa secret itu, APK memakai kunci sekali pakai dan terbit di rilis `uji`. Dengan secret, setiap `versionName` baru di
`android/app/build.gradle.kts` terbit sebagai `vX.Y.Z`.

## Engine

`android/engines.lock` mengunci commit QEMU, reims-vgpu, dan metal2vulkan. Ini pengganti submodule: repositori ini
berformat SHA-256, yang tidak bisa menunjuk ke commit SHA-1. `android/scripts/apply-patches.sh` mengambilnya lalu
menerapkan `android/patches/*.patch` (upstream) dan `android/patches/pad6/` (repositori ini).

## Lokal

Butuh Linux x86-64, Android SDK (platform 37, build-tools 37, CMake), NDK 28.2.13676358, Rust, dan Swift 6.4.1:

    android/build-all.sh

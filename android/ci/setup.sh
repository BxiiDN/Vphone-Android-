#!/bin/bash
# Menyiapkan runner ubuntu-24.04 (x86-64) untuk android/scripts. Argumen: apt | ndk | swift | space.
set -euo pipefail
for part in "$@"; do
  case "$part" in
    space)
      sudo rm -rf /usr/share/dotnet /opt/ghc /usr/local/.ghcup /usr/local/share/boost /opt/hostedtoolcache/CodeQL /usr/share/swift
      df -h / ;;
    apt)
      sudo apt-get update -q
      sudo apt-get install -qy ninja-build glslang-tools spirv-tools bison flex autoconf automake libtool pkg-config \
        python3-venv python3-pip rsync patch xz-utils zstd gettext texinfo
      # Mesa dan glib butuh meson yang lebih baru daripada milik Ubuntu 24.04.
      sudo pip3 install --break-system-packages --ignore-installed 'meson>=1.7' mako pyyaml packaging ;;
    libplist)
      # usbmuxd versi host butuh libplist 2.7; Ubuntu 24.04 membawa 2.3. Sumber dan SHA-256 sama dengan
      # yang dipakai android/scripts/build-vusb.sh.
      d=$(mktemp -d)
      curl -fsSL --retry 3 -o "$d/p.tar.bz2" https://github.com/libimobiledevice/libplist/releases/download/2.7.0/libplist-2.7.0.tar.bz2
      echo "7ac42301e896b1ebe3c654634780c82baa7cb70df8554e683ff89f7c2643eb8b  $d/p.tar.bz2" | sha256sum -c -
      tar -xjf "$d/p.tar.bz2" -C "$d" --strip-components=1
      (cd "$d" && ./configure --prefix=/usr --libdir=/usr/lib/x86_64-linux-gnu --without-cython --without-tools >/dev/null && make -j"$(nproc)" >/dev/null && sudo make install >/dev/null)
      sudo ldconfig
      pkg-config --modversion libplist-2.0 ;;
    ndk)
      sdk=$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager
      yes | "$sdk" --licenses >/dev/null || true
      "$sdk" --install 'ndk;28.2.13676358' 'cmake;3.31.6' >/dev/null
      "$sdk" --install 'platforms;android-37.0' 'build-tools;37.0.0' >/dev/null || "$sdk" --install 'platforms;android-37' >/dev/null
      ls "$ANDROID_HOME/ndk" "$ANDROID_HOME/platforms"
      rustup toolchain install stable --profile minimal
      rustup default stable
      rustup target add aarch64-linux-android
      rustc --version ;;
    swift)
      url=https://download.swift.org/swift-6.4.1-release/ubuntu2404/swift-6.4.1-RELEASE/swift-6.4.1-RELEASE-ubuntu24.04.tar.gz
      mkdir -p "$HOME/swift"
      curl -fsSL --retry 3 "$url" | tar -xz --strip-components=1 -C "$HOME/swift"
      "$HOME/swift/usr/bin/swift" --version ;;
  esac
done

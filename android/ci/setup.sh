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
        libplist-dev python3-venv python3-pip rsync patch xz-utils zstd gettext texinfo
      # Mesa dan glib butuh meson yang lebih baru daripada milik Ubuntu 24.04.
      sudo pip3 install --break-system-packages --ignore-installed 'meson>=1.7' mako pyyaml packaging ;;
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

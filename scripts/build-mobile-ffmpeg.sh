#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE_DIR="${VEDITOR_FFMPEG_KIT_NEXT_SRC:-$ROOT/.mobile-deps/ffmpeg-kit-next}"
PLUGIN_DIR="$ROOT/crates/mobile-media-plugin"
VERSION="v9.0.2"

if ! command -v nix >/dev/null 2>&1; then
  echo "Nix is required to build the pinned FFmpegKitNext mobile libraries." >&2
  exit 1
fi

if [ ! -d "$SOURCE_DIR/.git" ]; then
  mkdir -p "$(dirname "$SOURCE_DIR")"
  git clone --depth 1 --branch "$VERSION" \
    https://github.com/arthenica/ffmpeg-kit-next.git "$SOURCE_DIR"
fi

case "${1:-}" in
  android)
    "$SOURCE_DIR/nix-android.sh" -p android-r27d
    mkdir -p "$PLUGIN_DIR/android/maven"
    cp -R "$SOURCE_DIR/prebuilt/bundle-android-aar-24-maven/." \
      "$PLUGIN_DIR/android/maven/"
    ;;
  ios)
    if [ "$(uname -s)" != "Darwin" ]; then
      echo "The iOS FFmpegKitNext libraries must be built on macOS with Xcode." >&2
      exit 1
    fi
    "$SOURCE_DIR/nix-ios.sh" -p xcode26 -x --spm
    frameworks_dir="$PLUGIN_DIR/ios/Frameworks"
    mkdir -p "$frameworks_dir"
    for name in ffmpegkit libavcodec libavdevice libavfilter libavformat \
      libavutil libswresample libswscale; do
      framework="$(find "$SOURCE_DIR/prebuilt" \
        -path "*/bundle-apple-xcframework-ios-*/*/$name.xcframework" \
        -type d -print -quit)"
      if [ -z "$framework" ]; then
        echo "Missing FFmpegKitNext iOS framework: $name" >&2
        exit 1
      fi
      cp -R "$framework" "$frameworks_dir/"
    done
    ;;
  *)
    echo "Usage: $0 android|ios" >&2
    exit 2
    ;;
esac

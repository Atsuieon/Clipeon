#!/bin/bash
# FFmpeg dla Clipeona na Maca: build LGPL (bez --enable-gpl i bez nonfree) ze źródeł, osobno dla procesorów
# Apple (arm64) i Intel (x86_64), sklejony w jeden plik programu. Bez bibliotek z zewnątrz: H.264/HEVC koduje
# VideoToolbox, AAC wbudowany enkoder, mikrofon AVFoundation — wszystko z systemu.
# Użycie: bash instalator/ffmpeg-mac.sh <folder wyjściowy>   (zmienna FFMPEG_GALAZ, domyślnie release/8.1)
set -euo pipefail
wyjscie="$(mkdir -p "$1" && cd "$1" && pwd)"
galaz="${FFMPEG_GALAZ:-release/8.1}"
praca="$(mktemp -d)"
cd "$praca"
git clone --depth 1 --branch "$galaz" https://github.com/FFmpeg/FFmpeg.git zrodla
# nasm przyspiesza swscale (BGRA → NV12 przy każdej klatce) na Macach z Intelem
command -v nasm >/dev/null || brew install nasm

wspolne=(
  --disable-gpl --disable-nonfree --disable-doc --disable-ffplay --disable-ffprobe --disable-debug
  --disable-shared --enable-static --enable-pic
  --enable-videotoolbox --enable-audiotoolbox
  --disable-sdl2 --disable-xlib --disable-libxcb --disable-securetransport
)
procesory=$(sysctl -n hw.ncpu)
for arch in arm64 x86_64; do
  mkdir -p "build-$arch"
  (
    cd "build-$arch"
    flagi="-arch $arch -mmacosx-version-min=13.0"
    dodatkowe=()
    if [ "$arch" != "$(uname -m)" ]; then
      # Budowanie dla drugiego procesora (FFmpeg nazywa arm64 „aarch64”)
      dodatkowe=(--enable-cross-compile --target-os=darwin --arch="$([ "$arch" = arm64 ] && echo aarch64 || echo x86_64)")
    fi
    # ${x[@]+…}: pusta tablica bez błędu „unbound variable” w bashu 3.2 z macOS
    ../zrodla/configure "${wspolne[@]}" ${dodatkowe[@]+"${dodatkowe[@]}"} \
      --cc="clang -arch $arch" --extra-cflags="$flagi" --extra-ldflags="$flagi" \
      --prefix="$praca/inst-$arch" > configure.log || { tail -50 configure.log; tail -50 ffbuild/config.log; exit 1; }
    make -j"$procesory" ffmpeg > make.log 2>&1 || { tail -80 make.log; exit 1; }
  )
done
lipo -create build-arm64/ffmpeg build-x86_64/ffmpeg -output "$wyjscie/ffmpeg"
strip -x "$wyjscie/ffmpeg" || true
# Podpis „ad hoc” — procesory Apple nie uruchomią programu bez żadnego podpisu
codesign --force --sign - "$wyjscie/ffmpeg"
cp zrodla/COPYING.LGPLv2.1 "$wyjscie/LICENSE.txt"
{
  "$wyjscie/ffmpeg" -hide_banner -version
  echo "Źródło: https://github.com/FFmpeg/FFmpeg/tree/$galaz (zbudowane przez instalator/ffmpeg-mac.sh)"
} > "$wyjscie/WERSJA.txt"
head -3 "$wyjscie/WERSJA.txt"

#!/usr/bin/env bash
# Cross-build the Windows portable archive on Linux x86_64 with MinGW-w64.
set -euo pipefail
cd "$(dirname "$0")/.."
sha256sum -c vendor/SHA256SUMS
dir="$PWD/target/windows"
name=tahu-mirror_0.2.0_windows-x64
out="$dir/$name"
mkdir -p "$out" dist
archive="$dir/SDL2.tar.gz"
if [ ! -s "$archive" ]; then
    curl -fsSL --retry 3 https://github.com/libsdl-org/SDL/releases/download/release-2.32.10/SDL2-devel-2.32.10-mingw.tar.gz -o "$archive.part"
    mv "$archive.part" "$archive"
fi
echo "83a5d74012311edc3c0d40ea6faecbe57ad692aa033fa5dc273cc937e3938ff2  $archive" | sha256sum -c -
tar xzf "$archive" -C "$dir"
sdl="$dir/SDL2-2.32.10"
export SDL2_LIB_DIR="$sdl/x86_64-w64-mingw32/lib"
for lib in libstdc++.a libwinpthread.a; do
    cp "$(x86_64-w64-mingw32-g++ -print-file-name=$lib)" "$SDL2_LIB_DIR/"
done
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/build"
export CXXFLAGS_x86_64_pc_windows_gnu="-ffile-prefix-map=$HOME=/build"
cargo rustc --release --locked --target x86_64-pc-windows-gnu -- -C link-arg=-static-libgcc -C link-arg=-Wl,-Bstatic -C link-arg=-lwinpthread
exe=target/x86_64-pc-windows-gnu/release/tahu-mirror.exe
x86_64-w64-mingw32-objdump -p "$exe" > "$dir/imports.txt"
if grep -Ei 'DLL Name: (libgcc|libstdc|libwinpthread)' "$dir/imports.txt"; then
    echo "Unexpected dynamic MinGW runtime" >&2
    exit 1
fi
cp "$exe" "$sdl/x86_64-w64-mingw32/bin/SDL2.dll" vendor/scrcpy-server-v5.2 package/WINDOWS.txt LICENSE NOTICE vendor/LICENSE-{scrcpy,OpenH264} "$out/"
cp "$sdl/LICENSE.txt" "$out/LICENSE-SDL2.txt"
ffmpeg -loglevel error -y -f lavfi -i testsrc2=size=640x360:rate=30 -t 1 -c:v libx264 -crf 27 -preset veryfast -tune zerolatency -x264-params aud=1 -f h264 "$out/demo.h264"
# Enumerate archive entries to exclude local ADB files, logs and test data.
(
    cd "$dir"
    rm -f "$name.zip"
    zip -q -9 "$name.zip" "$name"/{tahu-mirror.exe,SDL2.dll,demo.h264,scrcpy-server-v5.2,WINDOWS.txt,LICENSE,NOTICE,LICENSE-scrcpy,LICENSE-OpenH264,LICENSE-SDL2.txt}
)
mv "$dir/$name.zip" dist/
unzip -tq "dist/$name.zip"

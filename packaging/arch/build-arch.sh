#!/bin/sh
# Build an Arch package inside an archlinux container as a non-root user.
set -eu

: "${VERSION:?VERSION is required}"
: "${SOURCE_SHA256:?SOURCE_SHA256 is required}"

pacman -Syu --noconfirm --needed base-devel rust gtk4 cairo tesseract tesseract-data-eng pkgconf
rustc --version
cargo --version
id builder >/dev/null 2>&1 || useradd -m builder

BUILD_ROOT="/tmp/snipdraft-build"
rm -rf "$BUILD_ROOT"
mkdir -p "$BUILD_ROOT"
cp "/src/target/arch/snipdraft-${VERSION}.tar.gz" "$BUILD_ROOT/"
cp /src/packaging/arch/PKGBUILD "$BUILD_ROOT/"
chown -R builder:builder "$BUILD_ROOT"

su -s /bin/bash builder -c "cd '$BUILD_ROOT' && SNIPDRAFT_SOURCE_SHA256='${SOURCE_SHA256}' makepkg --nodeps --noconfirm"

mkdir -p "/src/dist/arch"
FOUND=0
for pkg in "$BUILD_ROOT"/snipdraft-*.pkg.tar.zst; do
    case "$pkg" in
        *-debug-*) continue ;;
    esac
    cp "$pkg" "/src/dist/arch/"
    FOUND=1
done
[ "$FOUND" -eq 1 ] || {
    echo "main snipdraft Arch package was not produced" >&2
    exit 1
}

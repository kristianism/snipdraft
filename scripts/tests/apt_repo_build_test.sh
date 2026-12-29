#!/bin/sh
# Deterministic tests for packaging/apt/build-repo.sh using fixture packages
# and a throwaway GnuPG key. No network or root required.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
BUILDER="$ROOT/packaging/apt/build-repo.sh"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-apt-build-test.XXXXXX")
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
export GNUPGHOME="$TMP/gnupg"
mkdir -m 700 "$GNUPGHOME"

for tool in dpkg-deb dpkg-scanpackages apt-ftparchive gpg gpgv gzip sha256sum; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        printf 'missing required test tool: %s\n' "$tool" >&2
        exit 1
    fi
done

gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key \
    "Snipdraft Test Signing <apt-test@example.invalid>" ed25519 sign 2y >/dev/null 2>&1
FPR=$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/{print $10; exit}')
[ -n "$FPR" ]

pass=0
fail=0
check() {
    if "$@"; then
        pass=$((pass + 1))
        printf 'ok %s\n' "$*"
    else
        fail=$((fail + 1))
        printf 'not ok %s\n' "$*" >&2
    fi
}
expect_fail() {
    if "$@"; then
        return 1
    fi
    return 0
}

make_deb() {
    out=$1
    version=$2
    arch=$3
    name=${4:-snipdraft}
    root="$TMP/debroot-$name-$version-$arch"
    rm -rf "$root"
    mkdir -p "$root/DEBIAN" "$root/usr/share/doc/$name"
    cat > "$root/DEBIAN/control" <<EOF
Package: $name
Version: $version
Architecture: $arch
Maintainer: Snipdraft Test <apt-test@example.invalid>
Description: Snipdraft APT fixture package
EOF
    printf 'fixture %s %s\n' "$version" "$arch" > "$root/usr/share/doc/$name/fixture"
    dpkg-deb --root-owner-group --build "$root" "$out" >/dev/null
}

IN="$TMP/in"
OUT="$TMP/out"
mkdir -p "$IN"
make_deb "$IN/snipdraft_0.1.0-1_amd64.deb" 0.1.0-1 amd64
make_deb "$IN/snipdraft_0.1.1-1_amd64.deb" 0.1.1-1 amd64
make_deb "$IN/snipdraft_0.1.0-1_arm64.deb" 0.1.0-1 arm64
make_deb "$IN/snipdraft_0.1.1-1_arm64.deb" 0.1.1-1 arm64
printf 'not a package\n' > "$IN/install.sh"

# 1. Builds both architectures with signed InRelease and Release.gpg.
expect_ok=0
if sh "$BUILDER" --input "$IN" --output "$OUT" --architectures amd64,arm64 --key "$FPR" >/dev/null 2>"$TMP/build.err"; then
    expect_ok=1
fi
if [ "$expect_ok" -ne 1 ]; then
    cat "$TMP/build.err" >&2
fi
check test "$expect_ok" -eq 1
check test -f "$OUT/.snipdraft-apt-repo"
check test -f "$OUT/snipdraft-archive-keyring.gpg"
check test -f "$OUT/dists/stable/InRelease"
check test -f "$OUT/dists/stable/Release"
check test -f "$OUT/dists/stable/Release.gpg"
check test -f "$OUT/dists/stable/main/binary-amd64/Packages"
check test -f "$OUT/dists/stable/main/binary-amd64/Packages.gz"
check test -f "$OUT/dists/stable/main/binary-arm64/Packages"
check test -f "$OUT/dists/stable/main/binary-arm64/Packages.gz"
check test -f "$OUT/pool/main/s/snipdraft/snipdraft_0.1.0-1_amd64.deb"
check test -f "$OUT/pool/main/s/snipdraft/snipdraft_0.1.1-1_amd64.deb"
check test -f "$OUT/pool/main/s/snipdraft/snipdraft_0.1.0-1_arm64.deb"
check test -f "$OUT/pool/main/s/snipdraft/snipdraft_0.1.1-1_arm64.deb"
check test ! -e "$OUT/pool/main/s/snipdraft/install.sh"

# 2. Signatures verify with the exported keyring.
check gpgv --keyring "$OUT/snipdraft-archive-keyring.gpg" "$OUT/dists/stable/InRelease" >/dev/null 2>&1
check gpgv --keyring "$OUT/snipdraft-archive-keyring.gpg" "$OUT/dists/stable/Release.gpg" "$OUT/dists/stable/Release" >/dev/null 2>&1

# 3. Release metadata and architecture indexes are complete and consistent.
for field in "Origin: Snipdraft" "Label: Snipdraft" "Suite: stable" "Codename: stable" "Components: main" "Architectures: amd64 arm64"; do
    check grep -qx "$field" "$OUT/dists/stable/Release"
done
check grep -q "main/binary-amd64/Packages$" "$OUT/dists/stable/Release"
check grep -q "main/binary-amd64/Packages.gz$" "$OUT/dists/stable/Release"
check grep -q "main/binary-arm64/Packages$" "$OUT/dists/stable/Release"
check grep -q "main/binary-arm64/Packages.gz$" "$OUT/dists/stable/Release"
check grep -qx "Package: snipdraft" "$OUT/dists/stable/main/binary-amd64/Packages"
check grep -qx "Version: 0.1.0-1" "$OUT/dists/stable/main/binary-amd64/Packages"
check grep -qx "Version: 0.1.1-1" "$OUT/dists/stable/main/binary-amd64/Packages"
check grep -qx "Filename: pool/main/s/snipdraft/snipdraft_0.1.1-1_amd64.deb" "$OUT/dists/stable/main/binary-amd64/Packages"
check grep -qx "Filename: pool/main/s/snipdraft/snipdraft_0.1.1-1_arm64.deb" "$OUT/dists/stable/main/binary-arm64/Packages"
gzip -dc "$OUT/dists/stable/main/binary-amd64/Packages.gz" > "$TMP/Packages.unzipped"
check cmp -s "$OUT/dists/stable/main/binary-amd64/Packages" "$TMP/Packages.unzipped"
ACTUAL_SHA=$(sha256sum "$OUT/dists/stable/main/binary-amd64/Packages" | awk '{print $1}')
check grep -q "$ACTUAL_SHA" "$OUT/dists/stable/Release"

# 4. Rebuilding into the existing repository replaces it cleanly.
cp "$OUT/dists/stable/InRelease" "$TMP/InRelease.first"
expect_ok=0
if sh "$BUILDER" --input "$IN" --output "$OUT" --architectures amd64,arm64 --key "$FPR" >/dev/null 2>&1; then
    expect_ok=1
fi
check test "$expect_ok" -eq 1
check test -f "$OUT/dists/stable/InRelease"
check test -z "$(find "$TMP" -maxdepth 1 -name 'out.tmp.*' -print)"

# 5. A single-architecture input builds when no architecture list is required.
OUT_ONE="$TMP/out-one"
IN_ONE="$TMP/in-one"
mkdir -p "$IN_ONE"
cp "$IN/snipdraft_0.1.0-1_amd64.deb" "$IN_ONE/"
check sh "$BUILDER" --input "$IN_ONE" --output "$OUT_ONE" --key "$FPR" >/dev/null 2>&1
check grep -qx "Architectures: amd64" "$OUT_ONE/dists/stable/Release"
check test ! -e "$OUT_ONE/dists/stable/main/binary-arm64/Packages"

# 6. Missing required architecture fails and leaves no partial output.
expect_fail=0
if sh "$BUILDER" --input "$IN_ONE" --output "$TMP/out-missing" --architectures amd64,arm64 --key "$FPR" >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check test ! -e "$TMP/out-missing"
check test -z "$(find "$TMP" -maxdepth 1 -name 'out-missing.tmp.*' -print)"

# 7. Invalid package filenames are rejected before building.
IN_BAD="$TMP/in-bad"
mkdir -p "$IN_BAD"
cp "$IN/snipdraft_0.1.0-1_amd64.deb" "$IN_BAD/snipdraft_.deb"
expect_fail=0
if sh "$BUILDER" --input "$IN_BAD" --output "$TMP/out-bad" --key "$FPR" >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check test ! -e "$TMP/out-bad"

IN_TRAV="$TMP/in-trav"
mkdir -p "$IN_TRAV"
make_deb "$IN_TRAV/snipdraft_0.1.0-1_amd64.deb" 0.1.0-1 amd64
mv "$IN_TRAV/snipdraft_0.1.0-1_amd64.deb" "$IN_TRAV/snipdraft_0.1.0-1_riscv64.deb"
expect_fail=0
if sh "$BUILDER" --input "$IN_TRAV" --output "$TMP/out-trav" --key "$FPR" >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0

# 8. Control metadata must match the filename architecture and version.
IN_MISMATCH="$TMP/in-mismatch"
mkdir -p "$IN_MISMATCH"
make_deb "$IN_MISMATCH/snipdraft_0.1.0-1_amd64.deb" 0.1.0-1 arm64
expect_fail=0
if sh "$BUILDER" --input "$IN_MISMATCH" --output "$TMP/out-mismatch" --key "$FPR" >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0

# 9. Unexpected package names in input are rejected.
IN_NAME="$TMP/in-name"
mkdir -p "$IN_NAME"
make_deb "$IN_NAME/snipdraft_0.1.0-1_amd64.deb" 0.1.0-1 amd64 otherpackage
expect_fail=0
if sh "$BUILDER" --input "$IN_NAME" --output "$TMP/out-name" --key "$FPR" >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0

# 10. Empty input is rejected.
IN_EMPTY="$TMP/in-empty"
mkdir -p "$IN_EMPTY"
expect_fail=0
if sh "$BUILDER" --input "$IN_EMPTY" --output "$TMP/out-empty" --key "$FPR" >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0

# 11. A non-repository output directory is never clobbered.
KEEP="$TMP/keep"
mkdir -p "$KEEP"
printf 'keep me\n' > "$KEEP/important.txt"
expect_fail=0
if sh "$BUILDER" --input "$IN" --output "$KEEP" --key "$FPR" >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check grep -qx "keep me" "$KEEP/important.txt"

# 12. Unsafe output roots are rejected.
for bad in / .; do
    expect_fail=0
    if sh "$BUILDER" --input "$IN" --output "$bad" --key "$FPR" >/dev/null 2>&1; then
        expect_fail=1
    fi
    check test "$expect_fail" -eq 0
done

# 13. Missing signing key fails instead of producing unsigned metadata.
expect_fail=0
if GNUPGHOME="$TMP/empty-gnupg" sh "$BUILDER" --input "$IN" --output "$TMP/out-nokey" >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check test ! -e "$TMP/out-nokey"

# 14. Relative output paths build correctly from the caller's directory.
REL_DIR="$TMP/relative-cwd"
mkdir -p "$REL_DIR"
expect_ok=0
if (cd "$REL_DIR" && sh "$BUILDER" --input "$IN" --output rel-out --architectures amd64,arm64 --key "$FPR" >/dev/null 2>&1); then
    expect_ok=1
fi
check test "$expect_ok" -eq 1
check test -f "$REL_DIR/rel-out/dists/stable/InRelease"
check test -f "$REL_DIR/rel-out/dists/stable/main/binary-amd64/Packages"
check test -f "$REL_DIR/rel-out/dists/stable/main/binary-arm64/Packages"
check test -f "$REL_DIR/rel-out/pool/main/s/snipdraft/snipdraft_0.1.0-1_amd64.deb"
check test -z "$(find "$REL_DIR" -maxdepth 1 -name 'rel-out.tmp.*' -print)"

printf '%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]

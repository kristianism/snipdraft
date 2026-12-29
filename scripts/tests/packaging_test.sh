#!/bin/sh
# Packaging metadata and build-script integrity checks.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
TMP=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-packaging-test.XXXXXX")
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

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

# 1. PKGBUILD refuses to build without an explicit source checksum.
expect_fail=0
if env -u SNIPDRAFT_SOURCE_SHA256 bash -c 'source "$1"' _ "$ROOT/packaging/arch/PKGBUILD" \
    >"$TMP/unset.out" 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check grep -q "SNIPDRAFT_SOURCE_SHA256" "$TMP/unset.out"

# 2. PKGBUILD uses the supplied checksum in sha256sums.
SUMS=$(SNIPDRAFT_SOURCE_SHA256=abc123 bash -c 'source "$1"; printf "%s" "${sha256sums[0]}"' _ \
    "$ROOT/packaging/arch/PKGBUILD")
check test "$SUMS" = "abc123"

# 3. Packaging shell scripts parse cleanly.
for script in packaging/rpm/build-rpm.sh packaging/arch/build-arch.sh packaging/apt/build-repo.sh; do
    check sh -n "$ROOT/$script"
done

# 4. Installer and APT helper syntax.
for script in scripts/install.sh scripts/install-apt-repo.sh; do
    check sh -n "$ROOT/$script"
done

# 5. Package manifests do not opt out of checksum verification.
if grep -q 'SKIP' "$ROOT/packaging/arch/PKGBUILD"; then
    check false
else
    check true
fi

printf '%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]

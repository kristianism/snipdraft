#!/bin/sh
# Disposable end-to-end APT test for the signed Snipdraft repository.
#
# Run inside a throwaway Debian-family container:
#   docker run --rm -v "$PWD:/repo:ro" debian:13 sh /repo/scripts/tests/apt_repo_e2e.sh
#
# Verifies apt-get update, first install of version A, upgrade to version B
# with apt-get upgrade, apt-cache policy repository reporting, and rejection
# of tampered Packages or signature metadata.
set -eu

[ -x /repo/packaging/apt/build-repo.sh ] || [ -f /repo/packaging/apt/build-repo.sh ] || {
    printf 'mount the repository checkout at /repo\n' >&2
    exit 1
}
BUILDER=/repo/packaging/apt/build-repo.sh

export DEBIAN_FRONTEND=noninteractive
if ! command -v dpkg-scanpackages >/dev/null 2>&1 ||
    ! command -v apt-ftparchive >/dev/null 2>&1 ||
    ! command -v gpg >/dev/null 2>&1 ||
    ! command -v gpgv >/dev/null 2>&1; then
    apt-get update -qq
    apt-get install -y -qq --no-install-recommends dpkg-dev apt-utils gnupg gpgv ca-certificates gzip >/dev/null
fi

ARCH=$(dpkg --print-architecture)
case "$ARCH" in
    amd64|arm64) ;;
    *)
        printf 'unsupported container architecture: %s\n' "$ARCH" >&2
        exit 1
        ;;
esac

T=$(mktemp -d /tmp/snipdraft-apt-e2e.XXXXXX)
chmod 755 "$T"
export GNUPGHOME="$T/gnupg"
mkdir -m 700 "$GNUPGHOME"
gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key \
    "Snipdraft E2E <apt-e2e@example.invalid>" ed25519 sign 2y >/dev/null 2>&1
FPR=$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/{print $10; exit}')
[ -n "$FPR" ]

make_deb() {
    out=$1
    version=$2
    root="$T/root-$version"
    mkdir -p "$root/DEBIAN" "$root/usr/share/doc/snipdraft"
    cat > "$root/DEBIAN/control" <<EOF
Package: snipdraft
Version: $version
Architecture: $ARCH
Maintainer: Snipdraft E2E <apt-e2e@example.invalid>
Description: Snipdraft APT end-to-end fixture
EOF
    printf '%s\n' "$version" > "$root/usr/share/doc/snipdraft/version"
    dpkg-deb --root-owner-group --build "$root" "$out" >/dev/null
}

IN_A="$T/in-a"
mkdir -p "$IN_A"
make_deb "$IN_A/snipdraft_0.1.0-1_${ARCH}.deb" 0.1.0-1
sh "$BUILDER" --input "$IN_A" --output "$T/repo" --architectures "$ARCH" --key "$FPR"

install -d -m 755 /etc/apt/keyrings
install -m 644 "$T/repo/snipdraft-archive-keyring.gpg" /etc/apt/keyrings/snipdraft.gpg
printf 'deb [signed-by=/etc/apt/keyrings/snipdraft.gpg] file:%s stable main\n' "$T/repo" \
    > /etc/apt/sources.list.d/snipdraft.list

fail() {
    printf 'FAIL: %s\n' "$*" >&2
    exit 1
}

# 1. First update and install of version A from the signed repository.
apt-get update >"$T/update-a.log" 2>&1 || { cat "$T/update-a.log" >&2; fail "apt-get update failed for version A"; }
apt-cache policy snipdraft >"$T/policy-a.txt"
grep -q "500 file:$T/repo stable/main $ARCH Packages" "$T/policy-a.txt" ||
    { cat "$T/policy-a.txt" >&2; fail "apt-cache policy does not show the signed repository"; }
apt-get install -y snipdraft >"$T/install-a.log" 2>&1 || { cat "$T/install-a.log" >&2; fail "apt-get install failed for version A"; }
[ "$(dpkg-query -W -f='${Version}' snipdraft)" = "0.1.0-1" ] || fail "version A was not installed"

# 2. Rebuild the repository with version B in the pool, then upgrade.
IN_B="$T/in-b"
mkdir -p "$IN_B"
cp "$IN_A/snipdraft_0.1.0-1_${ARCH}.deb" "$IN_B/"
make_deb "$IN_B/snipdraft_0.1.1-1_${ARCH}.deb" 0.1.1-1
sh "$BUILDER" --input "$IN_B" --output "$T/repo" --architectures "$ARCH" --key "$FPR"
apt-get update >"$T/update-b.log" 2>&1 || { cat "$T/update-b.log" >&2; fail "apt-get update failed for version B"; }
apt-get upgrade -y >"$T/upgrade.log" 2>&1 || { cat "$T/upgrade.log" >&2; fail "apt-get upgrade failed"; }
[ "$(dpkg-query -W -f='${Version}' snipdraft)" = "0.1.1-1" ] || fail "upgrade to version B did not install"
apt-cache policy snipdraft >"$T/policy-b.txt"
grep -q "Installed: 0.1.1-1" "$T/policy-b.txt" || { cat "$T/policy-b.txt" >&2; fail "apt-cache policy missing installed version B"; }
grep -q "500 file:$T/repo stable/main $ARCH Packages" "$T/policy-b.txt" ||
    { cat "$T/policy-b.txt" >&2; fail "apt-cache policy missing repository after upgrade"; }

# 3. Tampered Packages metadata is rejected by APT on a fresh repository location.
cp -a "$T/repo" "$T/repo-tampered"
printf '\n# tampered package index\n' >> "$T/repo-tampered/dists/stable/main/binary-$ARCH/Packages"
gzip -9 -n -c "$T/repo-tampered/dists/stable/main/binary-$ARCH/Packages" \
    > "$T/repo-tampered/dists/stable/main/binary-$ARCH/Packages.gz"
printf 'deb [signed-by=/etc/apt/keyrings/snipdraft.gpg] file:%s stable main\n' "$T/repo-tampered" \
    > /etc/apt/sources.list.d/snipdraft.list
if apt-get update >"$T/tamper-packages.log" 2>&1; then
    cat "$T/tamper-packages.log" >&2
    fail "APT accepted tampered Packages metadata"
fi
if ! grep -qiE 'hash sum mismatch|does not match|failed to fetch' "$T/tamper-packages.log"; then
    cat "$T/tamper-packages.log" >&2
    fail "tampered Packages was rejected without a hash mismatch error"
fi

# 4. Tampered signatures are rejected by APT on a fresh repository location.
sh "$BUILDER" --input "$IN_B" --output "$T/repo-badsig" --architectures "$ARCH" --key "$FPR"
printf 'tampered signature\n' >> "$T/repo-badsig/dists/stable/InRelease"
printf 'tampered signature\n' >> "$T/repo-badsig/dists/stable/Release.gpg"
printf 'deb [signed-by=/etc/apt/keyrings/snipdraft.gpg] file:%s stable main\n' "$T/repo-badsig" \
    > /etc/apt/sources.list.d/snipdraft.list
if apt-get update >"$T/tamper-signature.log" 2>&1; then
    cat "$T/tamper-signature.log" >&2
    fail "APT accepted tampered repository signatures"
fi
if ! grep -qiE 'signature|not signed|GPG|NO_PUBKEY' "$T/tamper-signature.log"; then
    cat "$T/tamper-signature.log" >&2
    fail "tampered signatures were rejected without a signature error"
fi

printf 'PASS: signed APT repository update, install 0.1.0-1, upgrade to 0.1.1-1, and tamper rejection verified\n'

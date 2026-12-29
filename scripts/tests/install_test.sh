#!/bin/sh
# Deterministic installer tests using PATH fakes. No root or network required.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
INSTALL="$ROOT/scripts/install.sh"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-installer-test.XXXXXX")
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
FAKES="$TMP/bin"
mkdir -p "$FAKES"
LOG="$TMP/commands.log"
OS_DEBIAN="$TMP/debian-release"
OS_FEDORA="$TMP/fedora-release"
OS_OPENSUSE="$TMP/opensuse-release"
OS_ALPINE="$TMP/alpine-release"
OS_ARCH="$TMP/arch-release"
OS_RHEL="$TMP/rhel-release"
OS_ROCKY="$TMP/rocky-release"
OS_ALMA="$TMP/alma-release"
OS_CENTOS="$TMP/centos-release"
DEB="$TMP/fixture.deb"
MANIFEST_GOOD="$TMP/SHA256SUMS.good"
MANIFEST_BAD="$TMP/SHA256SUMS.bad"
MANIFEST_BAD_FLATPAK="$TMP/SHA256SUMS.bad-flatpak"
MANIFEST_TRAVERSAL="$TMP/SHA256SUMS.traversal"

printf 'ID=linuxmint\nID_LIKE="ubuntu debian"\nPRETTY_NAME="Linux Mint 22"\n' > "$OS_DEBIAN"
printf 'ID=fedora\nPRETTY_NAME="Fedora Test"\n' > "$OS_FEDORA"
printf 'ID="opensuse-leap"\nID_LIKE="suse opensuse"\nPRETTY_NAME="openSUSE Leap Test"\n' > "$OS_OPENSUSE"
printf 'ID=alpine\nPRETTY_NAME="Alpine Test"\n' > "$OS_ALPINE"
printf 'ID=arch\nPRETTY_NAME="Arch Test"\n' > "$OS_ARCH"
printf 'ID="rhel"\nID_LIKE="fedora"\nPRETTY_NAME="Red Hat Enterprise Linux Test"\n' > "$OS_RHEL"
printf 'ID="rocky"\nID_LIKE="rhel centos fedora"\nPRETTY_NAME="Rocky Linux Test"\n' > "$OS_ROCKY"
printf 'ID="almalinux"\nID_LIKE="rhel centos fedora"\nPRETTY_NAME="AlmaLinux Test"\n' > "$OS_ALMA"
printf 'ID="centos"\nID_LIKE="rhel fedora"\nPRETTY_NAME="CentOS Stream Test"\n' > "$OS_CENTOS"
printf 'fixture package bytes\n' > "$DEB"
HASH=$(sha256sum "$DEB" | awk '{print $1}')
printf '%s  ./snipdraft_0.1.0-1_amd64.deb\n%s  ./snipdraft_0.1.0-1_arm64.deb\n%s  ./snipdraft_0.1.0-fedora-x86_64.rpm\n%s  ./snipdraft_0.1.0-opensuse-x86_64.rpm\n%s  ./snipdraft-0.1.0-1-x86_64.pkg.tar.zst\n%s  ./snipdraft-0.1.0-x86_64.flatpak\n' "$HASH" "$HASH" "$HASH" "$HASH" "$HASH" "$HASH" > "$MANIFEST_GOOD"
printf '0000  ./snipdraft_0.1.0-1_amd64.deb\n' > "$MANIFEST_BAD"
printf '0000  ./snipdraft-0.1.0-x86_64.flatpak\n' > "$MANIFEST_BAD_FLATPAK"
printf '0000  ../escape_amd64.deb\n' > "$MANIFEST_TRAVERSAL"

cat > "$FAKES/id" <<'EOF'
#!/bin/sh
if [ "$1" = "-u" ]; then
    printf '%s\n' "${FAKE_UID:-1000}"
else
    /usr/bin/id "$@"
fi
EOF
cat > "$FAKES/uname" <<'EOF'
#!/bin/sh
printf '%s\n' "${FAKE_ARCH:-x86_64}"
EOF
cat > "$FAKES/sudo" <<'EOF'
#!/bin/sh
printf 'sudo %s\n' "$*" >> "$FAKE_LOG"
EOF
cat > "$FAKES/apt-get" <<'EOF'
#!/bin/sh
printf 'apt-get %s\n' "$*" >> "$FAKE_LOG"
EOF
cat > "$FAKES/dnf" <<'EOF'
#!/bin/sh
printf 'dnf %s\n' "$*" >> "$FAKE_LOG"
EOF
cat > "$FAKES/zypper" <<'EOF'
#!/bin/sh
printf 'zypper %s\n' "$*" >> "$FAKE_LOG"
EOF
cat > "$FAKES/pacman" <<'EOF'
#!/bin/sh
printf 'pacman %s\n' "$*" >> "$FAKE_LOG"
EOF
cat > "$FAKES/curl" <<'EOF'
#!/bin/sh
printf 'curl %s\n' "$*" >> "$FAKE_LOG"
output=""
url=""
while [ "$#" -gt 0 ]; do
    case "$1" in
        -o)
            output=$2
            shift 2
            ;;
        -*)
            shift
            ;;
        *)
            url=$1
            shift
            ;;
    esac
done
case "$url" in
    */SHA256SUMS)
        cp "$FAKE_MANIFEST" "$output"
        ;;
    *.deb|*.rpm|*.pkg.tar.zst|*.flatpak)
        cp "$FAKE_DEB" "$output"
        ;;
    *)
        exit 22
        ;;
esac
EOF
chmod +x "$FAKES"/*

run_install() {
    PATH="$FAKES:$PATH" \
    FAKE_LOG="$LOG" \
    FAKE_MANIFEST="${FAKE_MANIFEST:-$MANIFEST_GOOD}" \
    FAKE_DEB="$DEB" \
    SNIPDRAFT_OS_RELEASE="${SNIPDRAFT_OS_RELEASE:-$OS_DEBIAN}" \
    "$@"
}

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

# 1. Successful amd64 install with checksum verification.
: > "$LOG"
expect_ok=0
if run_install sh "$INSTALL" --release v0.1.0 >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "download/v0.1.0/SHA256SUMS" "$LOG"
check grep -q -- "--connect-timeout 15" "$LOG"
check grep -q -- "--max-time 180" "$LOG"
check grep -q "sudo apt-get install -y .*snipdraft_0.1.0-1_amd64.deb" "$LOG"

# 2. arm64 selects the arm64 artifact.
: > "$LOG"
expect_ok=0
if FAKE_ARCH=aarch64 PATH="$FAKES:$PATH" SNIPDRAFT_OS_RELEASE="$OS_DEBIAN" \
    FAKE_LOG="$LOG" FAKE_DEB="$DEB" FAKE_MANIFEST="$MANIFEST_GOOD" \
    sh "$INSTALL" --release v0.1.0 >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "snipdraft_0.1.0-1_arm64.deb" "$LOG"

# 3. Bad checksum aborts before install.
: > "$LOG"
check expect_fail env FAKE_MANIFEST="$MANIFEST_BAD" PATH="$FAKES:$PATH" \
    SNIPDRAFT_OS_RELEASE="$OS_DEBIAN" FAKE_LOG="$LOG" FAKE_DEB="$DEB" \
    sh "$INSTALL" --release v0.1.0
if grep -q "apt-get install" "$LOG"; then check false; else check true; fi

# 4. Unsupported distribution fails closed with the exact Flatpak fallback command.
: > "$LOG"
ERR="$TMP/unsupported.err"
expect_fail=0
if env PATH="$FAKES:$PATH" SNIPDRAFT_OS_RELEASE="$OS_ALPINE" \
    FAKE_LOG="$LOG" FAKE_DEB="$DEB" FAKE_MANIFEST="$MANIFEST_GOOD" \
    sh "$INSTALL" --release v0.1.0 >/dev/null 2>"$ERR"; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check grep -q -- "--release v0.1.0 --fallback flatpak" "$ERR"
if grep -q "curl " "$LOG"; then check false; else check true; fi

# 5. Dry-run performs no network or install actions.
: > "$LOG"
DRY=$(PATH="$FAKES:$PATH" SNIPDRAFT_OS_RELEASE="$OS_DEBIAN" FAKE_LOG="$LOG" \
    FAKE_DEB="$DEB" FAKE_MANIFEST="$MANIFEST_GOOD" \
    sh "$INSTALL" --release v0.1.0 --dry-run)
check test -z "$(cat "$LOG")"
if printf '%s\n' "$DRY" | grep -q "Package:" && printf '%s\n' "$DRY" | grep -q "apt-get install"; then
    check true
else
    check false
fi

# 6. Uninstall uses apt-get remove without downloading.
: > "$LOG"
expect_ok=0
if run_install sh "$INSTALL" --uninstall >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "sudo apt-get remove -y snipdraft" "$LOG"
if grep -q "curl " "$LOG"; then check false; else check true; fi

# 7. Root refusal prevents all actions.
: > "$LOG"
check expect_fail env FAKE_UID=0 PATH="$FAKES:$PATH" SNIPDRAFT_OS_RELEASE="$OS_DEBIAN" \
    FAKE_LOG="$LOG" FAKE_DEB="$DEB" FAKE_MANIFEST="$MANIFEST_GOOD" \
    sh "$INSTALL" --release v0.1.0
check test -z "$(cat "$LOG")"

# 8. Missing sudo is rejected before downloads.
: > "$LOG"
check expect_fail env SNIPDRAFT_SUDO=nonexistent-sudo PATH="$FAKES:$PATH" \
    SNIPDRAFT_OS_RELEASE="$OS_DEBIAN" FAKE_LOG="$LOG" FAKE_DEB="$DEB" \
    FAKE_MANIFEST="$MANIFEST_GOOD" sh "$INSTALL" --release v0.1.0
check test -z "$(cat "$LOG")"

# 9. Fedora selects dnf and the Fedora RPM.
: > "$LOG"
expect_ok=0
if run_install env SNIPDRAFT_OS_RELEASE="$OS_FEDORA" sh "$INSTALL" --release v0.1.0 >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "sudo dnf install -y .*snipdraft_0.1.0-fedora-x86_64.rpm" "$LOG"

# 10. openSUSE selects zypper and the openSUSE RPM.
: > "$LOG"
expect_ok=0
if run_install env SNIPDRAFT_OS_RELEASE="$OS_OPENSUSE" sh "$INSTALL" --release v0.1.0 >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "sudo zypper --non-interactive install .*snipdraft_0.1.0-opensuse-x86_64.rpm" "$LOG"

# 11. Arch selects pacman and the Arch package.
: > "$LOG"
expect_ok=0
if run_install env SNIPDRAFT_OS_RELEASE="$OS_ARCH" sh "$INSTALL" --release v0.1.0 >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "sudo pacman -U --noconfirm .*snipdraft-0.1.0-1-x86_64.pkg.tar.zst" "$LOG"

# 12. Unsupported distro with --fallback flatpak installs the bundle without sudo.
: > "$LOG"
cat > "$FAKES/flatpak" <<'EOF'
#!/bin/sh
printf 'flatpak %s\n' "$*" >> "$FAKE_LOG"
EOF
chmod +x "$FAKES/flatpak"
expect_ok=0
if run_install env SNIPDRAFT_OS_RELEASE="$OS_ALPINE" sh "$INSTALL" --release v0.1.0 --fallback flatpak >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "flatpak install --user --noninteractive .*snipdraft-0.1.0-x86_64.flatpak" "$LOG"
if grep -q "sudo " "$LOG"; then check false; else check true; fi

# 13. Fallback flag requires flatpak and performs no network or package actions when absent.
MIN_BIN="$TMP/min-bin"
mkdir -p "$MIN_BIN"
for cmd in basename sed head tr; do
    ln -s "$(command -v "$cmd")" "$MIN_BIN/$cmd"
done
cp "$FAKES/id" "$FAKES/uname" "$MIN_BIN/"
: > "$LOG"
ERR="$TMP/no-flatpak.err"
expect_fail=0
if env PATH="$MIN_BIN" SNIPDRAFT_OS_RELEASE="$OS_ALPINE" FAKE_LOG="$LOG" \
    /bin/sh "$INSTALL" --fallback flatpak >/dev/null 2>"$ERR"; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check grep -q "flatpak is required" "$ERR"
check test -z "$(cat "$LOG")"

# 14. Flatpak checksum mismatch aborts before installing the bundle.
: > "$LOG"
expect_fail=0
if run_install env FAKE_MANIFEST="$MANIFEST_BAD_FLATPAK" sh "$INSTALL" --release v0.1.0 --fallback flatpak >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
if grep -q "flatpak install" "$LOG"; then check false; else check true; fi

# 15. Flatpak fallback uninstall removes the user bundle without sudo or downloads.
: > "$LOG"
expect_ok=0
if run_install sh "$INSTALL" --uninstall --fallback flatpak >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "flatpak uninstall --user --noninteractive io.github.kristianism.Snipdraft" "$LOG"
if grep -q "sudo " "$LOG"; then check false; else check true; fi
if grep -q "curl " "$LOG"; then check false; else check true; fi

# 16. Fallback dry-run prints the resolved Flatpak plan without actions.
: > "$LOG"
DRY=$(run_install sh "$INSTALL" --release v0.1.0 --dry-run --fallback flatpak)
check test -z "$(cat "$LOG")"
if printf '%s\n' "$DRY" | grep -q "flatpak install --user --noninteractive"; then
    check true
else
    check false
fi

# 17. Unsupported fallback value is rejected.
: > "$LOG"
check expect_fail env PATH="$FAKES:$PATH" SNIPDRAFT_OS_RELEASE="$OS_ALPINE" \
    FAKE_LOG="$LOG" sh "$INSTALL" --fallback appimage
check test -z "$(cat "$LOG")"

# 18. Traversal package names in SHA256SUMS are rejected before download/install.
: > "$LOG"
ERR="$TMP/traversal.err"
expect_fail=0
if run_install env FAKE_MANIFEST="$MANIFEST_TRAVERSAL" sh "$INSTALL" --release v0.1.0 >/dev/null 2>"$ERR"; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check grep -q "invalid package name" "$ERR"
if grep -q "escape_amd64.deb" "$LOG"; then check false; else check true; fi

# 19. RHEL-family distributions fail closed with Flatpak guidance and no actions.
for name in rhel rocky alma centos; do
    case "$name" in
        rhel) os_file="$OS_RHEL" ;;
        rocky) os_file="$OS_ROCKY" ;;
        alma) os_file="$OS_ALMA" ;;
        centos) os_file="$OS_CENTOS" ;;
    esac
    : > "$LOG"
    ERR="$TMP/$name.err"
    expect_fail=0
    if env PATH="$FAKES:$PATH" SNIPDRAFT_OS_RELEASE="$os_file" \
        FAKE_LOG="$LOG" FAKE_DEB="$DEB" FAKE_MANIFEST="$MANIFEST_GOOD" \
        sh "$INSTALL" --release v0.1.0 >/dev/null 2>"$ERR"; then
        expect_fail=1
    fi
    check test "$expect_fail" -eq 0
    check grep -q -- "--release v0.1.0 --fallback flatpak" "$ERR"
    check test -z "$(cat "$LOG")"
done

# 20. aarch64 Fedora/openSUSE/Arch fail closed with Flatpak guidance and no actions.
for name in fedora opensuse arch; do
    case "$name" in
        fedora) os_file="$OS_FEDORA" ;;
        opensuse) os_file="$OS_OPENSUSE" ;;
        arch) os_file="$OS_ARCH" ;;
    esac
    : > "$LOG"
    ERR="$TMP/$name-aarch64.err"
    expect_fail=0
    if env FAKE_ARCH=aarch64 PATH="$FAKES:$PATH" SNIPDRAFT_OS_RELEASE="$os_file" \
        FAKE_LOG="$LOG" FAKE_DEB="$DEB" FAKE_MANIFEST="$MANIFEST_GOOD" \
        sh "$INSTALL" --release v0.1.0 >/dev/null 2>"$ERR"; then
        expect_fail=1
    fi
    check test "$expect_fail" -eq 0
    check grep -q -- "--release v0.1.0 --fallback flatpak" "$ERR"
    check test -z "$(cat "$LOG")"
done

# 21. Manifest suffix matching is literal, not a regular expression.
MANIFEST_LITERAL="$TMP/SHA256SUMS.literal"
printf '%s  ./snipdraft_0.1.0-1_amd64Xdeb\n%s  ./snipdraft_0.1.0-1_amd64.deb\n' \
    "$HASH" "$HASH" > "$MANIFEST_LITERAL"
: > "$LOG"
expect_ok=0
if run_install env FAKE_MANIFEST="$MANIFEST_LITERAL" sh "$INSTALL" --release v0.1.0 >/dev/null 2>&1; then
    expect_ok=1
fi
check test "$expect_ok" -eq 1
check grep -q "sudo apt-get install -y .*snipdraft_0.1.0-1_amd64.deb" "$LOG"
if grep -q "amd64Xdeb" "$LOG"; then check false; else check true; fi

# 22. Shell metacharacters in manifest package names are rejected before download.
MANIFEST_GLOB="$TMP/SHA256SUMS.glob"
printf '%s  ./snipdraft_*_amd64.deb\n' "$HASH" > "$MANIFEST_GLOB"
: > "$LOG"
ERR="$TMP/glob.err"
expect_fail=0
if run_install env FAKE_MANIFEST="$MANIFEST_GLOB" sh "$INSTALL" --release v0.1.0 >/dev/null 2>"$ERR"; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check grep -q "invalid package name" "$ERR"
if grep -q "apt-get" "$LOG"; then check false; else check true; fi

printf '%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]

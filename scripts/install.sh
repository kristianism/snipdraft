#!/bin/sh
# Snipdraft installer for Debian-family systems. Run as the desktop user, not root.
set -eu

SCRIPT_VERSION="0.1.0"
PROG=$(basename "$0")
OS_RELEASE_FILE="${SNIPDRAFT_OS_RELEASE:-/etc/os-release}"
BASE_URL="${SNIPDRAFT_BASE_URL:-https://github.com/kristianism/snipdraft/releases}"
SUDO_CMD="${SNIPDRAFT_SUDO:-sudo}"
RELEASE=""
DRY_RUN=0
UNINSTALL=0

usage() {
    cat <<EOF
Usage: $PROG [options]

Install the latest Snipdraft release on Debian, Ubuntu, or Linux Mint.
Options:
  --release <tag>   install a specific release tag instead of latest
  --dry-run         print the resolved plan without downloading or root
  --uninstall       remove the installed snipdraft package
  --version         print installer version
  --help            show this help
EOF
}

die() {
    printf '%s: %s\n' "$PROG" "$*" >&2
    exit 1
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --release)
            [ "$#" -ge 2 ] || die "--release requires a tag"
            RELEASE=$2
            shift 2
            ;;
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        --uninstall)
            UNINSTALL=1
            shift
            ;;
        --help|-h)
            usage
            exit 0
            ;;
        --version)
            printf 'snipdraft-installer %s\n' "$SCRIPT_VERSION"
            exit 0
            ;;
        *)
            die "unknown option: $1 (try --help)"
            ;;
    esac
done

[ "$(id -u)" -ne 0 ] || die "run as your desktop user, not root"
[ -r "$OS_RELEASE_FILE" ] || die "cannot read $OS_RELEASE_FILE"

os_value() {
    sed -n "s/^$1=//p" "$OS_RELEASE_FILE" | head -n 1 | tr -d '"'
}

DISTRO_ID=$(os_value ID)
DISTRO_LIKE=$(os_value ID_LIKE)
DISTRO_NAME=$(os_value PRETTY_NAME)
case "$DISTRO_ID $DISTRO_LIKE" in
    *debian*|*ubuntu*|*linuxmint*)
        PACKAGE_FAMILY=debian
        ;;
    *)
        die "unsupported distribution '${DISTRO_ID:-unknown}'; this installer supports Debian, Ubuntu, and Linux Mint. Flatpak fallback is not implemented in this release."
        ;;
esac

ARCH_RAW=$(uname -m)
case "$ARCH_RAW" in
    x86_64|amd64)
        ARCH=amd64
        ;;
    aarch64|arm64)
        ARCH=arm64
        ;;
    *)
        die "unsupported architecture: $ARCH_RAW"
        ;;
esac

if [ "$RELEASE" = "" ]; then
    RELEASE_URL="${BASE_URL}/latest/download"
    RELEASE_LABEL="latest"
else
    RELEASE_URL="${BASE_URL}/download/${RELEASE}"
    RELEASE_LABEL="$RELEASE"
fi

if [ "$DRY_RUN" -eq 1 ]; then
    if [ "$UNINSTALL" -eq 1 ]; then
        printf 'Would uninstall snipdraft using: %s apt-get remove -y snipdraft\n' "$SUDO_CMD"
    else
        printf 'Distribution: %s (%s, %s)\n' "${DISTRO_NAME:-$DISTRO_ID}" "$DISTRO_ID" "$ARCH"
        printf 'Release: %s\n' "$RELEASE_LABEL"
        printf 'Package: Debian .deb selected from %s/SHA256SUMS\n' "$RELEASE_URL"
        printf 'Command: %s apt-get install -y <verified .deb>\n' "$SUDO_CMD"
    fi
    exit 0
fi

command -v "$SUDO_CMD" >/dev/null 2>&1 || die "sudo is required to install packages"

if [ "$UNINSTALL" -eq 1 ]; then
    "$SUDO_CMD" apt-get remove -y snipdraft
    exit 0
fi

command -v curl >/dev/null 2>&1 || die "curl is required to download the release"
command -v sha256sum >/dev/null 2>&1 || die "sha256sum is required to verify the release"

TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-install.XXXXXX")
trap 'rm -rf "$TMP_DIR"' EXIT HUP INT TERM

curl -fsSL "${RELEASE_URL}/SHA256SUMS" -o "$TMP_DIR/SHA256SUMS" ||
    die "could not download SHA256SUMS for $RELEASE_LABEL"

PACKAGE_NAME=""
for name in $(awk -v suffix="_${ARCH}.deb" 'NF >= 2 && $2 ~ suffix "$" {
    name = $2
    sub(/^\*/, "", name)
    sub(/^\.\//, "", name)
    print name
}' "$TMP_DIR/SHA256SUMS"); do
    [ -z "$PACKAGE_NAME" ] || die "multiple .deb packages matched architecture $ARCH"
    PACKAGE_NAME=$name
done
[ -n "$PACKAGE_NAME" ] || die "no .deb package for architecture $ARCH in SHA256SUMS"

EXPECTED_SHA=$(awk -v wanted="$PACKAGE_NAME" 'NF >= 2 {
    name = $2
    sub(/^\*/, "", name)
    sub(/^\.\//, "", name)
    if (name == wanted) print $1
}' "$TMP_DIR/SHA256SUMS")
[ -n "$EXPECTED_SHA" ] || die "checksum for $PACKAGE_NAME is missing"

curl -fsSL "${RELEASE_URL}/${PACKAGE_NAME}" -o "$TMP_DIR/$PACKAGE_NAME" ||
    die "could not download $PACKAGE_NAME"

ACTUAL_SHA=$(sha256sum "$TMP_DIR/$PACKAGE_NAME" | awk '{print $1}')
[ "$ACTUAL_SHA" = "$EXPECTED_SHA" ] ||
    die "checksum mismatch for $PACKAGE_NAME"

"$SUDO_CMD" apt-get install -y "$TMP_DIR/$PACKAGE_NAME"

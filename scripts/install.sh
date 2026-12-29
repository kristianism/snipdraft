#!/bin/sh
# Snipdraft installer for supported Linux distributions. Run as the desktop user, not root.
set -eu

SCRIPT_VERSION="0.1.1"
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

Install the latest Snipdraft release on Debian, Ubuntu, or Linux Mint (amd64
or arm64), Fedora 45 or openSUSE Leap 16.0 (x86_64 RPM), or Arch/Manjaro
(x86_64). Other systems are not packaged; see the repository README for
building from source.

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

ARCH_RAW=$(uname -m)
case "$ARCH_RAW" in
    x86_64|amd64)
        ARCH=amd64
        RPM_ARCH=x86_64
        ;;
    aarch64|arm64)
        ARCH=arm64
        RPM_ARCH=aarch64
        ;;
    *)
        die "unsupported architecture: $ARCH_RAW"
        ;;
esac

DISTRO_ID=$(os_value ID)
DISTRO_LIKE=$(os_value ID_LIKE)
DISTRO_NAME=$(os_value PRETTY_NAME)
unsupported() {
    die "$1 Supported native packages: Debian 13+, Ubuntu 24.04+, Linux Mint 22+ (amd64, arm64); Fedora 45 and openSUSE Leap 16.0 (x86_64); Arch/Manjaro (x86_64)."
}

case "$DISTRO_ID $DISTRO_LIKE" in
    *debian*|*ubuntu*|*linuxmint*)
        PACKAGE_FAMILY=debian
        PACKAGE_SUFFIX="_${ARCH}.deb"
        ;;
    *rhel*|*centos*|*rocky*|*almalinux*|*ol*)
        unsupported "RHEL-family distributions (${DISTRO_ID:-unknown}) are not packaged."
        ;;
    *fedora*)
        if [ "$RPM_ARCH" = "aarch64" ]; then
            unsupported "Fedora ${ARCH} has no native RPM package."
        fi
        PACKAGE_FAMILY=dnf
        PACKAGE_SUFFIX="-fedora-${RPM_ARCH}.rpm"
        ;;
    *opensuse*|*suse*|*leap*|*tumbleweed*)
        if [ "$RPM_ARCH" = "aarch64" ]; then
            unsupported "openSUSE ${ARCH} has no native RPM package."
        fi
        PACKAGE_FAMILY=zypper
        PACKAGE_SUFFIX="-opensuse-${RPM_ARCH}.rpm"
        ;;
    *arch*|*manjaro*)
        if [ "$RPM_ARCH" = "aarch64" ]; then
            unsupported "Arch ${ARCH} is not packaged natively."
        fi
        PACKAGE_FAMILY=pacman
        PACKAGE_SUFFIX="-${RPM_ARCH}.pkg.tar.zst"
        ;;
    *)
        unsupported "unsupported distribution '${DISTRO_ID:-unknown}'."
        ;;
esac

install_package() {
    case "$PACKAGE_FAMILY" in
        debian) "$SUDO_CMD" apt-get install -y "$1" ;;
        dnf) "$SUDO_CMD" dnf install -y "$1" ;;
        zypper) "$SUDO_CMD" zypper --non-interactive install "$1" ;;
        pacman) "$SUDO_CMD" pacman -U --noconfirm "$1" ;;
    esac
}

remove_package() {
    case "$PACKAGE_FAMILY" in
        debian) "$SUDO_CMD" apt-get remove -y snipdraft ;;
        dnf) "$SUDO_CMD" dnf remove -y snipdraft ;;
        zypper) "$SUDO_CMD" zypper --non-interactive remove snipdraft ;;
        pacman) "$SUDO_CMD" pacman -R --noconfirm snipdraft ;;
    esac
}

remove_plan() {
    case "$PACKAGE_FAMILY" in
        debian) printf '%s apt-get remove -y snipdraft\n' "$SUDO_CMD" ;;
        dnf) printf '%s dnf remove -y snipdraft\n' "$SUDO_CMD" ;;
        zypper) printf '%s zypper --non-interactive remove snipdraft\n' "$SUDO_CMD" ;;
        pacman) printf '%s pacman -R --noconfirm snipdraft\n' "$SUDO_CMD" ;;
    esac
}

if [ "$RELEASE" = "" ]; then
    RELEASE_URL="${BASE_URL}/latest/download"
    RELEASE_LABEL="latest"
else
    RELEASE_URL="${BASE_URL}/download/${RELEASE}"
    RELEASE_LABEL="$RELEASE"
fi

if [ "$DRY_RUN" -eq 1 ]; then
    if [ "$UNINSTALL" -eq 1 ]; then
        printf 'Would uninstall snipdraft using: '
        remove_plan
    else
        printf 'Distribution: %s (%s, %s)\n' "${DISTRO_NAME:-$DISTRO_ID}" "$DISTRO_ID" "$ARCH"
        printf 'Release: %s\n' "$RELEASE_LABEL"
        case "$PACKAGE_FAMILY" in
            debian)
                printf 'Package: Debian .deb selected from %s/SHA256SUMS\n' "$RELEASE_URL"
                printf 'Command: %s apt-get install -y <verified .deb>\n' "$SUDO_CMD"
                ;;
            dnf)
                printf 'Package: Fedora RPM selected from %s/SHA256SUMS\n' "$RELEASE_URL"
                printf 'Command: %s dnf install -y <verified .rpm>\n' "$SUDO_CMD"
                ;;
            zypper)
                printf 'Package: openSUSE RPM selected from %s/SHA256SUMS\n' "$RELEASE_URL"
                printf 'Command: %s zypper --non-interactive install <verified .rpm>\n' "$SUDO_CMD"
                ;;
            pacman)
                printf 'Package: Arch package selected from %s/SHA256SUMS\n' "$RELEASE_URL"
                printf 'Command: %s pacman -U --noconfirm <verified .pkg.tar.zst>\n' "$SUDO_CMD"
                ;;
        esac
    fi
    exit 0
fi

command -v "$SUDO_CMD" >/dev/null 2>&1 || die "sudo is required to install packages"

if [ "$UNINSTALL" -eq 1 ]; then
    remove_package
    exit 0
fi

command -v curl >/dev/null 2>&1 || die "curl is required to download the release"
command -v sha256sum >/dev/null 2>&1 || die "sha256sum is required to verify the release"

TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-install.XXXXXX")
trap 'rm -rf "$TMP_DIR"' EXIT HUP INT TERM

curl -fsSL --connect-timeout 15 --max-time 180 "${RELEASE_URL}/SHA256SUMS" -o "$TMP_DIR/SHA256SUMS" ||
    die "could not download SHA256SUMS for $RELEASE_LABEL"

PACKAGE_NAME=""
awk -v suffix="$PACKAGE_SUFFIX" 'NF >= 2 {
    name = $2
    sub(/^\*/, "", name)
    sub(/^\.\//, "", name)
    if (length(name) >= length(suffix) && substr(name, length(name) - length(suffix) + 1) == suffix) {
        print name
    }
}' "$TMP_DIR/SHA256SUMS" > "$TMP_DIR/package-names"
while IFS= read -r name; do
    case "$name" in
        ""|*/*|*..*|.*|*[!A-Za-z0-9._+-]*) die "invalid package name in SHA256SUMS: $name" ;;
    esac
    [ -z "$PACKAGE_NAME" ] || die "multiple packages matched $PACKAGE_SUFFIX"
    PACKAGE_NAME=$name
done < "$TMP_DIR/package-names"
[ -n "$PACKAGE_NAME" ] || die "no package for $PACKAGE_SUFFIX in SHA256SUMS"

EXPECTED_SHA=$(awk -v wanted="$PACKAGE_NAME" 'NF >= 2 {
    name = $2
    sub(/^\*/, "", name)
    sub(/^\.\//, "", name)
    if (name == wanted) print $1
}' "$TMP_DIR/SHA256SUMS")
[ -n "$EXPECTED_SHA" ] || die "checksum for $PACKAGE_NAME is missing"

curl -fsSL --connect-timeout 15 --max-time 180 "${RELEASE_URL}/${PACKAGE_NAME}" -o "$TMP_DIR/$PACKAGE_NAME" ||
    die "could not download $PACKAGE_NAME"

ACTUAL_SHA=$(sha256sum "$TMP_DIR/$PACKAGE_NAME" | awk '{print $1}')
[ "$ACTUAL_SHA" = "$EXPECTED_SHA" ] ||
    die "checksum mismatch for $PACKAGE_NAME"

install_package "$TMP_DIR/$PACKAGE_NAME"

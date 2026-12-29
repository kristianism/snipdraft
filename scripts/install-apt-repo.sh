#!/bin/sh
# Opt-in setup helper for the signed Snipdraft APT repository.
#
# Run as the normal desktop user; the helper uses sudo only for system changes.
# It installs the archive keyring under /etc/apt/keyrings, writes a signed-by
# source under /etc/apt/sources.list.d, then runs apt-get update and installs
# snipdraft. Re-run with --remove to delete the repository configuration.
set -eu

SCRIPT_VERSION="0.1.1"
PROG=$(basename "$0")
OS_RELEASE_FILE="${SNIPDRAFT_OS_RELEASE:-/etc/os-release}"
APT_ROOT="${SNIPDRAFT_APT_ROOT:-}"
BASE_URL="${SNIPDRAFT_APT_BASE_URL:-https://kristianism.github.io/snipdraft/apt}"
SUDO_CMD="${SNIPDRAFT_SUDO:-sudo}"
LOCAL_BIN="${SNIPDRAFT_LOCAL_BIN:-/usr/local/bin/snipdraft}"
DRY_RUN=0
REMOVE=0

usage() {
    cat <<EOF
Usage: $PROG [options]

Configure the signed Snipdraft APT repository on Debian 13+, Ubuntu 24.04+,
or Linux Mint 22+ (amd64/arm64) so new releases arrive through apt:

  sudo apt update && sudo apt upgrade   (or Linux Mint Update Manager)

Options:
  --dry-run   print the resolved plan without downloading or changing files
  --remove    remove the Snipdraft APT keyring and sources list, then apt update
  --version   print helper version
  --help      show this help
EOF
}

die() {
    printf '%s: %s\n' "$PROG" "$*" >&2
    exit 1
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        --remove)
            REMOVE=1
            shift
            ;;
        --help|-h)
            usage
            exit 0
            ;;
        --version)
            printf 'snipdraft-apt-repo %s\n' "$SCRIPT_VERSION"
            exit 0
            ;;
        *)
            die "unknown option: $1 (try --help)"
            ;;
    esac
done

[ "$(id -u)" -ne 0 ] || die "run as your normal user, not root; this helper uses sudo for system changes"

KEYRING_PATH="/etc/apt/keyrings/snipdraft.gpg"
SOURCES_PATH="/etc/apt/sources.list.d/snipdraft.list"
KEYRING_FILE="${APT_ROOT}${KEYRING_PATH}"
SOURCES_FILE="${APT_ROOT}${SOURCES_PATH}"

warn_local_install() {
    if [ -e "$LOCAL_BIN" ]; then
        printf '%s: warning: %s exists and will shadow /usr/bin/snipdraft because /usr/local/bin comes before /usr/bin in PATH.\n' "$PROG" "$LOCAL_BIN" >&2
        printf '%s: remove the source install before using the APT package, for example:\n' "$PROG" >&2
        printf '%s:   cd /path/to/snipdraft && make uninstall\n' "$PROG" >&2
        printf '%s:   or: sudo rm -f %s\n' "$PROG" "$LOCAL_BIN" >&2
        printf '%s: then verify with: command -v snipdraft\n' "$PROG" >&2
    fi
}

if [ "$REMOVE" -eq 1 ]; then
    if [ "$DRY_RUN" -eq 1 ]; then
        printf 'Would remove %s\n' "$SOURCES_PATH"
        printf 'Would remove %s\n' "$KEYRING_PATH"
        printf 'Command: %s apt-get update\n' "$SUDO_CMD"
        exit 0
    fi
    command -v "$SUDO_CMD" >/dev/null 2>&1 || die "$SUDO_CMD is required to remove the APT repository configuration"
    REMOVED=0
    if [ -e "$SOURCES_FILE" ] || [ -L "$SOURCES_FILE" ]; then
        "$SUDO_CMD" rm -f "$SOURCES_FILE"
        REMOVED=1
    fi
    if [ -e "$KEYRING_FILE" ] || [ -L "$KEYRING_FILE" ]; then
        "$SUDO_CMD" rm -f "$KEYRING_FILE"
        REMOVED=1
    fi
    if [ "$REMOVED" -eq 1 ]; then
        if ! "$SUDO_CMD" apt-get update; then
            printf '%s: warning: apt-get update failed after removing the Snipdraft APT source\n' "$PROG" >&2
        fi
        printf 'Snipdraft APT repository configuration removed. The package stays installed; remove it with: sudo apt-get remove snipdraft\n'
    else
        printf 'Snipdraft APT repository is not configured; nothing to remove.\n'
    fi
    exit 0
fi

[ -r "$OS_RELEASE_FILE" ] || die "cannot read $OS_RELEASE_FILE"

os_value() {
    sed -n "s/^$1=//p" "$OS_RELEASE_FILE" | head -n 1 | tr -d '"'
}

DISTRO_ID=$(os_value ID)
DISTRO_NAME=$(os_value PRETTY_NAME)
VERSION_ID=$(os_value VERSION_ID)
case "$VERSION_ID" in
    ""|*[!0-9.]*) VERSION_ID="" ;;
esac
VERSION_MAJOR=${VERSION_ID%%.*}
case "$VERSION_ID" in
    *.*) VERSION_MINOR=${VERSION_ID#*.}; VERSION_MINOR=${VERSION_MINOR%%.*} ;;
    *) VERSION_MINOR=0 ;;
esac
VERSION_MAJOR=$(printf '%s' "${VERSION_MAJOR:-0}" | sed 's/^0*//')
VERSION_MINOR=$(printf '%s' "${VERSION_MINOR:-0}" | sed 's/^0*//')
[ -n "$VERSION_MAJOR" ] || VERSION_MAJOR=0
[ -n "$VERSION_MINOR" ] || VERSION_MINOR=0

REPO_SUPPORTED=0
case "$DISTRO_ID" in
    debian)
        if [ "$VERSION_MAJOR" -ge 13 ]; then REPO_SUPPORTED=1; fi
        ;;
    ubuntu)
        if [ "$VERSION_MAJOR" -gt 24 ] || { [ "$VERSION_MAJOR" -eq 24 ] && [ "$VERSION_MINOR" -ge 4 ]; }; then
            REPO_SUPPORTED=1
        fi
        ;;
    linuxmint)
        if [ "$VERSION_MAJOR" -ge 22 ]; then REPO_SUPPORTED=1; fi
        ;;
esac

if [ "$REPO_SUPPORTED" -ne 1 ]; then
    die "unsupported distribution '${DISTRO_ID:-unknown} ${VERSION_ID:-}' (${DISTRO_NAME:-unknown}) for the Snipdraft APT repository; supported: Debian 13+, Ubuntu 24.04+, Linux Mint 22+. On older or non-Debian systems use: sh install.sh --fallback flatpak"
fi

ARCH_RAW=$(uname -m)
case "$ARCH_RAW" in
    x86_64|amd64) ARCH=amd64 ;;
    aarch64|arm64) ARCH=arm64 ;;
    *) die "unsupported architecture '$ARCH_RAW' for the Snipdraft APT repository; use: sh install.sh --fallback flatpak" ;;
esac

case "$BASE_URL" in
    https://*|http://*) ;;
    *) die "invalid repository URL: $BASE_URL" ;;
esac
case "$BASE_URL" in
    *" "*|*"	"*) die "invalid repository URL: $BASE_URL" ;;
esac

warn_local_install

if [ "$DRY_RUN" -eq 1 ]; then
    printf 'Distribution: %s (%s %s, %s)\n' "${DISTRO_NAME:-$DISTRO_ID}" "$DISTRO_ID" "$VERSION_ID" "$ARCH"
    printf 'Repository: %s stable main\n' "$BASE_URL"
    printf 'Keyring: %s\n' "$KEYRING_PATH"
    printf 'Sources: %s\n' "$SOURCES_PATH"
    printf 'Commands: %s apt-get update; %s apt-get install -y snipdraft\n' "$SUDO_CMD" "$SUDO_CMD"
    exit 0
fi

command -v curl >/dev/null 2>&1 || die "curl is required to download the archive keyring"
command -v "$SUDO_CMD" >/dev/null 2>&1 || die "$SUDO_CMD is required for system changes"

TMP_DIR=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-apt-repo.XXXXXX")
trap 'rm -rf "$TMP_DIR"' EXIT HUP INT TERM

curl -fsSL --connect-timeout 15 --max-time 180 "${BASE_URL}/snipdraft-archive-keyring.gpg" -o "$TMP_DIR/keyring.gpg" ||
    die "could not download the Snipdraft archive keyring from ${BASE_URL}"
[ -s "$TMP_DIR/keyring.gpg" ] || die "downloaded archive keyring is empty"
if command -v gpg >/dev/null 2>&1; then
    mkdir -p "$TMP_DIR/gnupg"
    chmod 700 "$TMP_DIR/gnupg"
    GNUPGHOME="$TMP_DIR/gnupg" gpg --batch --show-keys --with-colons "$TMP_DIR/keyring.gpg" >/dev/null 2>&1 ||
        die "downloaded archive keyring is not a valid OpenPGP keyring"
fi

"$SUDO_CMD" install -d -m 755 "${APT_ROOT}/etc/apt/keyrings"
"$SUDO_CMD" install -m 644 "$TMP_DIR/keyring.gpg" "$KEYRING_FILE"

printf 'deb [signed-by=%s] %s stable main\n' "$KEYRING_PATH" "$BASE_URL" > "$TMP_DIR/snipdraft.list"
if [ -f "$SOURCES_FILE" ] && cmp -s "$TMP_DIR/snipdraft.list" "$SOURCES_FILE"; then
    printf 'APT source already configured: %s\n' "$SOURCES_PATH"
else
    "$SUDO_CMD" install -d -m 755 "${APT_ROOT}/etc/apt/sources.list.d"
    "$SUDO_CMD" install -m 644 "$TMP_DIR/snipdraft.list" "$SOURCES_FILE"
fi

"$SUDO_CMD" apt-get update
"$SUDO_CMD" apt-get install -y snipdraft

printf 'Snipdraft APT repository configured at %s. Future releases arrive with: sudo apt update && sudo apt upgrade\n' "$SOURCES_PATH"

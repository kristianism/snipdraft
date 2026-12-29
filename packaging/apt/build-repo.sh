#!/bin/sh
# Build a signed Debian/Ubuntu APT repository from Snipdraft .deb artifacts.
#
# The output directory is replaced atomically only when it is empty or is an
# existing Snipdraft APT repository (marked with .snipdraft-apt-repo). Signing
# uses GnuPG in the caller's GNUPGHOME; the exported public keyring is written
# to <output>/snipdraft-archive-keyring.gpg.
set -eu

PROG=$(basename "$0")
INPUT=""
OUTPUT=""
SUITE="stable"
COMPONENT="main"
KEY_ID=""
PASSPHRASE_FILE=""
REQUIRED_ARCHES=""
ORIGIN="Snipdraft"
LABEL="Snipdraft"
DESCRIPTION="Snipdraft native packages"

usage() {
    cat <<EOF
Usage: $PROG --input <dir> --output <dir> [options]

Options:
  --input <dir>             Directory containing snipdraft_*.deb artifacts
  --output <dir>            Repository root to create or replace
  --suite <name>            Distribution suite (default: stable)
  --component <name>        Repository component (default: main)
  --architectures <list>    Comma-separated required architectures (e.g. amd64,arm64)
  --key <key-id>            Signing key fingerprint or ID (default: GnuPG default key)
  --passphrase-file <file>  Passphrase file for a protected signing key
  --help                    Show this help
EOF
}

die() {
    printf '%s: %s\n' "$PROG" "$*" >&2
    exit 1
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --input)
            [ "$#" -ge 2 ] || die "--input requires a directory"
            INPUT=$2
            shift 2
            ;;
        --output)
            [ "$#" -ge 2 ] || die "--output requires a directory"
            OUTPUT=$2
            shift 2
            ;;
        --suite)
            [ "$#" -ge 2 ] || die "--suite requires a value"
            SUITE=$2
            shift 2
            ;;
        --component)
            [ "$#" -ge 2 ] || die "--component requires a value"
            COMPONENT=$2
            shift 2
            ;;
        --architectures)
            [ "$#" -ge 2 ] || die "--architectures requires a comma-separated list"
            REQUIRED_ARCHES=$2
            shift 2
            ;;
        --key)
            [ "$#" -ge 2 ] || die "--key requires a key ID"
            KEY_ID=$2
            shift 2
            ;;
        --passphrase-file)
            [ "$#" -ge 2 ] || die "--passphrase-file requires a file"
            PASSPHRASE_FILE=$2
            shift 2
            ;;
        --help|-h)
            usage
            exit 0
            ;;
        *)
            die "unknown option: $1 (try --help)"
            ;;
    esac
done

[ -n "$INPUT" ] || die "--input is required"
[ -d "$INPUT" ] || die "input directory not found: $INPUT"
[ -n "$OUTPUT" ] || die "--output is required"
case "$SUITE" in
    ""|*[!a-z0-9]*) die "invalid suite name: $SUITE" ;;
esac
case "$COMPONENT" in
    ""|*[!a-z0-9]*) die "invalid component name: $COMPONENT" ;;
esac
if [ -n "$PASSPHRASE_FILE" ] && [ ! -r "$PASSPHRASE_FILE" ]; then
    die "passphrase file is not readable: $PASSPHRASE_FILE"
fi

for tool in dpkg-deb dpkg-scanpackages apt-ftparchive gpg gpgv gzip; do
    command -v "$tool" >/dev/null 2>&1 || die "required tool not found: $tool"
done

OUTPUT=${OUTPUT%/}
case "$OUTPUT" in
    ""|/|.) die "refusing unsafe output directory: $OUTPUT" ;;
esac
case "$OUTPUT" in
    *" "*|*"	"*) die "output directory must not contain whitespace: $OUTPUT" ;;
esac
case "$OUTPUT" in
    /*) ;;
    *) OUTPUT="$PWD/$OUTPUT" ;;
esac

if [ -e "$OUTPUT" ]; then
    [ -d "$OUTPUT" ] || die "output path is not a directory: $OUTPUT"
    if [ -n "$(ls -A "$OUTPUT")" ] && [ ! -f "$OUTPUT/.snipdraft-apt-repo" ]; then
        die "refusing to replace non-empty directory that is not a Snipdraft APT repository: $OUTPUT"
    fi
fi

OUT_PARENT=$(dirname "$OUTPUT")
mkdir -p "$OUT_PARENT"
BUILD="${OUTPUT}.tmp.$$"
rm -rf "$BUILD"
mkdir -p "$BUILD"
cleanup() {
    rm -rf "$BUILD"
}
trap cleanup EXIT HUP INT TERM

mkdir -p "$BUILD/pool/$COMPONENT/s/snipdraft"
DISCOVERED=""
COUNT=0

for f in "$INPUT"/snipdraft_*.deb; do
    [ -e "$f" ] || continue
    name=$(basename "$f")
    case "$name" in
        *..*|*/*) die "invalid package filename: $name" ;;
        snipdraft_*_*.deb) ;;
        *) die "invalid package filename: $name" ;;
    esac
    rest=${name#snipdraft_}
    rest=${rest%.deb}
    arch=${rest##*_}
    version=${rest%_*}
    case "$arch" in
        amd64|arm64) ;;
        *) die "unsupported architecture '$arch' in package: $name" ;;
    esac
    case "$version" in
        ""|*[!0-9A-Za-z.+~-]*) die "invalid package version in filename: $name" ;;
    esac
    control=$(dpkg-deb -f "$f" Package Architecture Version 2>/dev/null) ||
        die "not a readable Debian package: $name"
    pkg_package=$(printf '%s\n' "$control" | sed -n '1s/^Package: //p')
    pkg_arch=$(printf '%s\n' "$control" | sed -n '2s/^Architecture: //p')
    pkg_version=$(printf '%s\n' "$control" | sed -n '3s/^Version: //p')
    [ "$pkg_package" = "snipdraft" ] || die "unexpected package name in $name: $pkg_package"
    [ "$pkg_arch" = "$arch" ] || die "package Architecture ($pkg_arch) does not match filename ($arch): $name"
    [ "$pkg_version" = "$version" ] || die "package Version ($pkg_version) does not match filename ($version): $name"
    cp "$f" "$BUILD/pool/$COMPONENT/s/snipdraft/$name"
    COUNT=$((COUNT + 1))
    case " $DISCOVERED " in
        *" $arch "*) ;;
        *) DISCOVERED="$DISCOVERED $arch" ;;
    esac
done

[ "$COUNT" -gt 0 ] || die "no snipdraft .deb packages found in $INPUT"

ARCH_LIST=""
if [ -n "$REQUIRED_ARCHES" ]; then
    old_ifs=$IFS
    IFS=,
    for arch in $REQUIRED_ARCHES; do
        case "$arch" in
            amd64|arm64) ;;
            *) die "unsupported required architecture: $arch" ;;
        esac
        case " $DISCOVERED " in
            *" $arch "*) ;;
            *) die "missing required architecture artifact: $arch" ;;
        esac
        if [ -z "$ARCH_LIST" ]; then
            ARCH_LIST=$arch
        else
            ARCH_LIST="$ARCH_LIST $arch"
        fi
    done
    IFS=$old_ifs
else
    for arch in amd64 arm64; do
        case " $DISCOVERED " in
            *" $arch "*)
                if [ -z "$ARCH_LIST" ]; then
                    ARCH_LIST=$arch
                else
                    ARCH_LIST="$ARCH_LIST $arch"
                fi
                ;;
        esac
    done
fi

cd "$BUILD"
for arch in $ARCH_LIST; do
    dir="$BUILD/dists/$SUITE/$COMPONENT/binary-$arch"
    mkdir -p "$dir"
    dpkg-scanpackages --multiversion -a "$arch" "pool" /dev/null > "$dir/Packages"
    [ -s "$dir/Packages" ] || die "generated Packages file is empty for architecture $arch"
    gzip -9 -n -c "$dir/Packages" > "$dir/Packages.gz"
done

RELEASE_TMP="$BUILD/Release.tmp"
apt-ftparchive \
    -o "APT::FTPArchive::Release::Origin=$ORIGIN" \
    -o "APT::FTPArchive::Release::Label=$LABEL" \
    -o "APT::FTPArchive::Release::Suite=$SUITE" \
    -o "APT::FTPArchive::Release::Codename=$SUITE" \
    -o "APT::FTPArchive::Release::Architectures=$ARCH_LIST" \
    -o "APT::FTPArchive::Release::Components=$COMPONENT" \
    -o "APT::FTPArchive::Release::Description=$DESCRIPTION" \
    release "dists/$SUITE" > "$RELEASE_TMP"
mv "$RELEASE_TMP" "$BUILD/dists/$SUITE/Release"

sign_gpg() {
    if [ -n "$KEY_ID" ]; then
        if [ -n "$PASSPHRASE_FILE" ]; then
            gpg --batch --yes --pinentry-mode loopback --passphrase-file "$PASSPHRASE_FILE" --local-user "$KEY_ID" "$@"
        else
            gpg --batch --yes --local-user "$KEY_ID" "$@"
        fi
    else
        if [ -n "$PASSPHRASE_FILE" ]; then
            gpg --batch --yes --pinentry-mode loopback --passphrase-file "$PASSPHRASE_FILE" "$@"
        else
            gpg --batch --yes "$@"
        fi
    fi
}

sign_gpg --clearsign -o "$BUILD/dists/$SUITE/InRelease" "$BUILD/dists/$SUITE/Release"
sign_gpg --detach-sign --armor -o "$BUILD/dists/$SUITE/Release.gpg" "$BUILD/dists/$SUITE/Release"

if [ -n "$KEY_ID" ]; then
    gpg --batch --yes --export "$KEY_ID" > "$BUILD/snipdraft-archive-keyring.gpg"
else
    gpg --batch --yes --export > "$BUILD/snipdraft-archive-keyring.gpg"
fi
[ -s "$BUILD/snipdraft-archive-keyring.gpg" ] || die "failed to export the public keyring"
KEYRING="$BUILD/snipdraft-archive-keyring.gpg"
gpgv --keyring "$KEYRING" "$BUILD/dists/$SUITE/InRelease" >/dev/null 2>&1 ||
    die "gpgv could not verify InRelease with the exported keyring"
gpgv --keyring "$KEYRING" "$BUILD/dists/$SUITE/Release.gpg" "$BUILD/dists/$SUITE/Release" >/dev/null 2>&1 ||
    die "gpgv could not verify Release.gpg with the exported keyring"

printf 'Snipdraft APT repository\n' > "$BUILD/.snipdraft-apt-repo"
find "$BUILD" -type d -exec chmod 755 {} +
find "$BUILD" -type f -exec chmod 644 {} +

rm -rf "$OUTPUT"
mv "$BUILD" "$OUTPUT"
trap - EXIT HUP INT TERM

printf 'Built Snipdraft APT repository: suite=%s component=%s architectures=%s packages=%s output=%s\n' \
    "$SUITE" "$COMPONENT" "$ARCH_LIST" "$COUNT" "$OUTPUT"

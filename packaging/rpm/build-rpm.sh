#!/bin/sh
# Build an RPM inside a Fedora or openSUSE container. The host prepares the source tarball.
set -eu

: "${RPM_TARGET:?RPM_TARGET is required}"
if [ -z "${VERSION:-}" ]; then
    VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' /src/Cargo.toml | head -n 1)
fi

if command -v dnf >/dev/null 2>&1; then
    dnf install -y gcc cargo rust rpm-build pkgconf-pkg-config gtk4-devel cairo-devel desktop-file-utils appstream
elif command -v zypper >/dev/null 2>&1; then
    zypper --non-interactive --gpg-auto-import-keys refresh
    zypper --non-interactive install gcc cargo rust rpm-build pkgconf-pkg-config gtk4-devel cairo-devel desktop-file-utils AppStream
else
    echo "unsupported RPM build container: no dnf or zypper" >&2
    exit 1
fi

if command -v cargo-fmt >/dev/null 2>&1; then
    cargo fmt --all -- --check
else
    echo "cargo fmt unavailable in container; covered by the release checks job"
fi
if command -v cargo-clippy >/dev/null 2>&1; then
    cargo clippy --all-targets --all-features --locked -- -D warnings
else
    echo "cargo clippy unavailable in container; covered by the release checks job"
fi
cargo test --all-features --locked
cargo doc --no-deps --locked
if command -v cargo-audit >/dev/null 2>&1; then
    cargo audit
else
    echo "cargo audit unavailable in container; covered by the release checks job"
fi

TOP="/src/target/rpm/${RPM_TARGET}/rpmbuild"
mkdir -p "$TOP/SOURCES" "$TOP/RPMS" "/src/dist/rpm/${RPM_TARGET}"
cp "/src/target/rpm/${RPM_TARGET}/snipdraft-${VERSION}.tar.gz" "$TOP/SOURCES/"
rpmbuild -bb \
    --define "_topdir $TOP" \
    --define "_sourcedir $TOP/SOURCES" \
    --define "snipdraft_version $VERSION" \
    /src/packaging/rpm/snipdraft.spec

ARCH=$(uname -m)
OUT="/src/dist/rpm/${RPM_TARGET}/snipdraft-${VERSION}-${RPM_TARGET}-${ARCH}.rpm"
FOUND=0
for rpm in "$TOP"/RPMS/*/snipdraft-${VERSION}-*.rpm; do
    [ -f "$rpm" ] || continue
    cp "$rpm" "$OUT"
    FOUND=1
done
[ "$FOUND" -eq 1 ] || {
    echo "main snipdraft RPM for ${RPM_TARGET}/${ARCH} was not produced" >&2
    exit 1
}

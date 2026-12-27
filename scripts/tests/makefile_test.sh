#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
TMP=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-makefile-test.XXXXXX")
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

REPO="$TMP/repo"
mkdir -p "$REPO/scripts"
cp Makefile "$REPO/"
cp -R assets packaging LICENSE "$REPO/"
cp scripts/refresh-cinnamon-menu.sh scripts/install-cinnamon-shortcut.py "$REPO/scripts/"

FAKES="$TMP/bin"
mkdir -p "$FAKES"
LOG="$TMP/commands.log"

cat > "$FAKES/cargo" <<'EOF'
#!/bin/sh
printf 'cargo %s\n' "$*" >> "$FAKE_LOG"
if [ "$1" = "--version" ]; then
    echo "cargo 1.100.0"
    exit 0
fi
if [ "$1" = "build" ]; then
    mkdir -p target/release
    printf '#!/bin/sh\nexit 0\n' > target/release/snipdraft
    chmod +x target/release/snipdraft
fi
exit 0
EOF
cat > "$FAKES/pkg-config" <<'EOF'
#!/bin/sh
exit 0
EOF
cat > "$FAKES/gsettings" <<'EOF'
#!/bin/sh
if [ "$1" = "list-schemas" ]; then
    echo org.cinnamon.desktop.keybindings
    exit 0
fi
if [ "$1" = "get" ] && [ "$3" = "custom-list" ]; then
    echo '@as []'
    exit 0
fi
if [ "$1" = "set" ]; then
    printf 'gsettings %s\n' "$*" >> "$FAKE_LOG"
    exit 0
fi
exit 1
EOF
cat > "$FAKES/sudo" <<'EOF'
#!/bin/sh
printf 'sudo %s\n' "$*" >> "$FAKE_LOG"
if [ "$1" = "-u" ]; then
    shift 3
fi
exec "$@"
EOF
chmod +x "$FAKES"/*

export PATH="$FAKES:$PATH" FAKE_LOG="$LOG"
cd "$REPO"

: > "$LOG"
make >/dev/null
test -x target/release/snipdraft
grep -q '^cargo build --release --locked$' "$LOG"

PREFIX="$TMP/prefix"
make install PREFIX="$PREFIX" >/dev/null
grep -q "^sudo make install-files PREFIX=$PREFIX\$" "$LOG"
grep -q "gsettings set org.cinnamon.desktop.keybindings custom-list" "$LOG"
test -x "$PREFIX/bin/snipdraft"
test -f "$PREFIX/share/applications/io.github.kristianism.Snipdraft.desktop"
test -f "$PREFIX/share/metainfo/io.github.kristianism.Snipdraft.metainfo.xml"
test -f "$PREFIX/share/icons/hicolor/scalable/apps/io.github.kristianism.Snipdraft.svg"
test -f "$PREFIX/share/icons/hicolor/scalable/actions/snipdraft-color-symbolic.svg"
test -f "$PREFIX/share/icons/hicolor/scalable/actions/snipdraft-ellipse-symbolic.svg"
test -f "$PREFIX/share/doc/snipdraft/copyright"
test -f "$PREFIX/share/doc/snipdraft/LICENSE"

STAGE="$TMP/stage"
: > "$LOG"
make install DESTDIR="$STAGE" PREFIX=/usr >/dev/null
if grep -q '^sudo ' "$LOG"; then
    echo "staged install unexpectedly used sudo" >&2
    exit 1
fi
test -x "$STAGE/usr/bin/snipdraft"
test -f "$STAGE/usr/share/applications/io.github.kristianism.Snipdraft.desktop"

make uninstall DESTDIR="$STAGE" PREFIX=/usr >/dev/null
test ! -e "$STAGE/usr/bin/snipdraft"

cat > "$FAKES/id" <<'EOF'
#!/bin/sh
if [ "$1" = "-u" ]; then
    printf '0\n'
else
    /usr/bin/id "$@"
fi
EOF
chmod +x "$FAKES/id"
if SUDO_USER= make install PREFIX="$TMP/root-prefix" >"$TMP/root.log" 2>&1; then
    echo "root make install was not rejected" >&2
    exit 1
fi
grep -q "Run 'make install' as your normal user" "$TMP/root.log"

cat > "$FAKES/getent" <<'EOF'
#!/bin/sh
if [ "$1" = "passwd" ] && [ "$2" = "snipdrafttest" ]; then
    echo 'snipdrafttest:x:1000:1000::/tmp/snipdrafttest:/bin/sh'
    exit 0
fi
exec /usr/bin/getent "$@"
EOF
chmod +x "$FAKES/getent"

: > "$LOG"
SUDO_USER=snipdrafttest SUDO_UID=1000 make install PREFIX="$TMP/sudo-prefix" >"$TMP/sudo.log" 2>&1
test -x "$TMP/sudo-prefix/bin/snipdraft"
test -f "$TMP/sudo-prefix/share/applications/io.github.kristianism.Snipdraft.desktop"
grep -q '^sudo -u snipdrafttest -- env HOME=/tmp/snipdrafttest PATH=.* make build$' "$LOG"
grep -q '^sudo -u snipdrafttest -- env HOME=/tmp/snipdrafttest PATH=.*python3 scripts/install-cinnamon-shortcut.py' "$LOG"
if grep -q '^sudo make install-files' "$LOG"; then
    echo "sudo make install used a nested sudo install-files" >&2
    exit 1
fi

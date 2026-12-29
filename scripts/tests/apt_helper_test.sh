#!/bin/sh
# Deterministic tests for scripts/install-apt-repo.sh using PATH fakes.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
HELPER="$ROOT/scripts/install-apt-repo.sh"
TMP=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-apt-helper-test.XXXXXX")
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
FAKES="$TMP/bin"
mkdir -p "$FAKES"
LOG="$TMP/commands.log"
APT_ROOT="$TMP/aptroot"
KEYRING="$APT_ROOT/etc/apt/keyrings/snipdraft.gpg"
SOURCES="$APT_ROOT/etc/apt/sources.list.d/snipdraft.list"
FAKE_KEYRING="$TMP/keyring.gpg"
printf 'fixture keyring bytes\n' > "$FAKE_KEYRING"

OS_MINT27="$TMP/mint27-release"
OS_MINT22="$TMP/mint22-release"
OS_UBUNTU26="$TMP/ubuntu2604-release"
OS_UBUNTU24="$TMP/ubuntu2404-release"
OS_UBUNTU22="$TMP/ubuntu2204-release"
OS_DEBIAN13="$TMP/debian13-release"
OS_DEBIAN12="$TMP/debian12-release"
OS_FEDORA="$TMP/fedora-release"
printf 'ID=linuxmint\nID_LIKE="ubuntu debian"\nVERSION_ID="27"\nPRETTY_NAME="Linux Mint 27"\n' > "$OS_MINT27"
printf 'ID=linuxmint\nID_LIKE="ubuntu debian"\nVERSION_ID="22"\nPRETTY_NAME="Linux Mint 22"\n' > "$OS_MINT22"
printf 'ID=ubuntu\nVERSION_ID="26.04"\nPRETTY_NAME="Ubuntu 26.04 LTS"\n' > "$OS_UBUNTU26"
printf 'ID=ubuntu\nVERSION_ID="24.04"\nPRETTY_NAME="Ubuntu 24.04 LTS"\n' > "$OS_UBUNTU24"
printf 'ID=ubuntu\nVERSION_ID="22.04"\nPRETTY_NAME="Ubuntu 22.04 LTS"\n' > "$OS_UBUNTU22"
printf 'ID=debian\nVERSION_ID="13"\nPRETTY_NAME="Debian GNU/Linux 13"\n' > "$OS_DEBIAN13"
printf 'ID=debian\nVERSION_ID="12"\nPRETTY_NAME="Debian GNU/Linux 12"\n' > "$OS_DEBIAN12"
printf 'ID=fedora\nVERSION_ID="45"\nPRETTY_NAME="Fedora 45"\n' > "$OS_FEDORA"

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
if [ "$1" = "-m" ]; then
    printf '%s\n' "${FAKE_ARCH:-x86_64}"
else
    /usr/bin/uname "$@"
fi
EOF
cat > "$FAKES/sudo" <<'EOF'
#!/bin/sh
printf 'sudo %s\n' "$*" >> "$FAKE_LOG"
exec "$@"
EOF
cat > "$FAKES/apt-get" <<'EOF'
#!/bin/sh
printf 'apt-get %s\n' "$*" >> "$FAKE_LOG"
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
    */snipdraft-archive-keyring.gpg)
        cp "$FAKE_KEYRING" "$output"
        ;;
    *)
        exit 22
        ;;
esac
EOF
cat > "$FAKES/gpg" <<'EOF'
#!/bin/sh
printf 'gpg %s\n' "$*" >> "$FAKE_LOG"
exit 0
EOF
chmod +x "$FAKES"/*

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

run_helper() {
    PATH="$FAKES:$PATH" \
    FAKE_LOG="$LOG" \
    FAKE_KEYRING="$FAKE_KEYRING" \
    SNIPDRAFT_APT_ROOT="$APT_ROOT" \
    SNIPDRAFT_OS_RELEASE="${SNIPDRAFT_OS_RELEASE:-$OS_MINT27}" \
    SNIPDRAFT_LOCAL_BIN="${SNIPDRAFT_LOCAL_BIN:-$TMP/no-local-bin}" \
    "$@"
}

# 1. Version and help do not touch the system.
check test "$(sh "$HELPER" --version)" = "snipdraft-apt-repo 0.1.1"
check test -n "$(sh "$HELPER" --help)"

# 2. First install writes the keyring and signed-by source, then updates and installs.
: > "$LOG"
expect_ok=0
if run_helper sh "$HELPER" >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check test -f "$KEYRING"
check test "$(stat -c %a "$KEYRING")" = "644"
check test -f "$SOURCES"
check test "$(stat -c %a "$SOURCES")" = "644"
check grep -qx "deb \[signed-by=/etc/apt/keyrings/snipdraft.gpg\] https://kristianism.github.io/snipdraft/apt stable main" "$SOURCES"
if grep -q "trusted=yes" "$SOURCES"; then check false; else check true; fi
check grep -q "sudo install -d -m 755 $APT_ROOT/etc/apt/keyrings" "$LOG"
check grep -q "sudo install -m 644 .*keyring.gpg $KEYRING" "$LOG"
check grep -q "curl -fsSL --connect-timeout 15 --max-time 180 https://kristianism.github.io/snipdraft/apt/snipdraft-archive-keyring.gpg -o .*keyring.gpg" "$LOG"
check grep -q "^sudo apt-get update$" "$LOG"
check grep -q "^sudo apt-get install -y snipdraft$" "$LOG"
check test "$(grep -n "^sudo apt-get update$" "$LOG" | cut -d: -f1)" -lt "$(grep -n "^sudo apt-get install -y snipdraft$" "$LOG" | cut -d: -f1)"

# 3. Idempotent rerun keeps the same source line and succeeds.
SOURCES_BEFORE=$(cat "$SOURCES")
: > "$LOG"
expect_ok=0
if RUN_OUTPUT=$(run_helper sh "$HELPER" 2>&1); then expect_ok=1; fi
check test "$expect_ok" -eq 1
check test "$SOURCES_BEFORE" = "$(cat "$SOURCES")"
check printf '%s\n' "$RUN_OUTPUT" | grep -q "APT source already configured"

# 4. Existing /usr/local/bin/snipdraft warns about shadowing but proceeds.
LOCAL_BIN="$TMP/local-bin-snipdraft"
printf '#!/bin/sh\nexit 0\n' > "$LOCAL_BIN"
chmod +x "$LOCAL_BIN"
WARN="$TMP/shadow.err"
expect_ok=0
if SNIPDRAFT_LOCAL_BIN="$LOCAL_BIN" run_helper sh "$HELPER" --dry-run >/dev/null 2>"$WARN"; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check grep -q "will shadow /usr/bin/snipdraft" "$WARN"
check grep -q "make uninstall" "$WARN"
check grep -q "sudo rm -f $LOCAL_BIN" "$WARN"

# 5. Dry-run reports the plan and performs no actions or writes.
rm -rf "$APT_ROOT"
: > "$LOG"
DRY=$(run_helper sh "$HELPER" --dry-run)
check test -z "$(cat "$LOG")"
check test ! -e "$APT_ROOT"
check printf '%s\n' "$DRY" | grep -q "^Repository: https://kristianism.github.io/snipdraft/apt stable main$"
check printf '%s\n' "$DRY" | grep -q "^Keyring: /etc/apt/keyrings/snipdraft.gpg$"
check printf '%s\n' "$DRY" | grep -q "^Sources: /etc/apt/sources.list.d/snipdraft.list$"
check printf '%s\n' "$DRY" | grep -q "apt-get install -y snipdraft"

# 6. Supported distributions are accepted.
for os_file in "$OS_MINT27" "$OS_MINT22" "$OS_UBUNTU26" "$OS_UBUNTU24" "$OS_DEBIAN13"; do
    if SNIPDRAFT_OS_RELEASE="$os_file" run_helper sh "$HELPER" --dry-run >/dev/null 2>&1; then
        check true
    else
        check false
    fi
done

# 7. Unsupported distributions fail closed before downloading or writing.
for os_file in "$OS_UBUNTU22" "$OS_DEBIAN12" "$OS_FEDORA"; do
    rm -rf "$APT_ROOT"
    : > "$LOG"
    ERR="$TMP/unsupported.err"
    expect_fail=0
    if SNIPDRAFT_OS_RELEASE="$os_file" run_helper sh "$HELPER" >/dev/null 2>"$ERR"; then
        expect_fail=1
    fi
    check test "$expect_fail" -eq 0
    check grep -q "unsupported distribution" "$ERR"
    check test -z "$(cat "$LOG")"
    check test ! -e "$APT_ROOT"
done

# 8. Unsupported architecture fails closed.
: > "$LOG"
ERR="$TMP/arch.err"
expect_fail=0
if FAKE_ARCH=riscv64 run_helper sh "$HELPER" >/dev/null 2>"$ERR"; then expect_fail=1; fi
check test "$expect_fail" -eq 0
check grep -q "unsupported architecture" "$ERR"
check test -z "$(cat "$LOG")"

# 9. Root refusal prevents all actions.
: > "$LOG"
expect_fail=0
if FAKE_UID=0 run_helper sh "$HELPER" >/dev/null 2>&1; then expect_fail=1; fi
check test "$expect_fail" -eq 0
check test -z "$(cat "$LOG")"
check test ! -e "$APT_ROOT"

# 10. Missing sudo is rejected before downloading.
: > "$LOG"
expect_fail=0
if SNIPDRAFT_SUDO=nonexistent-sudo run_helper sh "$HELPER" >/dev/null 2>&1; then expect_fail=1; fi
check test "$expect_fail" -eq 0
check test -z "$(cat "$LOG")"
check test ! -e "$APT_ROOT"

# 11. Invalid keyring download aborts before writing system files.
BROKEN_FAKES="$TMP/broken-bin"
mkdir -p "$BROKEN_FAKES"
cp "$FAKES"/* "$BROKEN_FAKES/"
cat > "$BROKEN_FAKES/gpg" <<'EOF'
#!/bin/sh
exit 1
EOF
chmod +x "$BROKEN_FAKES/gpg"
: > "$LOG"
ERR="$TMP/keyring.err"
expect_fail=0
if PATH="$BROKEN_FAKES:$PATH" FAKE_LOG="$LOG" FAKE_KEYRING="$FAKE_KEYRING" \
    SNIPDRAFT_APT_ROOT="$APT_ROOT" SNIPDRAFT_OS_RELEASE="$OS_MINT27" \
    SNIPDRAFT_LOCAL_BIN="$TMP/no-local-bin" \
    sh "$HELPER" >/dev/null 2>"$ERR"; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check grep -q "not a valid OpenPGP keyring" "$ERR"
check test ! -e "$KEYRING"
check test ! -e "$SOURCES"

# 12. Remove deletes both files, runs apt update, and is idempotent.
expect_ok=0
if run_helper sh "$HELPER" >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
check test -f "$KEYRING"
: > "$LOG"
REMOVE_OUT=$(run_helper sh "$HELPER" --remove)
check test ! -e "$KEYRING"
check test ! -e "$SOURCES"
check test -n "$REMOVE_OUT"
check grep -q "apt-get update" "$LOG"
check printf '%s\n' "$REMOVE_OUT" | grep -q "sudo apt-get remove snipdraft"
check test -d "$APT_ROOT/etc/apt"

# 13. Repeating --remove is a successful no-op without sudo calls.
: > "$LOG"
expect_ok=0
if REMOVE_AGAIN=$(run_helper sh "$HELPER" --remove); then expect_ok=1; fi
check test "$expect_ok" -eq 1
check test -z "$(cat "$LOG")"
check printf '%s\n' "$REMOVE_AGAIN" | grep -q "not configured; nothing to remove"

# 14. Dry-run removal leaves files in place.
expect_ok=0
if run_helper sh "$HELPER" >/dev/null 2>&1; then expect_ok=1; fi
check test "$expect_ok" -eq 1
: > "$LOG"
DRY_REMOVE=$(run_helper sh "$HELPER" --remove --dry-run)
check test -f "$KEYRING"
check test -f "$SOURCES"
check test -z "$(cat "$LOG")"
check printf '%s\n' "$DRY_REMOVE" | grep -q "Would remove /etc/apt/sources.list.d/snipdraft.list"

# 15. Invalid repository URL is rejected.
: > "$LOG"
expect_fail=0
if SNIPDRAFT_APT_BASE_URL="file:///tmp/repo" run_helper sh "$HELPER" --dry-run >/dev/null 2>&1; then
    expect_fail=1
fi
check test "$expect_fail" -eq 0
check test -z "$(cat "$LOG")"

printf '%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]

#!/bin/sh
# Title-bar pointer behaviour regression test under an EWMH window manager.
#
# Starts the app under Openbox on an Xvfb display and checks:
#   - a plain click on the title bar does not move the window
#   - a click with 2 px of pointer jitter does not move the window
#   - a deliberate drag moves the window by roughly the pointer travel
#   - a double-click maximizes and restores the window
#
# Requirements: Xvfb, xauth, openbox, xdotool, and a built target/debug/snipdraft
# (or SNIPDRAFT_BIN). When DISPLAY is unset the script wraps itself in xvfb-run.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)

if [ -z "${DISPLAY:-}" ]; then
  command -v xvfb-run >/dev/null 2>&1 || {
    echo "titlebar-test: DISPLAY is unset and xvfb-run is not installed" >&2
    exit 1
  }
  exec xvfb-run -a -s "-screen 0 1440x900x24" sh "$0" "$@"
fi

for tool in openbox xdotool; do
  command -v "$tool" >/dev/null 2>&1 || {
    echo "titlebar-test: missing required tool: $tool" >&2
    exit 1
  }
done
BIN=${SNIPDRAFT_BIN:-$ROOT/target/debug/snipdraft}
[ -x "$BIN" ] || {
  echo "titlebar-test: $BIN is not executable; run cargo build first" >&2
  exit 1
}

TMP=$(mktemp -d "${TMPDIR:-/tmp}/snipdraft-titlebar-test.XXXXXX")
APP_PID=""
WM_PID=""
cleanup() {
  [ -n "$APP_PID" ] && kill "$APP_PID" 2>/dev/null || true
  [ -n "$WM_PID" ] && kill "$WM_PID" 2>/dev/null || true
  wait 2>/dev/null || true
  rm -rf "$TMP"
}
trap cleanup EXIT HUP INT TERM

export HOME="$TMP/home"
mkdir -p "$HOME/Pictures" "$HOME/.config"
export XDG_RUNTIME_DIR="$TMP/runtime"
export GTK_A11Y=none
mkdir -p "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"

openbox --sm-disable >"$TMP/openbox.log" 2>&1 &
WM_PID=$!
sleep 0.8

(cd "$ROOT" && "$BIN" >"$TMP/app.log" 2>&1) &
APP_PID=$!

WID=""
i=0
while [ "$i" -lt 60 ]; do
  WID=$(xdotool search --onlyvisible --name '^Snipdraft$' 2>/dev/null | head -n 1 || true)
  [ -n "$WID" ] && break
  sleep 0.1
  i=$((i + 1))
done
[ -n "$WID" ] || {
  echo "titlebar-test: Snipdraft window did not appear" >&2
  cat "$TMP/app.log" >&2 || true
  exit 1
}
sleep 1

geom() {
  eval "$(xdotool getwindowgeometry --shell "$WID")"
}

fail() {
  echo "titlebar-test: FAIL: $*" >&2
  cat "$TMP/app.log" >&2 || true
  exit 1
}

geom
X0=$X
Y0=$Y
[ "$WIDTH" -eq 600 ] && [ "$HEIGHT" -eq 330 ] || fail "unexpected idle window size ${WIDTH}x${HEIGHT}"

# 1. A plain click must not move the window.
xdotool mousemove $((X0 + 120)) $((Y0 + 20))
sleep 0.15
xdotool click 1
xdotool mousemove 20 880
sleep 1.0
geom
[ "$X" -eq "$X0" ] && [ "$Y" -eq "$Y0" ] || fail "plain title-bar click moved the window to $X,$Y ${WIDTH}x${HEIGHT} (was $X0,$Y0)"

# 2. A click with 2 px of hand jitter must not start a move grab either.
xdotool mousemove $((X0 + 120)) $((Y0 + 20))
sleep 0.15
xdotool mousedown 1
sleep 0.15
xdotool mousemove $((X0 + 122)) $((Y0 + 22))
sleep 0.15
xdotool mouseup 1
xdotool mousemove 20 880
sleep 0.5
geom
[ "$X" -eq "$X0" ] && [ "$Y" -eq "$Y0" ] || fail "2 px jitter click moved the window to $X,$Y ${WIDTH}x${HEIGHT} (was $X0,$Y0)"

# 3. A deliberate drag past the threshold moves the window.
xdotool mousemove $((X0 + 120)) $((Y0 + 20))
sleep 0.15
xdotool mousedown 1
sleep 0.15
i=1
while [ "$i" -le 8 ]; do
  xdotool mousemove $((X0 + 120 + 10 * i)) $((Y0 + 20 + 8 * i))
  sleep 0.05
  i=$((i + 1))
done
sleep 0.15
xdotool mouseup 1
xdotool mousemove 20 880
sleep 0.5
geom
DX=$((X - X0))
DY=$((Y - Y0))
[ "$DX" -ge 50 ] && [ "$DX" -le 120 ] || fail "drag moved x by $DX, expected roughly 80"
[ "$DY" -ge 30 ] && [ "$DY" -le 100 ] || fail "drag moved y by $DY, expected roughly 64"
X1=$X
Y1=$Y

# 4. Double-click toggles maximize.
xdotool mousemove $((X1 + 120)) $((Y1 + 20))
sleep 0.15
xdotool click --repeat 2 --delay 120 1
sleep 0.8
geom
[ "$WIDTH" -gt 1200 ] || fail "double-click did not maximize the window (width $WIDTH)"
xdotool mousemove $((X + 120)) $((Y + 20))
sleep 0.15
xdotool click --repeat 2 --delay 120 1
sleep 0.8
geom
[ "$WIDTH" -eq 600 ] && [ "$HEIGHT" -eq 330 ] || fail "second double-click did not restore the window (${WIDTH}x${HEIGHT})"

echo "titlebar-test: pass (click, jitter, drag +$DX+$DY, maximize toggle)"

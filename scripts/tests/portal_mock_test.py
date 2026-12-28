#!/usr/bin/env python3
"""End-to-end tests for Wayland full-desktop capture with mock D-Bus services.

Runs the real snipdraft binary in a private D-Bus session against a fake
Cinnamon compositor screenshot service and a fake XDG portal Screenshot
service. This exercises source selection, request options, URI validation,
cancellation, and temp/portal file cleanup without a Wayland compositor.
"""

from __future__ import annotations

import os
import pathlib
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zlib

ROOT = (
    pathlib.Path(__file__).resolve().parents[2]
    if len(pathlib.Path(__file__).resolve().parents) > 2
    else pathlib.Path.cwd()
)
DEFAULT_BIN = ROOT / "target" / "debug" / "snipdraft"
REQUEST_PREFIX = "/org/freedesktop/portal/desktop/request"


def make_png(width: int, height: int) -> bytes:
    row = b"\x00" + bytes([30, 60, 90]) * width
    raw = row * height

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(raw))
        + chunk(b"IEND", b"")
    )


def find_saved_pngs(root: pathlib.Path) -> list[pathlib.Path]:
    return sorted(p for p in root.rglob("snipdraft-*.png") if p.is_file())


def reexec_if_needed() -> None:
    env = dict(os.environ)
    if env.get("PORTAL_TEST_DBUS") != "1":
        if not shutil.which("dbus-run-session"):
            raise SystemExit("dbus-run-session is required")
        env["PORTAL_TEST_DBUS"] = "1"
        os.execvpe(
            "dbus-run-session",
            ["dbus-run-session", "--", sys.executable, str(pathlib.Path(__file__).resolve())],
            env,
        )
    if env.get("PORTAL_TEST_XVFB") != "1" and shutil.which("xvfb-run"):
        env["PORTAL_TEST_XVFB"] = "1"
        os.execvpe(
            "xvfb-run",
            [
                "xvfb-run",
                "-a",
                "-s",
                "-screen 0 800x600x24",
                sys.executable,
                str(pathlib.Path(__file__).resolve()),
            ],
            env,
        )
    if not env.get("DISPLAY"):
        raise SystemExit("a display is required; install xvfb or set DISPLAY")


def pump_until(predicate, timeout: float) -> bool:
    from gi.repository import GLib

    context = GLib.MainContext.default()
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        while context.pending():
            context.iteration(False)
        if predicate():
            return True
        time.sleep(0.02)
    return predicate()


def pump_for(seconds: float) -> None:
    pump_until(lambda: False, seconds)


def run_tests() -> None:
    reexec_if_needed()
    import dbus
    import dbus.mainloop.glib
    import dbus.service
    from gi.repository import GLib

    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    _portal_name = dbus.service.BusName("org.freedesktop.portal.Desktop", bus)
    state: dict[str, object] = {
        "mode": "success",
        "uri": "",
        "requests": [],
        "version": 2,
        "targets": 1,
        "cinnamon_calls": [],
        "cinnamon_ok": True,
        "cinnamon_png": make_png(800, 600),
        "cinnamon_last_filename": "",
    }

    class Request(dbus.service.Object):
        def __init__(self, connection, path):
            super().__init__(connection, path)
            self.path = path

        @dbus.service.method("org.freedesktop.portal.Request")
        def Close(self):
            return None

        @dbus.service.signal("org.freedesktop.portal.Request", signature="ua{sv}")
        def Response(self, response, results):
            return None

    class Portal(dbus.service.Object):
        def __init__(self, connection):
            super().__init__(connection, "/org/freedesktop/portal/desktop")

        @dbus.service.method(
            "org.freedesktop.DBus.Properties",
            in_signature="ss",
            out_signature="v",
        )
        def Get(self, interface, prop):
            if interface == "org.freedesktop.portal.Screenshot" and prop == "version":
                return dbus.UInt32(int(state["version"]), variant_level=1)
            if interface == "org.freedesktop.portal.Screenshot" and prop == "AvailableTargets":
                return dbus.UInt32(int(state["targets"]), variant_level=1)
            raise dbus.exceptions.DBusException(
                f"Unknown property {interface}.{prop}",
                name="org.freedesktop.DBus.Error.InvalidArgs",
            )

        @dbus.service.method(
            "org.freedesktop.DBus.Properties",
            in_signature="s",
            out_signature="a{sv}",
        )
        def GetAll(self, interface):
            if interface == "org.freedesktop.portal.Screenshot":
                props = {"version": dbus.UInt32(int(state["version"]), variant_level=1)}
                if int(state["version"]) >= 3:
                    props["AvailableTargets"] = dbus.UInt32(
                        int(state["targets"]), variant_level=1
                    )
                return props
            return {}

        @dbus.service.method(
            "org.freedesktop.portal.Screenshot",
            in_signature="sa{sv}",
            out_signature="o",
            sender_keyword="sender",
        )
        def Screenshot(self, parent_window, options, sender=None):
            token = str(options["handle_token"])
            record = {
                "parent_window": str(parent_window),
                "handle_token": token,
                "modal": bool(options.get("modal", False)),
                "interactive": bool(options.get("interactive", False)),
                "target": int(options["target"]) if "target" in options else None,
                "options": sorted(str(key) for key in options.keys()),
            }
            state["requests"].append(record)
            unique = str(sender).lstrip(":").replace(".", "_")
            request_path = f"{REQUEST_PREFIX}/{unique}/{token}"
            request = Request(bus, request_path)
            mode = str(state["mode"])
            uri = str(state["uri"])

            def emit():
                if mode == "success":
                    results = {"uri": dbus.String(uri, variant_level=1)}
                    request.Response(dbus.UInt32(0), results)
                elif mode == "cancel":
                    request.Response(dbus.UInt32(1), {})
                elif mode == "other":
                    request.Response(dbus.UInt32(2), {})
                return False

            GLib.timeout_add(80, emit)
            return dbus.ObjectPath(request_path)

    class CinnamonScreenshot(dbus.service.Object):
        def __init__(self, connection):
            super().__init__(connection, "/org/cinnamon/Screenshot")

        @dbus.service.method(
            "org.cinnamon.Screenshot",
            in_signature="bsb",
            out_signature="bs",
        )
        def Screenshot(self, include_cursor, filename, copy_to_clipboard):
            path = str(filename)
            state["cinnamon_calls"].append(
                {
                    "include_cursor": bool(include_cursor),
                    "filename": path,
                    "copy_to_clipboard": bool(copy_to_clipboard),
                }
            )
            if not state["cinnamon_ok"]:
                return (dbus.Boolean(False), dbus.String(""))
            pathlib.Path(path).write_bytes(bytes(state["cinnamon_png"]))
            state["cinnamon_last_filename"] = path
            return (dbus.Boolean(True), dbus.String(path))

    _portal = Portal(bus)
    binary = pathlib.Path(os.environ.get("SNIPDRAFT_BIN", DEFAULT_BIN))
    if not binary.is_file():
        raise SystemExit(f"snipdraft binary not found: {binary} (run cargo build)")
    base_env = os.environ.copy()
    base_env.pop("SNIPDRAFT_BACKEND", None)
    base_env.pop("FLATPAK_ID", None)
    base_env["GDK_BACKEND"] = "x11"

    def scenario(
        mode: str,
        uri: str = "",
        version: int = 2,
        targets: int = 1,
        desktop: str = "GNOME",
    ):
        state["mode"] = mode
        state["uri"] = uri
        state["requests"] = []
        state["version"] = version
        state["targets"] = targets
        state["cinnamon_calls"] = []
        with tempfile.TemporaryDirectory(prefix="snipdraft-wayland-capture-") as tmp:
            home = pathlib.Path(tmp) / "home"
            home.mkdir()
            runtime = pathlib.Path(tmp) / "runtime"
            runtime.mkdir(mode=0o700)
            env = base_env.copy()
            env.update(
                {
                    "HOME": str(home),
                    "XDG_RUNTIME_DIR": str(runtime),
                    "XDG_SESSION_TYPE": "wayland",
                    "WAYLAND_DISPLAY": "wayland-mock",
                    "XDG_CURRENT_DESKTOP": desktop,
                }
            )
            proc = subprocess.Popen(
                [str(binary), "capture", "--region"],
                env=env,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )
            return proc, home

    def stop(proc: subprocess.Popen[str]) -> None:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)

    # 1. Portal success captures the full desktop and opens the selection overlay.
    with tempfile.TemporaryDirectory(prefix="snipdraft-portal-src-") as src:
        source_png = pathlib.Path(src) / "Screenshot from test.png"
        source_png.write_bytes(make_png(800, 600))
        proc, home = scenario("success", source_png.as_uri())
        try:
            assert pump_until(lambda: len(state["requests"]) == 1, timeout=15), "portal request not recorded"
            pump_for(0.6)
            assert proc.poll() is None, f"selection overlay exited: {proc.stderr.read() if proc.poll() is not None else ''}"
            assert not find_saved_pngs(home), "capture must wait for user selection"
            req = state["requests"][0]
            assert req["modal"] is True, req
            assert req["interactive"] is False, req
            assert req["target"] is None, req
            assert "target" not in req["options"], req
            assert req["parent_window"] == ""
            assert req["handle_token"]
            assert "handle_token" in req["options"], req
            assert pump_until(lambda: not source_png.exists(), timeout=5), "portal source PNG not cleaned up"
        finally:
            stop(proc)

    # 2. Version 3 portal with Area support still uses non-interactive capture and no target.
    with tempfile.TemporaryDirectory(prefix="snipdraft-portal-v3-") as src:
        source_png = pathlib.Path(src) / "Screenshot from v3.png"
        source_png.write_bytes(make_png(800, 600))
        proc, home = scenario("success", source_png.as_uri(), version=3, targets=1 | 2 | 4 | 8)
        try:
            assert pump_until(lambda: len(state["requests"]) == 1, timeout=15)
            pump_for(0.5)
            assert proc.poll() is None
            req = state["requests"][0]
            assert req["interactive"] is False, req
            assert req["target"] is None, req
            assert "target" not in req["options"], req
        finally:
            stop(proc)

    # 3. Portal cancellation exits 2 and creates no file.
    proc, home = scenario("cancel")
    try:
        pump_until(lambda: proc.poll() is not None, timeout=15)
        rc = proc.wait(timeout=1)
        _out, err = proc.communicate(timeout=1)
        assert rc == 2, f"expected exit 2, got {rc}, stderr={err!r}"
        assert not find_saved_pngs(home), find_saved_pngs(home)
        assert "capture failed" not in err, err
        assert len(state["requests"]) == 1
    finally:
        if proc.poll() is None:
            proc.kill()

    # 4. Non-local portal URI is rejected with exit 3 and creates no file.
    proc, home = scenario("success", "https://example.invalid/shot.png")
    try:
        pump_until(lambda: proc.poll() is not None, timeout=15)
        rc = proc.wait(timeout=1)
        _out, err = proc.communicate(timeout=1)
        assert rc == 3, f"expected exit 3, got {rc}, stderr={err!r}"
        assert "invalid portal URI" in err, err
        assert not find_saved_pngs(home), find_saved_pngs(home)
    finally:
        if proc.poll() is None:
            proc.kill()

    # 5. Portal "other" error maps to capture failure exit 3.
    proc, home = scenario("other")
    try:
        pump_until(lambda: proc.poll() is not None, timeout=15)
        rc = proc.wait(timeout=1)
        _out, err = proc.communicate(timeout=1)
        assert rc == 3, f"expected exit 3, got {rc}, stderr={err!r}"
        assert "portal capture failed" in err, err
        assert not find_saved_pngs(home), find_saved_pngs(home)
    finally:
        if proc.poll() is None:
            proc.kill()

    # Cinnamon compositor service is present only for the Cinnamon scenarios.
    _cinnamon_name = dbus.service.BusName("org.cinnamon.Screenshot", bus)
    _cinnamon = CinnamonScreenshot(bus)

    # 6. Cinnamon compositor captures full-screen and opens the selection overlay.
    with tempfile.TemporaryDirectory(prefix="snipdraft-cinnamon-src-") as src:
        source_png = pathlib.Path(src) / "Screenshot from fallback.png"
        source_png.write_bytes(make_png(800, 600))
        state["cinnamon_png"] = make_png(800, 600)
        state["cinnamon_ok"] = True
        proc, home = scenario("success", source_png.as_uri(), desktop="X-Cinnamon")
        try:
            assert pump_until(lambda: len(state["cinnamon_calls"]) == 1, timeout=15)
            pump_for(0.6)
            assert proc.poll() is None, f"selection overlay exited: {proc.stderr.read() if proc.poll() is not None else ''}"
            assert not find_saved_pngs(home), "capture must wait for user selection"
            assert len(state["requests"]) == 0, "portal must not be called when Cinnamon succeeds"
            call = state["cinnamon_calls"][0]
            assert call["include_cursor"] is False, call
            assert call["copy_to_clipboard"] is False, call
            temp_file = pathlib.Path(str(state["cinnamon_last_filename"]))
            assert pump_until(lambda: not temp_file.exists(), timeout=5), "Cinnamon temp PNG not cleaned up"
        finally:
            stop(proc)

    # 7. Cinnamon failure falls back to the standard portal path.
    with tempfile.TemporaryDirectory(prefix="snipdraft-cinnamon-fallback-") as src:
        source_png = pathlib.Path(src) / "Screenshot from portal.png"
        source_png.write_bytes(make_png(800, 600))
        state["cinnamon_ok"] = False
        proc, home = scenario("success", source_png.as_uri(), desktop="X-Cinnamon")
        try:
            assert pump_until(lambda: len(state["requests"]) == 1, timeout=15)
            pump_for(0.6)
            assert proc.poll() is None, "selection overlay exited after portal fallback"
            assert len(state["cinnamon_calls"]) == 1
            assert state["requests"][0]["interactive"] is False
            assert state["requests"][0]["target"] is None
        finally:
            stop(proc)

    print("wayland capture mock tests passed (7 scenarios)")


if __name__ == "__main__":
    run_tests()

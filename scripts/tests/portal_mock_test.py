#!/usr/bin/env python3
"""End-to-end tests for the Wayland XDG portal capture path with a mock portal.

Runs the real snipdraft binary in a private D-Bus session against a fake
org.freedesktop.portal.Screenshot service. This exercises session detection,
the portal request/Response handshake, URI validation, and the saved PNG
without needing a Wayland compositor.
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

ROOT = pathlib.Path(__file__).resolve().parents[2] if len(pathlib.Path(__file__).resolve().parents) > 2 else pathlib.Path.cwd()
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


def png_dimensions(path: pathlib.Path) -> tuple[int, int]:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        raise AssertionError(f"{path} is not a PNG")
    return struct.unpack(">II", data[16:24])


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


def run_tests() -> None:
    reexec_if_needed()
    import dbus
    import dbus.mainloop.glib
    import dbus.service
    from gi.repository import GLib

    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    bus_name = dbus.service.BusName("org.freedesktop.portal.Desktop", bus)
    state: dict[str, object] = {"mode": "success", "uri": "", "requests": []}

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
                return dbus.UInt32(2, variant_level=1)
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
                return {"version": dbus.UInt32(2, variant_level=1)}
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

    portal = Portal(bus)
    binary = pathlib.Path(os.environ.get("SNIPDRAFT_BIN", DEFAULT_BIN))
    if not binary.is_file():
        raise SystemExit(f"snipdraft binary not found: {binary} (run cargo build)")
    base_env = os.environ.copy()
    base_env.pop("SNIPDRAFT_BACKEND", None)
    base_env["GDK_BACKEND"] = "x11"

    def scenario(mode: str, uri: str = ""):
        state["mode"] = mode
        state["uri"] = uri
        state["requests"] = []
        with tempfile.TemporaryDirectory(prefix="snipdraft-portal-") as tmp:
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
                    "XDG_CURRENT_DESKTOP": "X-Cinnamon",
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

    # 1. Successful portal response: saved PNG has mock dimensions and options are correct.
    with tempfile.TemporaryDirectory(prefix="snipdraft-portal-src-") as src:
        mock_png = pathlib.Path(src) / "capture.png"
        mock_png.write_bytes(make_png(640, 400))
        uri = mock_png.as_uri()
        proc, home = scenario("success", uri)
        try:
            found = pump_until(lambda: bool(find_saved_pngs(home)), timeout=15)
            assert found, f"no PNG saved; stderr={proc.stderr.read() if proc.poll() is not None else 'running'}"
            saved = find_saved_pngs(home)
            assert len(saved) == 1, f"expected one saved PNG, got {saved}"
            assert png_dimensions(saved[0]) == (640, 400), png_dimensions(saved[0])
            assert not proc.poll() == 0, "editor flow should still be running after save"
            reqs = state["requests"]
            assert len(reqs) == 1, reqs
            req = reqs[0]
            assert req["modal"] is True and req["interactive"] is True, req
            assert req["parent_window"] == ""
            assert req["handle_token"]
            assert "handle_token" in req["options"]
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)

    # 2. Portal cancellation exits 2 and creates no file.
    proc, home = scenario("cancel")
    rc = None
    try:
        pump_until(lambda: proc.poll() is not None, timeout=15)
        rc = proc.wait(timeout=1)
        out, err = proc.communicate(timeout=1)
        assert rc == 2, f"expected exit 2, got {rc}, stderr={err!r}"
        assert not find_saved_pngs(home), find_saved_pngs(home)
        assert "capture failed" not in err, err
        assert len(state["requests"]) == 1
    finally:
        if proc.poll() is None:
            proc.kill()

    # 3. Non-local portal URI is rejected with exit 3 and creates no file.
    proc, home = scenario("success", "https://example.invalid/shot.png")
    try:
        pump_until(lambda: proc.poll() is not None, timeout=15)
        rc = proc.wait(timeout=1)
        out, err = proc.communicate(timeout=1)
        assert rc == 3, f"expected exit 3, got {rc}, stderr={err!r}"
        assert "invalid portal URI" in err, err
        assert not find_saved_pngs(home), find_saved_pngs(home)
    finally:
        if proc.poll() is None:
            proc.kill()

    # 4. Portal "other" error maps to capture failure exit 3.
    proc, home = scenario("other")
    try:
        pump_until(lambda: proc.poll() is not None, timeout=15)
        rc = proc.wait(timeout=1)
        out, err = proc.communicate(timeout=1)
        assert rc == 3, f"expected exit 3, got {rc}, stderr={err!r}"
        assert "portal capture failed" in err, err
        assert not find_saved_pngs(home), find_saved_pngs(home)
    finally:
        if proc.poll() is None:
            proc.kill()

    print("portal mock tests passed (4 scenarios)")


if __name__ == "__main__":
    run_tests()

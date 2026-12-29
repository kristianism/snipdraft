#!/usr/bin/env python3
"""Show a full-screen borderless image window as the Xvfb demo desktop.

Usage: show-desktop.py <image.png>
Requires PyGObject with Gtk 3 and GdkPixbuf. Used only by record-demo.sh.
"""
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("GdkPixbuf", "2.0")
from gi.repository import GdkPixbuf, Gtk  # noqa: E402


def main(path: str) -> None:
    window = Gtk.Window()
    window.set_decorated(False)
    window.set_default_size(1440, 900)
    window.move(0, 0)
    window.set_skip_taskbar_hint(True)
    window.set_skip_pager_hint(True)
    window.add(Gtk.Image.new_from_pixbuf(GdkPixbuf.Pixbuf.new_from_file(path)))
    window.show_all()
    window.fullscreen()
    Gtk.main()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: show-desktop.py <image.png>")
    main(sys.argv[1])

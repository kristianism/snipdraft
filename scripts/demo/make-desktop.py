#!/usr/bin/env python3
"""Render the synthetic demo desktop used by record-demo.sh.

The image is a fictional 1440x900 desktop with a notes page (Order 4821)
and contains no real screenshots or personal data.
"""
import sys

from PIL import Image, ImageDraw, ImageFont

W, H = 1440, 900
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def main(out_path: str) -> None:
    img = Image.new("RGB", (W, H), "#1b222b")
    d = ImageDraw.Draw(img)

    # Soft vertical gradient wallpaper
    for y in range(H):
        t = y / (H - 1)
        d.line(
            [(0, y), (W, y)],
            fill=(int(27 + 6 * t), int(34 + 8 * t), int(43 + 10 * t)),
        )

    # Faint "Receipts" window behind the notes window
    d.rounded_rectangle([30, 170, 250, 700], radius=10, fill="#141a21", outline="#2a3441", width=1)
    d.rounded_rectangle([40, 180, 240, 212], radius=6, fill="#1d2530")
    small = ImageFont.truetype(SANS, 14)
    d.text((54, 188), "Receipts", font=small, fill="#8ea0b5")
    row_font = ImageFont.truetype(SANS, 15)
    for i, line in enumerate(
        [
            "2026-03-14  Order 4821",
            "2026-03-13  Order 4808",
            "2026-03-11  Order 4791",
            "2026-03-09  Order 4762",
        ]
    ):
        d.text((54, 236 + i * 34), line, font=row_font, fill="#6f8196")

    # Slim desktop top panel
    d.rectangle([0, 0, W, 28], fill="#11161d")
    panel = ImageFont.truetype(SANS, 14)
    d.text((16, 6), "Activities", font=panel, fill="#aab6c4")
    d.text((W // 2 - 62, 6), "Mon 14 Mar  09:41", font=panel, fill="#aab6c4")

    # Notes window
    wx0, wy0, wx1, wy1 = 270, 110, 1090, 722
    d.rounded_rectangle([wx0 + 4, wy0 + 8, wx1 + 4, wy1 + 8], radius=12, fill="#0f141a")
    d.rounded_rectangle([wx0, wy0, wx1, wy1], radius=10, fill="#fbfaf7", outline="#c9c4bb", width=1)
    d.rectangle([wx0 + 1, wy0 + 1, wx1 - 1, wy0 + 34], fill="#ece8e1")
    d.line([(wx0, wy0 + 35), (wx1, wy0 + 35)], fill="#d6d0c6", width=1)
    d.text((wx0 + 16, wy0 + 10), "Notes — Order 4821", font=row_font, fill="#4b5563")

    # Page content captured by the demo region
    x = 336
    d.text((x, 178), "Release checklist", font=ImageFont.truetype(SANS_BOLD, 42), fill="#1b2a41")
    d.text((x, 242), "Order 4821 · 14 March", font=ImageFont.truetype(SANS, 24), fill="#5a6b7d")
    d.line([(x, 290), (1050, 290)], fill="#d9d4cb", width=2)

    body = ImageFont.truetype(SANS, 30)
    items = [
        "Capture the receipt total",
        "Mark the shipping address",
        "Copy the order number",
        "Save an annotated copy",
    ]
    for i, item in enumerate(items):
        cy = 342 + i * 62
        d.ellipse([x + 4, cy - 9, x + 22, cy + 9], fill="#1f6feb")
        d.text((x + 42, cy - 19), item, font=body, fill="#1b2a41")

    d.rounded_rectangle([x - 4, 600, x + 336, 664], radius=12, fill="#e3f2fd")
    d.text((x + 14, 614), "Total 128.40 USD", font=ImageFont.truetype(SANS_BOLD, 30), fill="#0b57d0")

    img.save(out_path)
    print(f"wrote {out_path}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: make-desktop.py <out.png>")
    main(sys.argv[1])

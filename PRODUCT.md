# Snipdraft product context

Snipdraft is a local-only Linux screenshot tool. It is inspired by the speed and directness of the Windows 11 Snipping Tool and Linux Mint's Screenshot utility, without their cloud or sharing assumptions.

## Primary workflow

1. The user presses `Shift+Print` or launches `snipdraft capture --region`.
2. On X11, the user drags a rectangle over the screen; on Wayland, the desktop's interactive screenshot portal handles selection.
3. The capture is saved immediately under `Pictures/Snipdraft` as an original PNG.
4. The editor opens with pen, rectangle, arrow, undo, and clear tools.
5. The user can save an annotated copy, copy the current flattened image, or choose Read Text.
6. Read Text runs Tesseract locally and lets the user copy selected recognized lines.
7. Closing the editor leaves no Snipdraft process running.

## Product boundaries

- The application is a graphical desktop application for Linux, first-class on Linux Mint Cinnamon X11.
- It has no account, network sharing, cloud OCR, telemetry, or background listener.
- The original capture is retained even if annotations are discarded.
- The initial OCR language is English (`eng`).
- The visual layer follows the system GTK theme and native utility conventions.

## User-facing states

- Region selection, dragging, accepted selection, cancelled selection.
- Editor with empty annotations, annotations in progress, dirty document, saved document.
- OCR loading, OCR empty, OCR error, OCR results with selected lines.
- Save error and unsaved-close confirmation.
- Wayland portal unavailable or cancelled.

## Acceptance source

The binding criteria are SD-01 through SD-10 in `INTENT.md`. Product copy must describe current behavior honestly and must not claim unshipped capture, OCR, packaging, or shortcut behavior.

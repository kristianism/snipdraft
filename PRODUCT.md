# Snipdraft product context

Snipdraft is a local-only Linux screenshot tool. It is inspired by the speed and directness of the Windows 11 Snipping Tool and Linux Mint's Screenshot utility, without their cloud or sharing assumptions.

## Primary workflow

1. The user opens Snipdraft from the desktop or CLI for the idle window, or presses `Ctrl+Alt+S` / runs `snipdraft capture --region` for the capture overlay.
2. On X11, the user chooses Snip (the default) or Read Text in the floating capture toolbar and drags a rectangle; on Wayland, the desktop's interactive screenshot portal handles selection.
3. The capture is saved immediately under `Pictures/Snipdraft` as an original PNG.
4. The editor opens with the grouped toolbar containing New, pen, rectangle, ellipse, arrow, line, the annotation Color menu, Read Text, undo, clear, copy, save, and close.
5. The user can draw pen, rectangle, ellipse, arrow, and line annotations in red, amber, green, blue, or purple; save an annotated copy; copy the current flattened image; or choose Read Text.
6. Read Text runs Tesseract locally and lets the user copy selected recognized lines. Choosing Read Text in the capture toolbar runs it on the selected region as soon as the editor opens. Choosing any annotation tool returns from Read Text to annotation mode; OCR input is locally contrast-normalized before Tesseract.
7. Closing the editor leaves no Snipdraft process running.

## Product boundaries

- The application is a graphical desktop application for Linux, first-class on Linux Mint Cinnamon X11.
- It has no account, network sharing, cloud OCR, telemetry, or background listener.
- The original capture is retained even if annotations are discarded.
- The initial OCR language is English (`eng`).
- The visual layer uses the approved dark charcoal design tokens in `DESIGN.md` across the idle window, capture overlay, and editor, independent of the desktop GTK theme.

## User-facing states

- Idle opening window with New, selected Snip mode, and shortcut hint.
- Region selection overlay with floating capture toolbar offering Snip (default) and Read Text modes, dragging, accepted selection, cancelled selection.
- Editor with empty annotations, annotations in progress, dirty document, saved document, selectable annotation colors, and the annotation color popover.
- OCR loading, OCR empty, OCR error, on-canvas OCR results with selectable highlighted lines and the compact floating action bar, copied feedback.
- Save error and unsaved-close confirmation.
- Wayland portal unavailable or cancelled.

## Acceptance source

The binding criteria are SD-01 through SD-12 in `INTENT.md`. Product copy must describe current behavior honestly and must not claim unshipped capture, OCR, packaging, or shortcut behavior, nor reference controls omitted from the approved design.

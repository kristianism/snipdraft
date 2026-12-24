# Snipdraft

Snipdraft is a native Linux screenshot tool for capturing a screen region, saving it locally, making simple annotations, and reading text locally with OCR. It is designed for Linux Mint Cinnamon on X11 first, with Wayland capture through the XDG Desktop Portal.

## Project status

Implementation slices 0 through 7 are complete. Capture, selection, annotation, local OCR, desktop metadata, and Debian packaging are implemented. The dark reference design for the opening window, shortcut capture overlay, editor, and Read Text panel is implemented. Development renders were reviewed under Xvfb; native checks on a real Linux Mint Cinnamon desktop remain required before treating the release as verified.

- Project board: https://github.com/users/kristianism/projects/6
- Repository: https://github.com/kristianism/snipdraft

## Development requirements

- Rust 1.100 or newer (`rustc --version` tested with 1.100.1)
- Debian/Ubuntu development packages: `build-essential pkg-config libgtk-4-dev libcairo2-dev`
- Runtime and verification packages: `tesseract-ocr tesseract-ocr-eng xvfb xauth lintian desktop-file-utils appstream strace xdotool`

## Build and check

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
make check
```

`make check` is the declared verification-gate target. It runs formatting, lint, and tests.

## Usage

```bash
snipdraft
snipdraft capture --region
snipdraft --version
```

`snipdraft` opens the idle window with New and the `Shift + Print` shortcut hint. `snipdraft capture --region` (or `Shift+Print` after setup) starts the region capture directly. On X11, Snipdraft captures the desktop and shows a dimmed selection overlay with a floating toolbar on each monitor. On Wayland it uses the desktop's interactive screenshot portal. A successful capture is saved automatically under `${XDG_PICTURES_DIR:-$HOME/Pictures}/Snipdraft` before the editor opens.

Editor toolbar: New starts another capture without changing the open document, then Pen, Rectangle, Arrow, Read Text, Undo, Clear, Copy, Save, and Close. Save writes an annotated copy; Copy copies the flattened image. Read Text is never automatic: it runs local Tesseract only after you click the Read Text button. OCR highlights every recognized line on the canvas; click or drag over text lines to select them, use Ctrl+A to select all and Escape to clear, then Copy Selected copies the chosen lines. Ctrl+S saves and Ctrl+Z undoes annotations.

### Cinnamon shortcut setup

1. Open System Settings -> Keyboard -> Shortcuts -> Custom Shortcuts.
2. Add a shortcut named `Snipdraft Region` with command `snipdraft capture --region`.
3. Assign `Shift+Print` and accept the conflict prompt, which replaces Mint's built-in area screenshot.
4. To restore Mint's original binding, remove the custom shortcut and re-enable the built-in area screenshot shortcut.

## Privacy

Snipdraft is local-first: capture, annotation, OCR, and save run on the device with no account, telemetry, or network upload. OCR uses the locally installed `tesseract` binary with English language data. Auto-saved screenshots remain unencrypted in `Pictures/Snipdraft` until you delete them. See `SECURITY.md` for reporting guidance.

## Packaging

```bash
cargo deb
dpkg-deb --info target/debian/snipdraft_*.deb
dpkg-deb --contents target/debian/snipdraft_*.deb
```

The `.deb` installs `/usr/bin/snipdraft`, the desktop entry, AppStream metadata, the SVG icon, and license/copyright files. Runtime dependencies include `tesseract-ocr` and `tesseract-ocr-eng`.

Validate desktop metadata with:

```bash
desktop-file-validate assets/io.github.kristianism.Snipdraft.desktop
appstreamcli validate assets/io.github.kristianism.Snipdraft.metainfo.xml
```

## License

MIT. See `LICENSE`.

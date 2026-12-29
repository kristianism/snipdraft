# Snipdraft

Native Linux screenshot tool: capture a screen region, annotate it in place, and read text from it with on-device OCR. Local-first, with no account, upload, or telemetry. Built for Linux Mint Cinnamon on X11, with the same selection overlay on Wayland.

<p align="center">
  <img src="docs/screenshots/demo.gif" width="860" alt="Snipdraft demo: the region selection overlay dims a notes window, the capture opens in the editor with red annotations, and Read Text highlights the recognized lines and copies two of them">
</p>

*Demo recorded under Xvfb with a synthetic demo desktop: capture, annotate, then Read Text and copy selected lines. The OCR wait is cut in the clip.*

## Features

- **Region capture:** press `Ctrl+Alt+S` or run `snipdraft capture --region`, then drag a rectangle on the dimmed overlay. The selected size is shown while dragging, and the overlay toolbar offers Snip and Read Text modes.
- **Automatic local save:** every capture is saved as a PNG in `${XDG_PICTURES_DIR:-$HOME/Pictures}/Snipdraft` before the editor opens, with unique names and no overwrites.
- **Annotations:** draw pen, rectangle, ellipse, arrow, and line marks in red, amber, green, blue, or purple, with undo and clear. Existing marks keep their color; Save writes a flattened copy and keeps the original.
- **Local OCR:** Read Text runs Tesseract on the device, highlights recognized lines on the canvas, and copies only the lines you select. English is the supported language, and no image leaves the computer.
- **Copy and output:** copy the current flattened image to the clipboard, save an annotated copy, or close without keeping annotations. `Ctrl+S` saves and `Ctrl+Z` undoes.
- **Quiet by design:** no background process, tray icon, autostart entry, or running listener. Cinnamon launches Snipdraft on demand.
- **Native installation:** packages for Debian/Ubuntu/Mint, Fedora, openSUSE, and Arch/Manjaro, plus a signed APT repository for automatic updates.

## Screenshots

The clip above and the stills below are real renders of the current build under Xvfb with a synthetic demo desktop and no personal data. Reproduce the clip with `sh scripts/demo/record-demo.sh`.

<p align="center">
  <img src="docs/screenshots/home.png" width="420" alt="Snipdraft idle window with New, the selected Snip mode, and the Ctrl + Alt + S shortcut hint">
</p>

*Idle window: New, the selected Snip mode, and the `Ctrl + Alt + S` hint.*

<p align="center">
  <img src="docs/screenshots/capture.png" width="820" alt="Snipdraft region selection overlay: a dimmed desktop with a floating capture toolbar offering Snip and Read Text modes and a selected notes window labeled 820 x 608">
</p>

*Region selection: the desktop is dimmed outside the selection, with the floating Snip and Read Text toolbar and a pixel-size label.*

<p align="center">
  <img src="docs/screenshots/editor.png" width="860" alt="Snipdraft editor showing a captured notes page with red pen, green rectangle, blue ellipse, and amber arrow annotations, the grouped toolbar, and the saved original path">
</p>

*Editor: pen, rectangle, ellipse, arrow, and line annotations with selectable colors; Save writes a flattened copy and keeps the original path in the footer.*

<p align="center">
  <img src="docs/screenshots/colors.png" width="500" alt="Snipdraft annotation color menu open under the toolbar color button, with Red, Amber, Green, Blue, and Purple swatches and Red selected">
</p>

*Annotation colors: five swatches apply to new annotations only; existing marks keep their color.*

<p align="center">
  <img src="docs/screenshots/ocr.png" width="860" alt="Snipdraft Read Text result: recognized lines highlighted on the canvas, two lines selected, and a floating action bar reporting Copied 2 line(s)">
</p>

*Local OCR: Read Text highlights recognized lines on the canvas and copies only the selected lines from the floating action bar.*

## Install

Snipdraft needs a 64-bit desktop with GTK 4.10 or newer. Debian 12, Ubuntu 22.04, and older systems are not supported; RHEL-family distributions and arm64 Fedora, openSUSE, and Arch are not packaged. No Flatpak package is available.

| System | Package | Architecture |
| --- | --- | --- |
| Debian 13+, Ubuntu 24.04+, Linux Mint 22+ | `.deb` | amd64, arm64 |
| Fedora 45, openSUSE Leap 16.0 | `.rpm` | x86_64 |
| Arch, Manjaro | `.pkg.tar.zst` | x86_64 |

### Recommended: automatic updates on Debian, Ubuntu, or Linux Mint

Run as your normal user, not root:

```bash
curl -fsSL https://kristianism.github.io/snipdraft/apt/install-apt-repo.sh | sh
```

This one-time setup installs the signed Snipdraft APT repository, adds its key to `/etc/apt/keyrings/snipdraft.gpg` with `signed-by=`, and installs the package. Later releases arrive through `sudo apt update && sudo apt upgrade` or Linux Mint Update Manager.

### One-time install on any supported system

```bash
curl -fsSL https://github.com/kristianism/snipdraft/releases/latest/download/install.sh | sh
```

The installer detects the distribution and architecture, downloads the matching package, verifies its SHA-256 checksum, and installs it with the system package manager (`apt`, `dnf`, `zypper`, or `pacman`). It refuses to run as root and does not edit shortcuts.

To remove a package installed this way:

```bash
sudo apt remove snipdraft        # Debian, Ubuntu, Linux Mint
sudo dnf remove snipdraft        # Fedora
sudo zypper remove snipdraft     # openSUSE
sudo pacman -R snipdraft         # Arch, Manjaro
```

To remove the APT repository configuration, run `sh scripts/install-apt-repo.sh --remove` from a source checkout; the installed package stays until you remove it with `apt`.

### Start using it

Open **Snipdraft** from the application menu, or run one of these:

```bash
snipdraft
snipdraft capture --region
snipdraft --version
```

Bind `Ctrl+Alt+S` to `snipdraft capture --region` so capture works from any window (see [Shortcut setup](#shortcut-setup)). A source install with `make install` on Cinnamon tries to create this shortcut for you.

## Use

`snipdraft` opens the idle window with New and the `Ctrl + Alt + S` hint. `snipdraft capture --region` opens the capture overlay directly.

1. **Select a region.** Drag on the dimmed overlay; press Escape to cancel without creating a file. Choose **Read Text** in the floating overlay toolbar before dragging to run OCR on that crop right away.
2. **The capture is already saved.** A PNG is written to `${XDG_PICTURES_DIR:-$HOME/Pictures}/Snipdraft` and the editor opens with the image.
3. **Annotate.** Use Pen, Rectangle, Ellipse, Arrow, Line, the Color menu, Undo, and Clear. Click Clear to remove marks without deleting the original capture.
4. **Save or copy.** **Save** (or `Ctrl+S`) writes an annotated copy; **Copy** copies the flattened image. Closing with unsaved annotations asks to save, discard annotations, or cancel.
5. **Read text (optional).** Click **Read Text**. Tesseract runs locally, and recognized lines are highlighted on the canvas. Click or drag to select lines, use `Ctrl+A` to select all and Escape to clear, or use the floating action bar for Select All, Clear Selection, and Copy Selected. Choosing any annotation tool clears the OCR highlights and returns to annotation mode.
6. **Close.** Snipdraft leaves no process running.

## Shortcut setup

The command to bind is always `snipdraft capture --region`. Avoid Print-based shortcuts where the desktop intercepts them; `Ctrl+Alt+S` is the recommended binding. On Wayland desktops that enforce portal permissions, the first capture may show a one-time permission dialog.

### Linux Mint Cinnamon

`make install` from a source checkout runs a helper as your user to add `Snipdraft Region` on `Ctrl+Alt+S` when that binding is free. Re-run it any time with `make install-shortcut` from the checkout.

To add it manually, open **System Settings -> Keyboard -> Shortcuts -> Custom Shortcuts -> Add Custom Shortcut**, set Name to `Snipdraft Region`, Command to `snipdraft capture --region`, and the binding to `Ctrl+Alt+S`.

Cinnamon intercepts Print-based screenshot keys before custom shortcuts, and Cinnamon 6.4.14+ can intercept Print even after its screenshot bindings are cleared. `Super+Shift+S` also works if you first release Cinnamon's existing binding. To clear Mint's native screenshot keys (back up the values first with `gsettings list-recursively org.cinnamon.desktop.keybindings.media-keys | grep -i screenshot`):

```bash
for key in screenshot screenshot-clip window-screenshot window-screenshot-clip area-screenshot area-screenshot-clip; do
  gsettings set org.cinnamon.desktop.keybindings.media-keys "$key" "[]"
done
```

To restore Mint's defaults:

```bash
for key in screenshot screenshot-clip window-screenshot window-screenshot-clip area-screenshot area-screenshot-clip; do
  gsettings reset org.cinnamon.desktop.keybindings.media-keys "$key"
done
```

### Other desktops

- **GNOME:** Settings -> Keyboard -> View and Customize Shortcuts -> Custom Shortcuts.
- **KDE Plasma:** System Settings -> Keyboard -> Shortcuts -> Custom -> Add New -> Command or Action.
- **XFCE:** Settings -> Keyboard -> Application Shortcuts -> Add.
- **MATE:** System Settings -> Keyboard -> Shortcuts -> Custom Shortcuts -> Add.
- **Budgie:** Settings -> Keyboard -> Custom Shortcuts.

In each case, add a shortcut named `Snipdraft Region` with the command `snipdraft capture --region` and bind `Ctrl+Alt+S`.

## Troubleshooting

### `cargo` not found, or not found under sudo

`sudo` resets `PATH`, so a root shell cannot see Rust installed under `~/.cargo/bin`. Run `make install` as your normal user (it uses sudo only for the file copy), or `sudo make install`, which rebuilds as `SUDO_USER` first. In a normal shell:

```bash
source "$HOME/.cargo/env"
rustc --version
cargo --version
```

### `rustc` is older than 1.100

```bash
rustup default stable
rustup update stable
source "$HOME/.cargo/env"
rustc --version
```

### GTK, Cairo, or `pkg-config` errors while building

```bash
sudo apt install build-essential pkg-config libgtk-4-dev libcairo2-dev
pkg-config --modversion gtk4 cairo
```

### Permission denied or files owned by root

Avoid `sudo cargo build`. If an earlier root build left root-owned files in the checkout:

```bash
sudo chown -R "$USER:$USER" ~/Projects/snipdraft
cd ~/Projects/snipdraft
make install
```

Use your actual checkout path instead of `~/Projects/snipdraft`.

### `snipdraft` is missing, stale, or resolves to `/usr/bin/snipdraft`

A source install writes `/usr/local/bin/snipdraft`, which comes before the package copy in `/usr/bin/snipdraft`. Keep one of them:

```bash
command -v snipdraft
sudo apt remove snipdraft     # remove the package copy (or run: make uninstall)
hash -r
snipdraft --version
```

### Snipdraft is not in the Cinnamon menu

Cinnamon caches desktop entries. Refresh it from a checkout, or restart Cinnamon from Troubleshoot -> Restart Cinnamon:

```bash
sh scripts/refresh-cinnamon-menu.sh
grep -n '^Exec=' /usr/local/share/applications/io.github.kristianism.Snipdraft.desktop
command -v snipdraft
```

### Toolbar icons are blank or broken

Older builds used stroke-only icons that GTK 4.22 on Linux Mint 27 fails to render. Update the checkout and reinstall:

```bash
git pull --ff-only
make install
```

### A Snipdraft window appears in a captured screenshot

Current builds hide Snipdraft windows and wait 250 ms before reading the screen. If a ghost still appears, update and reinstall, then report your session (`X11` or `Wayland`) and compositor.

### `Ctrl+Alt+S` does not start a capture

Run `snipdraft capture --region` in a terminal. It should open the overlay even when Snipdraft is not running. If that works, rerun `make install-shortcut` from a source checkout, or repeat the manual shortcut steps above. If another command owns `Ctrl+Alt+S`, free the binding or choose another non-Print shortcut.

### Read Text reports a missing OCR engine

```bash
sudo apt install tesseract-ocr tesseract-ocr-eng
tesseract --version
```

Read Text is never automatic; it runs only when you choose it in the overlay or click the editor button.

### Wayland capture does not open a selection dialog

Test on X11 first; Linux Mint 27 defaults to X11. On Wayland, Snipdraft captures the full desktop through the Cinnamon compositor service or the standard XDG Screenshot portal, then shows its own selection overlay. On a desktop that enforces portal permissions, allow Snipdraft in the one-time dialog. If the overlay does not appear, check that the compositor service exists (`gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.NameHasOwner org.cinnamon.Screenshot`), record the session, or log into the X11 session.

## Build from source (Linux Mint, Ubuntu, Debian)

Build from a checkout when you want the current code or your distribution is not packaged. Rust 1.100 or newer is required; the distro Rust packages on Debian 13, Ubuntu 24.04/26.04, and Linux Mint 22/27 are older, so use rustup.

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-4-dev libcairo2-dev \
  tesseract-ocr tesseract-ocr-eng librsvg2-common desktop-file-utils python3

# Skip this block if rustc --version is already 1.100 or newer.
# --profile minimal skips rust-docs, which saves about 1.5 GB.
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.100.0
fi
source "$HOME/.cargo/env"

git clone https://github.com/kristianism/snipdraft.git
cd snipdraft
make install
```

`make install` builds with your user's Rust toolchain, asks for sudo only to copy files under `/usr/local` and refresh desktop caches, and tries to register the Cinnamon shortcut. `sudo make install` also works: it rebuilds as your normal user before installing as root. Verify the result with `hash -r && command -v snipdraft && snipdraft --version`.

Remove a source install with `make uninstall` from the checkout. `PREFIX` and `DESTDIR` can be overridden for staged installs.

### Development checks

`make check` is the declared verification-gate target and runs formatting, lint, tests, and packaging helpers. Individual checks:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
```

Developer test packages: `xvfb xauth lintian appstream strace xdotool openbox`. CI also runs `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` and `cargo audit`.

### Storage footprint

- Native package: about 1 to 1.5 MB downloaded and 3.3 MB installed. GTK 4, Cairo, and Tesseract are shared system packages; Tesseract with English data is about 15 MB.
- Source install: the same installed files, plus a one-time Rust toolchain (minimal profile about 0.5 GB), a Cargo cache (about 0.2 GB), and temporary `target/` build files. After `make install`, `cargo clean` and `rustup self uninstall` remove the build-only files.

## Privacy

Snipdraft is local-first: capture, annotation, OCR, and save run on the device with no account, telemetry, or network upload. OCR uses the locally installed `tesseract` binary with English data. Auto-saved screenshots remain unencrypted in `Pictures/Snipdraft` until you delete them. See [SECURITY.md](SECURITY.md) for reporting guidance.

## Project documents

- [CONTRIBUTING.md](CONTRIBUTING.md): development flow, tests, and commit style.
- [INTENT.md](INTENT.md): purpose, non-goals, invariants, and acceptance criteria.
- [DESIGN.md](DESIGN.md): interface tokens and visual direction.
- [docs/release-handoff.md](docs/release-handoff.md): recorded verification matrix and release checks.
- [docs/apt-repository.md](docs/apt-repository.md): APT repository details.

## License

MIT. See [LICENSE](LICENSE).

# Snipdraft

Native Linux screenshot tool: capture a screen region, annotate it in place, and read text on-device with local OCR. Local-first, with no account, upload, or telemetry. Built for Linux Mint Cinnamon on X11, with the same selection overlay on Wayland.

<p align="center">
  <img src="docs/screenshots/demo.gif" width="860" alt="Snipdraft demo: the region selection overlay dims a notes window, the capture opens in the editor with red annotations, and Read Text highlights the recognized lines and copies two of them">
</p>

*Demo recorded under Xvfb with a synthetic demo desktop: capture, annotate, then Read Text and copy selected lines. The OCR wait is cut in the clip. Reproduce it with `sh scripts/demo/record-demo.sh`.*

## Install

Linux Mint, Ubuntu, Debian, Fedora, openSUSE, and Arch: the installer detects your distribution and architecture, verifies the release checksum, and installs with the system package manager.

```bash
curl -fsSL https://github.com/kristianism/snipdraft/releases/latest/download/install.sh | sh
```

Signed APT repository for automatic updates (Debian 13+, Ubuntu 24.04+, Linux Mint 22+, amd64 and arm64):

```bash
curl -fsSL https://kristianism.github.io/snipdraft/apt/install-apt-repo.sh | sh
```

Other systems, including Debian 12, Ubuntu 22.04, the RHEL family, and arm64 Fedora, openSUSE, or Arch, use the explicit Flatpak fallback:

```bash
curl -fsSL https://github.com/kristianism/snipdraft/releases/latest/download/install.sh | sh -s -- --fallback flatpak
```

Then run `snipdraft capture --region`, or bind `Ctrl+Alt+S` as shown in [Linux Mint Cinnamon shortcut setup](#linux-mint-cinnamon-shortcut-setup). Pinning a release, uninstalling, and the full support matrix are in [CLI installer](#cli-installer); building from a checkout is in [Install from source](#install-from-source-linux-mint-ubuntu-debian).

## Screenshots

The clip above and the stills below are real renders of the current build under Xvfb with a synthetic demo desktop and no personal data; reproduce the clip with `sh scripts/demo/record-demo.sh`. Real Linux Mint desktop checks remain required manual evidence; see `docs/release-handoff.md`.

<p align="center">
  <img src="docs/screenshots/home.png" width="420" alt="Snipdraft idle window with New, the selected Snip mode, and the Ctrl + Alt + S shortcut hint">
</p>

*Idle window: New, the selected Snip mode, and the `Ctrl + Alt + S` hint.*

<p align="center">
  <img src="docs/screenshots/capture.png" width="820" alt="Snipdraft region selection overlay: a dimmed desktop with a floating capture toolbar offering Snip and Read Text modes and a selected notes window labeled 820 x 608">
</p>

*Region selection: the desktop is dimmed outside the selected region, with the floating capture toolbar (Snip and Read Text modes) and a pixel-size label.*

<p align="center">
  <img src="docs/screenshots/editor.png" width="860" alt="Snipdraft editor showing a captured notes page with red pen, green rectangle, blue ellipse, and amber arrow annotations, the grouped toolbar, and the saved original path">
</p>

*Editor: non-destructive pen, rectangle, ellipse, arrow, and line annotations with selectable red, amber, green, blue, or purple color; existing marks keep their color, Save writes a flattened copy, and the footer keeps the original path.*

<p align="center">
  <img src="docs/screenshots/colors.png" width="500" alt="Snipdraft annotation color menu open under the toolbar color button, with Red, Amber, Green, Blue, and Purple swatches and Red selected">
</p>

*Annotation color: five swatches with tooltips and accessible names; the active swatch uses the checked state plus the accent border, and the chosen color applies to new annotations only.*

<p align="center">
  <img src="docs/screenshots/ocr.png" width="860" alt="Snipdraft Read Text result: recognized lines highlighted on the canvas, two lines selected, and a floating action bar reporting Copied 2 line(s)">
</p>

*Local OCR: Read Text runs Tesseract on the device, highlights recognized lines on the canvas, and copies only the selected lines from the floating action bar.*

## Install from source (Linux Mint, Ubuntu, Debian)

Build from source when you want the current checkout or your distribution is not covered. On Linux Mint, Ubuntu, or Debian, install from a checkout with one build-and-install command. `make install` builds with your normal user's Rust toolchain, then asks for sudo only to copy the installed files. `sudo make install` also works: it rebuilds as your normal user before installing as root, so the password is entered only once.

### Linux distribution compatibility

| Distribution (current as of 2026-12) | Native install | Notes |
| --- | --- | --- |
| Ubuntu 24.04 LTS | `.deb` (amd64/arm64) or source | GTK 4.14; apt rustc 1.75 is older than 1.100, so use rustup for source installs |
| Linux Mint 27 (Ubuntu 26.04 base) | `.deb` (amd64/arm64) or source | Primary Cinnamon X11 target; GTK 4.22; apt rustc 1.93, use rustup for source installs |
| Ubuntu 26.04 LTS | `.deb` (amd64/arm64) or source | Same base as Linux Mint 27; GTK 4.22 |
| Linux Mint 22.x (Ubuntu 24.04 base) | `.deb` or source | Supported previous Mint release; GTK 4.14 |
| Debian 13 stable | `.deb` or source | GTK 4.18; apt rustc 1.85, use rustup for source installs |
| Debian 12 / Ubuntu 22.04 LTS | Flatpak only | GTK 4.8 / 4.6 is older than the required 4.10; pass `--fallback flatpak` explicitly |
| Fedora 45 | Fedora RPM (x86_64) or source | GTK 4.24, distro Rust 1.100.1; arm64 uses Flatpak |
| openSUSE Leap 16.0 | openSUSE RPM (x86_64) or source | GTK 4.18, distro Rust 1.100.0; Tumbleweed shares the package names |
| Arch / Manjaro x86_64 | Arch package or source | Arch ARM is not packaged |
| RHEL / Rocky / Alma / CentOS | Flatpak recommended | Not a native RPM target; use `--fallback flatpak` |

Release [v0.1.0](https://github.com/kristianism/snipdraft/releases/tag/v0.1.0) publishes `.deb`, RPM, Arch, and Flatpak artifacts built by the Package workflow, plus `install.sh` and `SHA256SUMS`. Source installs on Debian 13, Ubuntu 24.04/26.04, and Linux Mint 22/27 still need rustup because the distro Rust packages are older than the 1.100 MSRV.

### Prerequisites (one time)

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-4-dev libcairo2-dev \
  tesseract-ocr tesseract-ocr-eng librsvg2-common desktop-file-utils python3

# Rust 1.100 or newer; skip this block if rustc --version already qualifies.
# --profile minimal avoids rust-docs (~1.5 GB) and components not needed to build.
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.100.0
fi
source "$HOME/.cargo/env"
rustc --version
# Only for development checks: rustup component add rustfmt clippy
# Already installed with rust-docs? Reclaim ~1.5 GB: rustup component remove rust-docs
```

### Build and install

```bash
git clone https://github.com/kristianism/snipdraft.git
cd snipdraft
make install
```

`make install` builds `target/release/snipdraft`, installs the binary, desktop entry, AppStream metadata, icons, license, and copyright under `/usr/local`, refreshes desktop and icon caches when available, and tries to reload Cinnamon's menu applet for the invoking desktop user. It uses sudo only for the copy and cache step. On Cinnamon it also runs the best-effort shortcut helper for `Ctrl+Alt+S`; run `make install-shortcut` if you need to retry after resolving a binding conflict. `sudo make install` is also supported: it rebuilds as the invoking normal user with their Rust toolchain, installs as root without a second sudo call, and runs the shortcut helper as that user. A true root shell with no `SUDO_USER` still fails with normal-user guidance.

Verify the installed binary:

```bash
hash -r
command -v snipdraft
snipdraft --version
```

`PREFIX` and `DESTDIR` can be overridden. Staged installs do not use sudo:

```bash
make install DESTDIR="$PWD/.stage" PREFIX=/usr
```

Remove the local install with:

```bash
make uninstall
```

### Storage footprint

- Native package (`.deb`, `.rpm`, Arch): roughly 1 to 1.5 MB downloaded and 3.3 MB installed for Snipdraft itself. GTK 4, Cairo, and Tesseract are shared system packages normally already present on Linux Mint desktop installs; Tesseract and its English data are about 15 MB.
- Source install: the installed files are the same ~3.3 MB, but compiling needs a one-time Rust 1.100 toolchain (minimal profile ~0.5 GB), a Cargo crate cache (~0.2 GB), and temporary `target/` build scratch. None of that is needed at runtime: after `make install`, `cargo clean` and `rustup self uninstall` remove it. The default rustup profile adds `rust-docs`, about 1.5 GB on its own; the minimal command above skips it, and `rustup component remove rust-docs` removes it from an existing install.
- Flatpak fallback: the Snipdraft bundle is about 5.4 MB, but the first install also downloads the shared `org.gnome.Platform//51` runtime (~1.1 GB installed) because GTK 4 is provided there. That runtime is shared with other GNOME Flatpak apps and is not needed on native-package targets; use the native package on Linux Mint, Ubuntu, Debian, Fedora, openSUSE, and Arch.

## Build and check

`make` and `make build` build `target/release/snipdraft`; `make check` runs formatting, lint, and tests. Additional developer verification packages: `xvfb xauth lintian appstream strace xdotool openbox`. `make titlebar-test` runs the title-bar click, drag, and double-click checks under Xvfb and Openbox. To re-record `docs/screenshots/demo.gif` under Xvfb, run `sh scripts/demo/record-demo.sh`; it also needs `scrot ffmpeg tesseract-ocr` and `python3` with Pillow and PyGObject.

```bash
make
make check

cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
```

`make check` is the declared verification-gate target. CI also runs `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` and `cargo audit`; `unsafe_code` is forbidden by the shared lint baseline.

## CLI installer

The package workflow builds native artifacts for Debian, Ubuntu, Linux Mint (`snipdraft_<version>-1_amd64.deb` and `_arm64.deb`), Fedora (`snipdraft-<version>-fedora-x86_64.rpm`), openSUSE (`snipdraft-<version>-opensuse-x86_64.rpm`), Arch/Manjaro (`snipdraft-<version>-1-x86_64.pkg.tar.zst`), and Flatpak (`snipdraft-<version>-x86_64.flatpak` and `-aarch64.flatpak`). Fedora/openSUSE RPMs and the Arch package are x86_64 only; arm64 Fedora/openSUSE/Arch, RHEL-family systems (RHEL, Rocky, AlmaLinux, CentOS), and other unsupported systems use the explicit `--fallback flatpak` path.

The latest release is [Snipdraft 0.1.0](https://github.com/kristianism/snipdraft/releases/tag/v0.1.0). Each release bundles `install.sh` and `SHA256SUMS`; the POSIX installer detects `/etc/os-release` and architecture, verifies the selected artifact's SHA-256 checksum, and installs through the distribution package manager:

```bash
curl -fsSL https://github.com/kristianism/snipdraft/releases/latest/download/install.sh | sh
sh scripts/install.sh --release v0.1.0 --dry-run
sh scripts/install.sh --release v0.1.0
sh scripts/install.sh --uninstall
```

It refuses to run as root, never edits shortcuts, and supports:

- Debian, Ubuntu, Linux Mint: `apt-get install -y <verified .deb>`
- Fedora x86_64: `dnf install -y <verified .rpm>`
- openSUSE x86_64: `zypper --non-interactive install <verified .rpm>`
- Arch, Manjaro x86_64: `pacman -U --noconfirm <verified .pkg.tar.zst>`
- Flatpak fallback on other systems: `--fallback flatpak`

On systems without a supported native package (including older glibc/GTK systems, arm64 Fedora/openSUSE/Arch, RHEL-family systems, and immutable desktops), install Flatpak and explicitly request the verified Flatpak bundle:

```bash
curl -fsSL https://github.com/kristianism/snipdraft/releases/latest/download/install.sh | sh -s -- --fallback flatpak
sh scripts/install.sh --release v0.1.0 --fallback flatpak
```

The Flatpak fallback path requires `flatpak` to already be installed, verifies the bundle against `SHA256SUMS`, and runs `flatpak install --user --noninteractive <bundle>` without sudo. The installer never installs Flatpak or adds a remote itself. To upgrade, re-run the install command for the newer release tag; package managers replace the installed package and the Flatpak bundle installs the updated user build.

Uninstall with the installer or the desktop's package manager:

```bash
sh scripts/install.sh --uninstall
sh scripts/install.sh --uninstall --fallback flatpak
sudo apt-get remove snipdraft        # Debian, Ubuntu, Linux Mint
sudo dnf remove snipdraft            # Fedora
sudo zypper remove snipdraft         # openSUSE
sudo pacman -R snipdraft             # Arch, Manjaro
flatpak uninstall --user io.github.kristianism.Snipdraft  # Flatpak
```

The installer can be tested without root or network via `sh scripts/tests/install_test.sh`. See `docs/release-handoff.md` for the recorded verification matrix, artifact checksums, and release approval checklist.

## APT repository (automatic updates)

Release tags are also published to the signed, project-hosted APT repository at `https://kristianism.github.io/snipdraft/apt` (suite `stable`, component `main`, architectures `amd64` and `arm64`). The repository is signed and APT verifies metadata and packages through `/etc/apt/keyrings/snipdraft.gpg` with `signed-by=`; `[trusted=yes]` is never used. Only release tags are published, so every package corresponds to an approved Snipdraft release. Release `v0.1.0` is published for `amd64` and `arm64`.

Supported native bases: Debian 13+, Ubuntu 24.04+, and Linux Mint 22+ on amd64 or arm64. Debian 12, Ubuntu 22.04, and non-Debian systems keep the explicit Flatpak fallback (`install.sh --fallback flatpak`).

One-time setup as your normal user (uses sudo for the repository files and apt):

```bash
curl -fsSL https://kristianism.github.io/snipdraft/apt/install-apt-repo.sh | sh
```

Or from a checkout: `sh scripts/install-apt-repo.sh`. Add `--dry-run` to preview without changing anything. The helper installs `/etc/apt/keyrings/snipdraft.gpg`, writes `/etc/apt/sources.list.d/snipdraft.list` with `signed-by=/etc/apt/keyrings/snipdraft.gpg`, runs `sudo apt update`, and installs `snipdraft`. New releases then arrive through:

```bash
sudo apt update && sudo apt upgrade
```

or Linux Mint Update Manager.

**Source-install shadowing:** the APT package installs `/usr/bin/snipdraft`, while `make install` writes `/usr/local/bin/snipdraft`. `/usr/local/bin` comes before `/usr/bin` in `PATH`, so an existing source install shadows the package and you will keep running the old binary. The helper warns when `/usr/local/bin/snipdraft` exists. Remove the source install before relying on APT updates:

```bash
cd /path/to/snipdraft && make uninstall
# or: sudo rm -f /usr/local/bin/snipdraft
hash -r
command -v snipdraft   # should print /usr/bin/snipdraft
```

Remove the repository configuration (the installed package stays until removed explicitly):

```bash
sh scripts/install-apt-repo.sh --remove
sudo apt-get remove snipdraft
```

The helper is documented in `docs/apt-repository.md`; it never adds `[trusted=yes]`, refuses root, and requires a supported base or the explicit Flatpak fallback.

## Troubleshooting

### `cargo: No such file or directory` or `cargo` not found under sudo

`sudo` resets `PATH`, so a raw root build cannot see a Rust toolchain installed under `~/.cargo/bin`. Run `make install` as your normal user (it builds with your toolchain and uses sudo only for the copy step), or `sudo make install`, which rebuilds as `SUDO_USER` with that user's home directory and toolchain before installing as root. `make` also finds `$HOME/.cargo/bin/cargo` when `~/.cargo/bin` is not on `PATH`.

If a normal shell still cannot find `cargo`:

```bash
source "$HOME/.cargo/env"
rustc --version
cargo --version
```

If Rust is not installed, install rustup with the prerequisites commands above.

### `target/release/snipdraft: No such file or directory`

Run `make` or `make install`; `make` builds the release binary by default. `make check` only runs formatting, lint, and tests. `make install CARGO=true` skips the build and requires `target/release/snipdraft` to already exist; it is not needed with the current instructions.

### `rustc` is older than 1.100

```bash
rustup default stable
rustup update stable
source "$HOME/.cargo/env"
rustc --version
```

### GTK, Cairo, or `pkg-config` errors while building

Install the development packages printed in the error, then verify:

```bash
sudo apt install build-essential pkg-config libgtk-4-dev libcairo2-dev
pkg-config --modversion gtk4 cairo
```

### Permission denied or files owned by root

Avoid running `sudo cargo build`; `sudo make install` now rebuilds as your normal user before copying files. If a previous root build left root-owned files in the checkout, restore ownership and rerun the install:

```bash
sudo chown -R "$USER:$USER" ~/Projects/snipdraft
cd ~/Projects/snipdraft
make install
```

Use the actual path to your checkout if it is not `~/Projects/snipdraft`.

### `snipdraft` is missing, stale, or resolves to `/usr/bin/snipdraft`

`make install` writes `/usr/local/bin/snipdraft`. If an older package is installed under `/usr/bin`, remove it and refresh the shell command cache:

```bash
command -v snipdraft
dpkg -l snipdraft | grep '^ii' && sudo apt remove snipdraft
hash -r
command -v snipdraft
snipdraft --version
```

### `Snipdraft` is not in the Cinnamon menu

Cinnamon caches desktop entries in its menu applet and does not always notice a new install immediately. Refresh it without changing settings:

```bash
sh scripts/refresh-cinnamon-menu.sh
```

If that does not update the menu, restart Cinnamon from Troubleshoot -> Restart Cinnamon or log out and back in. Confirm the installed entry and binary:

```bash
grep -n '^Exec=' /usr/local/share/applications/io.github.kristianism.Snipdraft.desktop
command -v snipdraft
```

### Toolbar icons are blank or broken

Earlier builds used stroke-only symbolic icons, which GTK 4.22 on Linux Mint 27 fails to render. The current icon set uses filled paths. Update the checkout, reinstall, and restart Snipdraft:

```bash
git pull --ff-only
make install
```

If only the menu icon is stale, log out and back in or run `sh scripts/refresh-cinnamon-menu.sh`.

### A Snipdraft window appears in a captured screenshot

The current app hides every Snipdraft home or editor window, sets its opacity to zero, and waits 250 ms for Cinnamon's hide animation before reading the screen. If you still see a Snipdraft ghost, update the checkout, rerun `make install`, and report the exact session (`X11` or `Wayland`) and compositor.

### `Ctrl+Alt+S` does not start a capture

First run `snipdraft capture --region` from a terminal. It should open the selection overlay even when Snipdraft is not running. If that works, retry the Cinnamon shortcut registration:

```bash
make install-shortcut
```

The helper adds or repairs `Snipdraft Region` (`snipdraft capture --region`) on `Ctrl+Alt+S`; if another command owns that binding it leaves it untouched and prints a warning. Free the conflicting binding or choose another non-Print shortcut, then follow [Linux Mint Cinnamon shortcut setup](#linux-mint-cinnamon-shortcut-setup). No background process is required: Cinnamon launches `snipdraft` on demand.

### Read Text reports a missing OCR engine

Install Tesseract and the English language data, then check the command:

```bash
sudo apt install tesseract-ocr tesseract-ocr-eng
tesseract --version
```

Read Text is never automatic; it runs only after clicking the Read Text toolbar button in the editor or choosing Read Text in the selection overlay.

### Wayland capture does not open a selection dialog

Linux Mint 27 defaults to X11; test there first. On a Wayland session, Snipdraft captures the full desktop (Cinnamon compositor service on Mint outside Flatpak, otherwise the non-interactive XDG Screenshot portal) and then shows its own selection overlay. It does not open Mint's screenshot application. On the first non-interactive portal capture under Flatpak or another desktop, the desktop may show a portal permission dialog once; allow Snipdraft to take screenshots. Linux Mint 27 ships a **Cinnamon (Wayland)** session; log into it and run `snipdraft capture --region` from a terminal there to check the real path. If the overlay does not appear, check that `org.cinnamon.Screenshot` is owned in the session (`gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.NameHasOwner org.cinnamon.Screenshot`), record the exact session, or log into the X11 session.

## Usage

```bash
snipdraft
snipdraft capture --region
snipdraft --version
```

`snipdraft` opens the idle window with New and the `Ctrl + Alt + S` shortcut hint. `snipdraft capture --region` (or `Ctrl+Alt+S` after setup) starts the region capture directly. On X11 and Wayland, Snipdraft shows its own dimmed selection overlay with a floating toolbar. The toolbar offers Snip (the default), Read Text, and Cancel. Choose Read Text before dragging a text region to run local OCR on that crop; the original is still saved under `${XDG_PICTURES_DIR:-$HOME/Pictures}/Snipdraft` and the editor opens with the recognized lines highlighted for copying. Snip opens the editor without running OCR. A successful capture is saved automatically under `${XDG_PICTURES_DIR:-$HOME/Pictures}/Snipdraft` before the editor opens.

Editor toolbar: New starts another capture without changing the open document, then Pen, Rectangle, Ellipse, Arrow, Line, a Color menu, Read Text, Undo, Clear, Copy, Save, and Close. The Color menu offers Red (default), Amber, Green, Blue, and Purple; the active color applies to new annotations while existing annotations keep their own color. Save writes an annotated copy; Copy copies the flattened image. Read Text is never automatic: it runs local Tesseract only after you click the Read Text button in the editor or choose Read Text in the selection overlay. OCR highlights every recognized line on the canvas; click or drag over text lines to select them, use Ctrl+A to select all and Escape to clear, or use the compact floating action bar at the bottom of the canvas for Select All, Clear Selection, and Copy Selected. Choosing any annotation tool (Pen, Rectangle, Ellipse, Arrow, or Line, including the already active one) returns to annotation mode, clears the OCR highlights, and hides the OCR action bar; click Read Text again to run OCR another time. Before OCR, Snipdraft applies local 64 px tile contrast normalization to the flattened image on the device; no image leaves the computer. There is no OCR sidebar. Ctrl+S saves and Ctrl+Z undoes annotations. Closing with unsaved annotations asks Save and Close, Discard Annotations, or Cancel. Window title bars are draggable; a plain click or a click with slight pointer jitter leaves the window in place until the pointer moves past an 8 px threshold.

### Linux Mint Cinnamon shortcut setup

On Cinnamon, `make install` runs `scripts/install-cinnamon-shortcut.py` as your user. It adds or repairs `Ctrl+Alt+S` -> `snipdraft capture --region` when that binding is free and leaves another command's binding untouched. No background process or autostart entry is needed: Cinnamon launches `snipdraft` on demand even when Snipdraft is not running. Re-run it any time with `make install-shortcut`.

Cinnamon intercepts Print-based screenshot keys before custom shortcuts, and Cinnamon 6.4.14+ can intercept Print even after its screenshot bindings are cleared. Use a non-Print shortcut instead. `Ctrl+Alt+S` is the recommended default; `Super+Shift+S` matches Windows 11 but requires releasing Cinnamon's existing `Super+Shift+S` binding (check the Sound applet's configure dialog and the main menu's Show menu binding first).

Manual setup remains available if a binding conflict prevents automatic registration:

1. Open System Settings -> Keyboard -> Shortcuts -> Custom Shortcuts -> Add Custom Shortcut.
2. Set Name to `Snipdraft Region`, Command to `snipdraft capture --region`, and the binding to `Ctrl+Alt+S`.
3. Optional: release Mint's native screenshot keys so they cannot fire accidentally. Back up the current values first, then clear them:

```bash
gsettings list-recursively org.cinnamon.desktop.keybindings.media-keys | grep -i screenshot
for key in screenshot screenshot-clip window-screenshot window-screenshot-clip area-screenshot area-screenshot-clip; do
  gsettings set org.cinnamon.desktop.keybindings.media-keys "$key" "[]"
done
```

To restore Mint's original defaults:

```bash
for key in screenshot screenshot-clip window-screenshot window-screenshot-clip area-screenshot area-screenshot-clip; do
  gsettings reset org.cinnamon.desktop.keybindings.media-keys "$key"
done
```

The shortcut helper only creates or updates the Snipdraft shortcut; it never overwrites another command's binding. The release CLI installer (`scripts/install.sh`) never edits shortcuts.

### Other desktop shortcut setup

Every desktop uses the same command, `snipdraft capture --region`. For a Flatpak install use `flatpak run --command=snipdraft io.github.kristianism.Snipdraft capture --region`. Avoid Print-based shortcuts where the desktop intercepts them; `Ctrl+Alt+S` is the recommended binding. Menu names vary slightly by desktop version:

- GNOME: Settings -> Keyboard -> View and Customize Shortcuts -> Custom Shortcuts -> add `Snipdraft Region` with the command and bind `Ctrl+Alt+S`.
- KDE Plasma: System Settings -> Keyboard -> Shortcuts -> Custom -> Add New -> Command or Action, enter the command, and assign `Ctrl+Alt+S`.
- XFCE: Settings -> Keyboard -> Application Shortcuts -> Add, enter the command, and press `Ctrl+Alt+S`.
- MATE: System Settings -> Keyboard -> Shortcuts -> Custom Shortcuts -> Add, enter the command, and bind `Ctrl+Alt+S`.
- Budgie: Settings -> Keyboard -> Custom Shortcuts -> add the command and bind `Ctrl+Alt+S`.

On Wayland under Flatpak or another desktop that enforces portal permissions, the desktop may show a one-time XDG permission dialog for the non-interactive screenshot request; that is expected. On Mint Cinnamon outside Flatpak, Snipdraft uses the compositor screenshot service and shows no desktop dialog.

## Privacy

Snipdraft is local-first: capture, annotation, OCR, and save run on the device with no account, telemetry, or network upload. OCR uses the locally installed `tesseract` binary with English language data. Auto-saved screenshots remain unencrypted in `Pictures/Snipdraft` until you delete them. See `SECURITY.md` for reporting guidance.

## Packaging

```bash
cargo deb
dpkg-deb --info target/debian/snipdraft_*.deb
dpkg-deb --contents target/debian/snipdraft_*.deb
```

The `.deb` installs `/usr/bin/snipdraft`, the desktop entry, AppStream metadata, the SVG icon, license/copyright files, and the action icons. Runtime dependencies include `tesseract-ocr` and `tesseract-ocr-eng`.

RPM packaging lives in `packaging/rpm/snipdraft.spec` and `packaging/rpm/build-rpm.sh`; the package workflow builds x86_64 RPMs for Fedora 45 and openSUSE Leap 16.0 and smoke-installs each RPM in a clean container. The installer selects the target-specific RPM by suffix on x86_64 (`-fedora-x86_64.rpm` or `-opensuse-x86_64.rpm`) and directs aarch64 Fedora/openSUSE to the explicit Flatpak fallback. RHEL, Rocky, AlmaLinux, and CentOS are not native targets; the installer fails closed with `--fallback flatpak` guidance.

Arch packaging lives in `packaging/arch/PKGBUILD` and `packaging/arch/build-arch.sh`; the workflow builds an x86_64 `snipdraft-<version>-<release>-x86_64.pkg.tar.zst` as a non-root `builder` in `archlinux:latest`, pins the source tarball SHA-256 through `SNIPDRAFT_SOURCE_SHA256`, and smoke-installs it in a clean Arch container. Arch ARM is not packaged and the installer directs aarch64 Arch to the explicit Flatpak fallback.

Flatpak packaging lives in `packaging/flatpak/io.github.kristianism.Snipdraft.yml` with offline Cargo sources generated from `Cargo.lock` in `packaging/flatpak/cargo-sources.json`. It pins the GNOME 51 runtime/SDK (based on freedesktop 26.08), the `org.freedesktop.Sdk.Extension.rust-stable` 26.08 extension (Rust 1.100.1, matching MSRV 1.100), Leptonica 1.85.0, Tesseract 5.5.2, and `tessdata_fast` English data. The workflow builds and checksums `snipdraft-<version>-x86_64.flatpak` and `snipdraft-<version>-aarch64.flatpak`, smoke-installs each bundle with `flatpak install --user --noninteractive`, checks that its permissions grant no network or host/home filesystem access, and runs `flatpak run --command=snipdraft io.github.kristianism.Snipdraft --version`.

Validate desktop metadata with:

```bash
desktop-file-validate assets/io.github.kristianism.Snipdraft.desktop
appstreamcli validate assets/io.github.kristianism.Snipdraft.metainfo.xml
```

## License

MIT. See `LICENSE`.

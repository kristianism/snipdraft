# Snipdraft intent

## Purpose

Snipdraft is a native Linux screenshot utility that captures a selected screen region, saves it locally, lets the user mark it up, and can read text from the image with local OCR. It must feel like a built-in desktop tool: fast to launch, keyboard-first, and quiet when idle. It must be installable through the native package manager of common Linux distributions without building from source.

Where this contract and a live project register disagree, the live register wins and this contract is defective until corrected in the same commit.

## Users and jobs

- A Linux desktop user needs to capture one region of the screen without uploading it.
- The user needs the captured image saved automatically in a predictable local folder before deciding whether to keep or edit it.
- The user needs to draw a few emphasis marks and save a flattened copy.
- The user needs to extract text from a screenshot and copy only selected lines without sending the image to a network service.
- The user needs a launcher or desktop shortcut, not a background process consuming memory.

## Binding non-goals

- No upload, sharing service, telemetry, crash reporter, online account, or cloud OCR.
- No always-running listener or tray daemon in the default installation.
- No compositor-specific Wayland screencopy as the only implementation. Cinnamon Wayland may use the compositor screenshot service as a fast path; other Wayland desktops use the standard XDG Screenshot portal fallback.
- No promise of identical capture sourcing across X11 and Wayland; the selection overlay, toolbar, save path, and editor are shared.
- No screen recording, delayed capture, scrolling capture, or full image editor in the MVP.
- No publication to distro archives, Flathub, Snap Store, AUR, COPR/OBS, or GitHub Releases without a separate approved release task. Packaging and installer artifacts may be built and tested, but publication remains approval-gated.

## Invariants

- The display name is `Snipdraft`; binary and Debian package are `snipdraft`; reverse-DNS application ID is `io.github.kristianism.Snipdraft` across the desktop entry, AppStream metadata, D-Bus name, and icon name.
- Runtime behavior makes no IPv4 or IPv6 network request.
- Screenshots are written locally and never overwritten.
- X11 selection coordinates are stored in root-image physical pixels; transforms happen only at the UI boundary.
- X11 is the first-class target on Linux Mint Cinnamon; Wayland captures a full-desktop image through the Cinnamon compositor service when available or the XDG Desktop Portal fallback, then uses Snipdraft's own selection overlay.
- The application leaves no process running after exit.
- The repository uses the existing MIT license.

## Acceptance criteria

- **SD-01 Capture:** `snipdraft capture --region` captures a region through Snipdraft's own selection overlay on Cinnamon X11 and Wayland. Wayland obtains the full-screen image through the Cinnamon compositor screenshot service when available, otherwise through the non-interactive XDG Screenshot portal; no desktop screenshot application is required. Escape, selection cancellation, portal denial, or portal cancellation creates no file and exits with the documented cancellation code.
- **SD-02 Local storage:** a successful capture is immediately saved as PNG in `${XDG_PICTURES_DIR:-$HOME/Pictures}/Snipdraft`; writes are atomic, filenames are unique, and existing files are never overwritten.
- **SD-03 Annotation:** the editor supports pen, rectangle, ellipse, arrow, line, undo, and clear with selectable annotation colors (red default; existing annotations keep their stored color). Export renders annotations into a new PNG while retaining the original.
- **SD-04 OCR:** a Read Text action runs Tesseract locally on the current flattened image or on a screen region chosen through the selection overlay's Read Text mode, displays recognized lines with bounding boxes, and copies only user-selected lines. The overlay mode still saves the cropped original and opens the editor with OCR running because Read Text was explicitly activated.
- **SD-05 Native activation:** `make install` best-effort registers a Cinnamon custom shortcut (`Ctrl+Alt+S` recommended) to run `snipdraft capture --region` when that non-Print binding is free; manual setup is documented as fallback. The shortcut launches Snipdraft on demand even when no Snipdraft process is running, and no background process remains after exit.
- **SD-06 Privacy:** capture, annotation, OCR, and save perform no IPv4 or IPv6 network operations, contain no telemetry, and require no account.
- **SD-07 Native usability:** keyboard operation, visible focus, 44 px minimum tool targets, explicit loading/empty/error states, and readable UI at 640x480 through 1440x900 are verified on a real desktop.
- **SD-08 Display correctness:** selection and annotation coordinates remain correct at integer HiDPI scale factors. Multi-monitor X11 selection (drag on each monitor and across monitor edges, selection confined to the monitor where the drag starts) is deferred by Kristian on 2026-12-28 and is not part of 0.1.0 acceptance.
- **SD-09 Packaging:** a `.deb` installs the binary, desktop entry, AppStream metadata, and icon, and passes metadata validation plus `lintian` review.
- **SD-10 Engineering quality:** core geometry, storage, annotation, OCR parsing, and backend selection have deterministic tests with observed RED-GREEN cycles; CI runs formatting, linting, tests, and Xvfb capture tests.
- **SD-11 Cross-distro native install:** a release tag produces native `.deb` packages for Debian/Ubuntu/Mint (x86_64 and aarch64), `.rpm` packages for supported Fedora/openSUSE targets, and an Arch `.pkg.tar.zst`, with published SHA-256 checksums. `install.sh` detects `/etc/os-release` and architecture, verifies the artifact checksum, installs through the distro's package manager (`apt`, `dnf`/`zypper`, `pacman`), fails closed on unknown or unsupported systems, refuses to run as root, never modifies desktop shortcuts, and supports `--release <tag>`, `--dry-run`, `--uninstall`, and `--help`. Packages depend on distro Tesseract and `eng` data where available. Installation and uninstall are verified on Linux Mint 27, Debian 13, Fedora current, and Arch; runtime network behavior remains SD-06. A signed project-hosted APT repository at `https://kristianism.github.io/snipdraft/apt` (suite `stable`, component `main`, architectures `amd64` and `arm64`) is published only from release tags by the `APT repository` workflow; `scripts/install-apt-repo.sh` performs opt-in setup for Debian 13+, Ubuntu 24.04+, and Linux Mint 22+ through `/etc/apt/keyrings/snipdraft.gpg` with `signed-by=`, never `[trusted=yes]`, and supports `--remove`; older bases are not supported. The repository signing key and GitHub Pages configuration remain owner-gated, and no package is published to the repository before a release tag is approved.
- **SD-12 Reference-aligned surfaces:** the idle window, selection overlay, and editor follow the supplied dark screen-capture reference structure and tokens in `DESIGN.md`: dark charcoal surfaces, full-width draggable dark title bar with a flush 1 px outer border on all sides, compact grouped toolbars, blue accent for primaries and selected tools, centered canvas, on-canvas OCR highlights with a compact floating Read Text action bar and no sidebar, and muted footer. The idle state opens from `snipdraft` and the desktop entry with New, selected Snip, and the `Ctrl + Alt + S` hint; `snipdraft capture --region` shows the dimmed overlay with a centered floating toolbar offering Snip and Read Text modes; the editor exposes only approved tools. Unsupported reference controls (video, delay, shape menus, highlighter, eraser, crop, redo, Edit in Paint, share/export) are omitted. Toolbar targets remain at least 44 px with keyboard access, focus-visible, disabled, loading, empty, and error states verified from actual GTK screenshots.

## Surfaces that need explicit approval

App name, application ID, binary/package name, default screenshot directory, OCR language scope, global shortcut replacement, desktop visual direction, target distribution matrix, installer fallback policy, and release publication or signing keys must not change without the owner's decision. The MVP name `Snipdraft` and plan deliverables were approved by Kristian on 2026-12-22; SD-11 cross-distro native CLI installation with Flatpak fallback was approved on 2026-12-24; the supplied dark screen-capture reference visual direction was approved by Kristian on 2026-12-24, including omission of video, delay, shape-menu, editing, Paint, and share controls not already in scope. On 2026-12-24 Kristian directed removal of the OCR sidebar in favor of on-canvas highlights plus a compact floating action bar, made window dragging and application-menu installation explicit, and requested shortcut recommendations for Cinnamon.

## Out of scope tracking

The deferred scope above is tracked on GitHub Project #6, in the slice issues for the MVP. Any follow-up discovered during a slice is reported in that slice's issue or handoff, not filed as a new Linear issue.

## Risks and known limits

- Wayland screen capture depends on the Cinnamon compositor screenshot service when available or the standard XDG Screenshot portal; global shortcuts remain controlled by the desktop. Portal permission prompts may appear once on non-Cinnamon desktops. Fractional and mixed-scale monitor layout mapping remains limited; multi-monitor selection is deferred.
- `Shift+Print` conflicts with Linux Mint's built-in area screenshot and Cinnamon can intercept Print keys even after screenshot bindings are cleared; use non-Print shortcuts such as `Ctrl+Alt+S`, or `Super+Shift+S` after releasing Cinnamon's existing menu shortcut.
- Auto-saved screenshots remain unencrypted in the user's Pictures folder until the user deletes them.
- Tesseract accuracy varies; English is the only promised initial language.
- Clipboard ownership after exit depends on a desktop clipboard manager.
- HiDPI evidence requires real hardware; missing hardware is recorded as blocked, not passed. Multi-monitor X11 selection is deferred (not part of 0.1.0) and real-hardware multi-monitor evidence is not claimed.
- Native packages require GTK 4.10 or newer and a compatible glibc baseline; older distributions are unsupported until suitable native packages exist; Flatpak distribution is paused until a Flathub listing exists. Official inclusion in Debian, Ubuntu, Fedora, or Arch archives requires external maintainers and is not promised by SD-11.

## Approval and current state

- Approved by Kristian on 2026-12-22: application name `Snipdraft`, MVP scope, and acceptance criteria.
- Approved by Kristian on 2026-12-24: SD-11 cross-distro native CLI installation with Flatpak fallback; implementation has not started.
- Approved by Kristian on 2026-12-24: SD-12 reference-aligned dark design for the idle window, selection overlay, and editor, with unsupported reference controls omitted.
- Amended by Kristian on 2026-12-24 after Linux Mint testing: OCR sidebar removed in favor of on-canvas highlights plus a compact floating action bar; draggable title bar, menu-visible install target, and `Ctrl+Alt+S` shortcut guidance.
- Approved by Kristian on 2026-12-25: Rust guideline audit follow-ups from `rust-pragmatic-guidelines`, tracked as slices #34 through #42.
- Requested by Kristian on 2026-12-26: selectable annotation colors and an explicit ellipse/oblong annotation shape. Red remains the default; existing annotations keep their stored color; no shape menu is added.
- Requested by Kristian on 2026-12-26: simplify source installation and document the real setup failures in README/Makefile troubleshooting; runtime, shortcut, network, and package metadata stay unchanged.
- Reported by Kristian on 2026-12-26: fix broken icons on Linux Mint 27, stop Snipdraft's own window from appearing in new captures, and make `Ctrl+Alt+S` work when Snipdraft is not running via on-demand Cinnamon shortcut registration with no background daemon.
- Requested by Kristian on 2026-12-27: replace the inert rectangular control on the selection overlay toolbar with a Read Text mode that selects a screen region and runs local OCR on that portion.
- Requested by Kristian on 2026-12-27: increase toolbar and action icons by at least 3 points for visibility (16 px glyphs to 20 px; title-bar app icon 18 px to 22 px).
- Reported by Kristian on 2026-12-27: `sudo make install` was rejected and left the user to run `make install` and enter the sudo password again; accept both invocations while still building with the invoking normal user's toolchain.
- Requested by Kristian on 2026-12-27: allow returning from Read Text to annotation by choosing an annotation tool, and improve OCR readability with local contrast normalization.
- Requested by Kristian on 2026-12-29: add a straight line annotation tool to the editor.
- Directed by Kristian on 2026-12-28: skip multi-monitor selection for 0.1.0 (deferred, not required), treat Linux Mint 27 as the Mint validation target instead of Mint 22, and add a Wayland portal test path that does not require a compositor before the real-session check.
- Directed by Kristian on 2026-12-28: Snipdraft must own the Wayland selection overlay and remain fully functional without any Mint screenshot application. Use the Cinnamon compositor screenshot service as the no-prompt fast path outside Flatpak, with the standard XDG Screenshot portal as fallback; record as Slice 43 / issue #88.
- Directed by Kristian on 2026-12-29: close Slice 39 (#75) and Slice 43 (#88); defer shortcut click-through with the installed package and real non-Cinnamon/Flatpak Wayland portal-session checks as follow-up if needed.
- Directed by Kristian on 2026-12-29: complete the remaining project cards (#76 v0.1.0 release and #85 signed APT repository). SD-11 now records the signed GitHub Pages APT repository for Debian 13+, Ubuntu 24.04+, and Linux Mint 22+ (amd64/arm64), published only from release tags to suite `stable` with a dedicated repository signing key stored only as a GitHub Actions secret.
- Published on 2026-12-29 under that direction: `v0.1.0` tag and GitHub Release with the verified release assets, and the signed APT repository. No other distribution channel was published.
- Repository: https://github.com/kristianism/snipdraft, default branch `main`, initial commit `b5203e7`, MIT license.
- Project board: https://github.com/users/kristianism/projects/6.
- Slices 0 through 7 are implemented: contract, Rust core, X11/portal capture, atomic storage, annotations, GTK selection/editor UI, local OCR, desktop metadata, and Debian packaging.
- SD-11 slices 8 through 12 are implemented: release package workflow and checksums, checksum-verified native installer, Debian/RPM/Arch packages, and Flatpak bundle with explicit `--fallback flatpak`. Slice 13 verification is recorded in `docs/release-handoff.md`: Debian 13 arm64 installer install/uninstall and Debian 12 Flatpak-only fallback passed locally; Linux Mint 27 Cinnamon X11 capture/OCR/privacy/HiDPI/startup evidence is recorded from 2026-12-28, and Mint 27 `.deb` apt install/remove is recorded in `/var/log/apt/history.log` on 2026-12-28 (installed 0.1.0-1 at 22:14:02, removed at 22:39:14). Real non-Cinnamon/Flatpak Wayland portal sessions and daemonless shortcut click-through with the installed package are deferred follow-ups (2026-12-29). Release `v0.1.0` was published on 2026-12-29 (annotated signed tag `v0.1.0` at commit `eb9ffd7`, GitHub Release with verified artifacts and checksums), and the signed APT repository at https://kristianism.github.io/snipdraft/apt was published from the same release tag.
- Slice 43 (#88) implements the Wayland-owned selection overlay: Cinnamon compositor full-desktop capture when available outside Flatpak, standard portal fallback elsewhere, shared selection/crop/editor flow, and removal of the portal/desktop screenshot application dependency. Real Mint 27 Cinnamon Wayland evidence is recorded from 2026-12-28 (compositor capture without `cinnamon-screenshot`, overlay/OCR/copy/save/close saved 1410x640 originals and annotated PNGs, 0 IPv4/IPv6 syscalls, cleanup verified); GNOME/Flatpak Wayland real-session checks are deferred follow-ups (2026-12-29).
- Slice 42 (#85) published the signed GitHub Pages APT repository on 2026-12-29 (workflow run `52465548853`): suite `stable`, component `main`, amd64 and arm64 `snipdraft 0.1.0-1` packages, `InRelease`/`Release.gpg` signed by key fingerprint `F061E20F30E0BE9635AC304E48B0DEA326B5EDBE`; disposable Debian 13 arm64 setup, install, removal, and signature verification passed.
- Slice 40 (#76) published release `v0.1.0` on 2026-12-29 from package workflow run `52465548797` at commit `eb9ffd7`: release asset checksums verified, installer latest and pinned install/uninstall verified in a disposable Debian 13 arm64 container.
- Patch release `v0.1.1` was published on 2026-12-29 from package workflow run `52517287196` at merge commit `37eaa20` (annotated signed tag `v0.1.1`): title-bar drag threshold, OCR quote handling, installer and packaging hardening; the APT repository workflow run `52517287163` deployed `snipdraft 0.1.1-1` for `amd64` and `arm64`, with installer install/uninstall verified in a disposable Debian 13 arm64 container.
- Directed by Kristian on 2026-12-29: remove the Flatpak option for now (Flatpak packaging, release build and smoke jobs, Flatpak bundles from future releases, and the installer `--fallback flatpak` path) and defer Flathub submission until the project has more renown; SD-11 amended. The `v0.1.0` and `v0.1.1` Flatpak bundles remain in those release archives but are no longer offered or supported.
- Real OCR execution, annotation, and save were exercised on the Mint 27 Cinnamon X11 and Wayland sessions. Remaining manual desktop items (non-Cinnamon/Flatpak Wayland interaction and shortcut click-through with the installed package) are deferred follow-ups. SD-12 GTK renders were reviewed under Xvfb; they are development evidence, not real-desktop approval.
- Slice issues: #1 through #8 on `kristianism/snipdraft`. SD-11 packaging slices are issues #19 through #24:
  - #19 Slice 8: release artifact workflow, Debian packages, and checksums.
  - #20 Slice 9: installer core and Debian-family native install.
  - #21 Slice 10: Fedora/openSUSE RPM packages and dnf/zypper install.
  - #22 Slice 11: Arch Linux package, PKGBUILD, and pacman install.
  - #23 Slice 12: Flatpak bundle and installer fallback.
  - #24 Slice 13: cross-distro install verification, README, and release handoff.
- SD-12 reference-design slices are issues #25 through #28:
  - #25 Slice 14: reference dark theme, tokens, and app chrome foundation.
  - #26 Slice 15: idle launch window and shortcut capture overlay.
  - #27 Slice 16: captured editor and OCR panel reference redesign.
  - #28 Slice 17: reference design visual verification and handoff.
- Rust guideline follow-up slices are issues #34 through #42:
  - #34 Slice 20: enforce domain invariants in geometry and annotation types.
  - #35 Slice 21: guard OCR bounds arithmetic and selection hit-testing.
  - #36 Slice 22: unify application error handling and preserve sources.
  - #37 Slice 23: document public modules and define the public API boundary.
  - #38 Slice 24: encapsulate UI controller state and remove Rc/RefCell from public signatures.
  - #39 Slice 25: adopt guideline lint and tooling baseline.
  - #40 Slice 26: replace magic values and unchecked numeric casts.
  - #41 Slice 27: remove global exit state, deduplicate capture flows, and guard OCR request races.
  - #42 Slice 28: refresh Cinnamon application menu after `make install`.
- SD-12 is implemented on main at 8f4ffff and 22bf8a4: shared dark theme and title bar, idle window with New, floating shortcut overlay toolbar, grouped editor toolbar, responsive footer, and omitted-control boundaries. Mint follow-up #30 adds draggable window handles, removes the OCR sidebar in favor of on-canvas selection with a compact floating action bar, documents `Ctrl+Alt+S` shortcut setup, and adds a menu-visible `make install` target. Xvfb renders reviewed for idle 600x330, overlay 1440x900, editor 640x480/1024x768/1100x750/1440x900, and OCR floating bar; real Mint desktop review remains required.

Last reviewed: 2026-12-29 (Line annotation tool added; Slices 39 and 43 closed with residual manual checks deferred as follow-up; SD-11 amended; v0.1.0 and patch release v0.1.1 published with the signed APT repository updated to 0.1.1-1; Flatpak distribution removed and Flathub submission deferred by owner direction).

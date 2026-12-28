# Snipdraft 0.1.0 release handoff

Status: package workflow run `52111698650` on commit `6bd169c` (2026-12-27) passed all jobs: `checks`, `installer-tests`, Debian amd64/arm64, Fedora/openSUSE x86_64 RPMs, Arch x86_64, Flatpak x86_64/aarch64, `smoke-deb` for Ubuntu 24.04/26.04 and Debian 13, both RPM smoke jobs, `smoke-arch`, and both Flatpak smoke jobs. Artifacts were downloaded and the single root `SHA256SUMS` was generated and verified locally with `sha256sum -c`. No GitHub Release, tag, Flathub submission, or package repository publication has been performed. Publication requires Kristian's separate approval.

This document tracks the SD-11 install matrix, SD-09 metadata checks, SD-06 privacy evidence, skipped checks, and the approval gates for the first release. The checksum manifest below is the collected artifact manifest from the green package workflow run; it is recorded for handoff only and does not publish anything.

## Current state (2026-12-27)

Package workflow run [`52111698650`](https://github.com/kristianism/snipdraft/actions/runs/52111698650) on commit `6bd169c` is the current package-level evidence. It includes the new `ubuntu:26.04` Debian smoke row and the `zbus 6.9.0` security update. The earlier run `51746138075` at `55e5137` is retained below as historical evidence. Artifacts are collected locally but no tag or GitHub Release exists (`gh release list` and `gh api .../tags` are empty). See README for the current distribution compatibility matrix, including Flatpak-only guidance for Debian 12 and Ubuntu 22.04 and the non-native RHEL-family status.

Installer dry-run verification on the downloaded `install.sh` resolved Debian `.deb` for Ubuntu 24.04 and Linux Mint 22, Fedora RPM for Fedora 45 x86_64, openSUSE RPM for openSUSE Leap 16.0 x86_64, Arch package for Arch x86_64, and Flatpak for explicit `--fallback flatpak` (tested with Alpine). The unsupported Alpine default fails closed with the exact `--release v0.1.0 --fallback flatpak` guidance.

## Release artifacts

| Target | Artifact pattern | Producer |
| --- | --- | --- |
| Debian / Ubuntu / Linux Mint x86_64 | `snipdraft_0.1.0-1_amd64.deb` | `build-deb` (`cargo deb --locked`) |
| Debian / Ubuntu / Linux Mint arm64 | `snipdraft_0.1.0-1_arm64.deb` | `build-deb` (`cargo deb --locked`) |
| Fedora current x86_64 | `snipdraft-0.1.0-fedora-x86_64.rpm` | `build-rpm` (Fedora 45 container) |
| openSUSE x86_64 | `snipdraft-0.1.0-opensuse-x86_64.rpm` | `build-rpm` (openSUSE Leap 16.0 container) |
| Arch / Manjaro x86_64 | `snipdraft-0.1.0-1-x86_64.pkg.tar.zst` | `build-arch` (Arch container) |
| Flatpak x86_64 | `snipdraft-0.1.0-x86_64.flatpak` | `build-flatpak` |
| Flatpak aarch64 | `snipdraft-0.1.0-aarch64.flatpak` | `build-flatpak` |
| Installer | `install.sh` | copied from `scripts/install.sh` into the Debian artifact set |

Each build job writes a per-job `SHA256SUMS`. Before creating a release, collect every package and `install.sh` into one directory and regenerate a single root manifest matching the installer's lookup contract:

```bash
sha256sum ./*.deb ./*.rpm ./*.pkg.tar.zst ./*.flatpak > SHA256SUMS
```

The Flatpak build jobs also record `runtime.txt`, `sdk.txt`, and `rust-extension.txt` with the pinned GNOME 51 runtime, GNOME 51 SDK (freedesktop 26.08 base), and `rust-stable` 26.08 / Rust 1.100.1 extension versions.

## Release checksum manifest (2026-12-27)

Collected for package workflow run [`52111698650`](https://github.com/kristianism/snipdraft/actions/runs/52111698650) at commit `6bd169c` (green across all jobs). Per-job `SHA256SUMS` files verified, then the single root manifest was generated from `install.sh` and every package and verified with `sha256sum -c`:

```text
9493ac7ac2c88fe4503ea51cc6090e9fca1353e242af98b7c69d032cb9e3b2a5  install.sh
e5f19bfee1a868031a1f56b93cc560a47de8864c12735dad4057d21f8427ad37  snipdraft_0.1.0-1_amd64.deb
8cd66760fbe6a7215830083940682ec359e82b3080d487e737a5fb9e24043c83  snipdraft_0.1.0-1_arm64.deb
26bd62b25eb20c9fb031fd05417854d6c3ad11030ec68355281d713ef2d9a6e4  snipdraft-0.1.0-fedora-x86_64.rpm
e2ce25a42fb5a5265ede0fbdcfb11471534d3fbd28efe28ea05378336bc97b9e  snipdraft-0.1.0-opensuse-x86_64.rpm
2cdfded8e7c0f7709e594c158fe8c0873ad1a2fd7dfe5a41eccae8c00f4c4cb2  snipdraft-0.1.0-1-x86_64.pkg.tar.zst
d02704f6210903d6d46b57a7c4af981aa7ce385e052033217f5e0c3565f07de0  snipdraft-0.1.0-aarch64.flatpak
26d3d73f9554e9f894dee001a2d175995456cb2df64bdfbf6218ecc6ff1bc857  snipdraft-0.1.0-x86_64.flatpak
```

Before publication, confirm this manifest against a final Package workflow run on the owner-approved release commit and verify with `sha256sum -c SHA256SUMS`.

## Historical manifest (2026-12-25 run 51746138075)

Collected for package workflow run [`51746138075`](https://github.com/kristianism/snipdraft/actions/runs/51746138075) at commit `55e5137` (green across all jobs). Kept for history; superseded by the 2026-12-27 manifest above:

```text
9ec8a394b412d09d2ec367b3e05399b121d4a94831c388d4a9db2112d79df3b0  install.sh
1122369b452485c6b6bf8318cc16a43b158f63bba284f06b672d9c1ca01d41dd  snipdraft_0.1.0-1_amd64.deb
a4cef6f2762b719d9fe966a7c8781af43cdfd0d0000832a80c37a7fc41ed1fd3  snipdraft_0.1.0-1_arm64.deb
11be87e5620e45002a38a6b4eeb8e25731a9e774acd9a47ea04c8411d400c7c3  snipdraft-0.1.0-1-x86_64.pkg.tar.zst
c871c70ac7adce47291999510bd3bd1c3d39e2cf75d9c7a6eb4f7e1a7e5f6ba0  snipdraft-0.1.0-aarch64.flatpak
d34e80b744f5c86d31d9824a0ae2903a4281233b62829d63c0defd6ad4e50ef9  snipdraft-0.1.0-fedora-x86_64.rpm
644cb7b8496daec26d19c968ae2ff0f5b03e6aa11293402c233689dd1695a518  snipdraft-0.1.0-opensuse-x86_64.rpm
8b51046b05184fb94526794a9e805d370ef932467012650a09787f03dbb0d481  snipdraft-0.1.0-x86_64.flatpak
```

## Gates

- CI `check`: `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`, `cargo doc --no-deps`, `cargo audit` with Rust 1.100.0.
- Package workflow `checks` runs the same gates before packaging; packaging jobs depend on it.
- Flatpak builds run offline with `--locked --offline` against `packaging/flatpak/cargo-sources.json` generated from `Cargo.lock` and use the SDK's `rust-stable` 26.08 extension (rustc 1.100.1, matching the declared MSRV 1.100).
- No packaging manifest or workflow sets `target-cpu`, `RUSTFLAGS`, or microarchitecture overrides; distributed binaries remain portable.
- `cargo audit` is not installed on the engineering host, so local verification omits it; the CI `checks` job installs and runs it.

## Verification matrix

Recorded evidence is from the engineering container host (aarch64) and package workflow smoke jobs. Every row lists the exact target tested; untested targets are marked blocked rather than claimed.

| Target | Result | Evidence |
| --- | --- | --- |
| Debian 13 arm64 | Pass | Local `cargo deb --locked` checksum `1434328203e7ebb8fcd7384c29cc2147a9870763301eb741b96c57f2618a8e61`; installer `--dry-run` resolved the Debian artifact; installer installed through `apt-get`, `snipdraft --version` printed `snipdraft 0.1.0`, desktop entry, metainfo, and icon were present; `--uninstall` removed the package and `/usr/bin/snipdraft`. |
| Debian 13 x86_64 | Pass | Package workflow `smoke-deb (debian:13)` installed the `.deb` with apt and checked paths/version. |
| Ubuntu 24.04 x86_64 | Pass | Package workflow `smoke-deb (ubuntu:24.04)` installed the `.deb` with apt and checked paths/version. |
| Ubuntu 26.04 x86_64 (GTK 4.22) | Pass | Package workflow `smoke-deb (ubuntu:26.04)` installed the `.deb` with apt and checked paths/version in run `52111698650`. |
| Linux Mint 27 x86_64 (Cinnamon 6.8.7, X11) | Pass (source install and desktop evidence) | KRISTIAN-YOGA, 2026-12-28: Linux Mint 27, kernel `7.0.0-56-generic`, i7-1360P, 16 GB, eDP-1 3200x2000, Cinnamon X11, `snipdraft 0.1.0` installed from source at `/usr/local/bin`. Capture/OCR, privacy trace, HiDPI, startup, and RSS evidence recorded below. The amd64 `.deb` was exercised by the `ubuntu:26.04` package smoke; an apt install/uninstall on Mint 27 itself was not run because the laptop has no non-interactive sudo. |
| Fedora 45 x86_64 (current Fedora) | Pass (package smoke, after fix) | Package workflow `smoke-rpm (fedora:45, fedora)` installed the main `.rpm` with dnf, checked paths, and ran `snipdraft --version`. Verification found `build-rpm.sh` copied debuginfo/debugsource subpackages over the main artifact; fixed by copying only `snipdraft-<version>-*.rpm` and failing if absent. Installer dnf selection is covered by mocked tests; one-line installer execution on a Fedora host remains a manual pre-release check. |
| openSUSE Leap 16.0 x86_64 | Pass (package smoke, after fix) | Package workflow `smoke-rpm (opensuse/leap:16.0, opensuse)` installed the `.rpm` with zypper, checked paths, and ran `snipdraft --version`. Verification found zypper's `--allow-unsigned-rpm` must follow the `install` subcommand; fixed. Installer zypper selection is covered by mocked tests; one-line installer execution on openSUSE remains a manual pre-release check. |
| Arch x86_64 | Pass (package smoke, after fix) | Package workflow `smoke-arch` installs the `.pkg.tar.zst` with `pacman -U --noconfirm` and checks paths/version. Slice verification found `build-arch.sh` omitted the Arch `rust` package (cargo), fixed by installing `rust` and recording `rustc`/`cargo` versions; `PKGBUILD` ran cargo from `$srcdir` instead of the extracted source directory, and its debug subpackage matched the installer suffix alongside the main package. `check`, `build`, and `package` now enter `$pkgname-$pkgver`; `options=('!debug')` and main-package filtering keep only the installable artifact. Installer pacman selection is covered by mocked tests; Arch arm64 is unsupported. |
| Debian 12 arm64 (Flatpak-only: GTK 4.8 < 4.10) | Pass | Local installer `--dry-run`; `--fallback flatpak` verified the bundle checksum and ran `flatpak install --user --noninteractive`; permissions showed no network; `flatpak run --command=snipdraft ... --version` printed `snipdraft 0.1.0`; bundled Tesseract 5.5.2 exposed `eng`; `--uninstall --fallback flatpak` removed the user build. Flatpak 1.16.6 on Debian 12. |
| Real Linux Mint Cinnamon X11 desktop (capture overlay, OCR, privacy trace, startup/RSS, HiDPI) | Pass (scripted and idle checks) | KRISTIAN-YOGA evidence below, 2026-12-28; native shortcut click-through remains manual. |
| Real Wayland portal session | Blocked | Active session is X11; `cinnamon-wayland.desktop` is installed. See "Wayland portal testing" below: the mock-portal tests cover the snipdraft portal protocol path, while a real compositor session needs the laptop session switched to Cinnamon (Wayland). |
| Multi-monitor X11 selection | Deferred (not required for 0.1.0) | Kristian deferred multi-monitor selection on 2026-12-28; the laptop has one output `eDP-1`. INTENT SD-08 was updated accordingly. |

## SD-06 and SD-09 checks

- Flatpak `flatpak info --show-permissions` for the installed bundle showed only `shared=ipc`, `sockets=x11;wayland;fallback-x11`, `devices=dri`, `filesystems=xdg-pictures/Snipdraft:create`, and `TESSDATA_PREFIX=/app/share/tessdata`; no `share=network`, no host/home filesystem access.
- Bundle contents checked: `/app/bin/snipdraft`, desktop entry, AppStream metainfo, app icon, and 15 action icons (at least the 12 required).
- `appstreamcli validate --no-net assets/io.github.kristianism.Snipdraft.metainfo.xml` succeeds; the Flatpak build also ran the host `appstreamcli compose` step successfully after installing `librsvg2-common` and `elfutils`.
- A syscall-level `strace -f -e trace=network` run through interactive capture/annotate/OCR/save/copy/close on the Mint 27 laptop under Xvfb recorded only AF_UNIX sockets and zero IPv4/IPv6 network syscalls (details below). The codebase contains no network client and the Flatpak permissions grant no network.
- **2026-12-28 laptop evidence (KRISTIAN-YOGA):** Linux Mint 27, kernel `7.0.0-56-generic`, Intel i7-1360P, 16 GB RAM, eDP-1 3200x2000 at GDK scale 2 (Xft.dpi 173), X11 Cinnamon session, `snipdraft 0.1.0` installed at `/usr/local/bin` (built 2026-12-28 16:12 +0800), Tesseract 5.5.0. Scripted capture/OCR flows ran under Xvfb `:99` (1600x900) on the laptop with temporary HOME and synthetic desktop; idle measurements ran on real `DISPLAY=:0`.
  - Startup: `snipdraft --version` 10 runs median 24.63 ms (21.06-34.22 ms); idle window visible on 3 launches 286.53 / 423.07 / 384.05 ms; idle VmRSS 125,648 / 125,688 / 125,612 kB.
  - RSS after near-full-screen capture/editor 268,972 kB; with OCR results open 270,168 kB and 272,896 kB on a repeat trace run.
  - Privacy trace (`strace -f -e trace=network -o ... snipdraft capture --region` through Read Text OCR, return to Pen, pen annotation, Copy flattened, Save annotated, Close): **0** lines with AF_INET/AF_INET6/sin_addr/sin6_addr; only 26 AF_UNIX socket lines; saved original and annotated PNGs in temp HOME. Raw trace was retained on the laptop at `/tmp/snipdraft-issue75/network-2026-12-28.trace` (335,868 bytes).
  - HiDPI: GDK_SCALE=1 and GDK_SCALE=2 Xvfb drags of physical (200,150)-(800,550) both saved 600x400 PNG; real laptop GDK scale is 2 (1600x1000 logical over 3200x2000 physical). 125%/150% were not separately tested (X11 integer GDK scaling; Cinnamon fractional scaling disabled).
  - Wayland portal protocol path: `scripts/tests/portal_mock_test.py` ran on the Mint 27 laptop against the installed `/usr/local/bin/snipdraft` 0.1.0 binary under `dbus-run-session` and `xvfb-run` with a mock `org.freedesktop.portal.Screenshot` service. Success response saved a 640x400 PNG with `modal=true` and `interactive=true`; cancellation exited 2 with no file and no error diagnostic; a non-local `https://` URI exited 3 with `invalid portal URI` and no file; an "other" portal error exited 3 with no file. This validates the portal request/response code path, not a real Wayland compositor.
  - Multi-monitor selection is deferred for 0.1.0 (laptop has one output `eDP-1`); a real Wayland portal session remains pending (`cinnamon-wayland.desktop` exists but switching would end the active session).

## Wayland portal testing

Test the layers separately so a failure is localized:

1. **Protocol path without a compositor (implemented, CI):** `make portal-test` (or `python3 scripts/tests/portal_mock_test.py`) runs the real `snipdraft` binary in a private D-Bus session against a mock `org.freedesktop.portal.Screenshot` service. It checks session detection from `XDG_SESSION_TYPE=wayland`, the `modal`/`interactive`/`handle_token` request options, file URI decoding, PNG autosave, cancellation exit 2, invalid URI rejection, and portal error exit 3. It needs Python 3 with `dbus-python` and PyGObject, plus `dbus-run-session` and a display or `xvfb-run`.
2. **Real portal service on the existing Cinnamon X11 session (optional intermediate check):** `SNIPDRAFT_BACKEND=portal snipdraft capture --region` forces the portal path against the session's `xdg-desktop-portal` and Mint's `xapp` backend, which invokes `cinnamon-screenshot` for the interactive area selection. This validates the real portal stack but still runs under X11/XWayland, not a Wayland compositor.
3. **Real Wayland session (required manual evidence):** on the Mint 27 laptop, log out of X11 and choose **Cinnamon (Wayland)** at the LightDM login screen, then log in. From the engineering host over SSH, verify and run:
   ```bash
   loginctl list-sessions
   loginctl show-session <seat0-session-id> -p Type -p Name -p Active
   systemctl --user status xdg-desktop-portal
   gdbus call --session --dest org.freedesktop.portal.Desktop \
     --object-path /org/freedesktop/portal/desktop \
     --method org.freedesktop.DBus.Properties.Get \
     org.freedesktop.portal.Screenshot version
   XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-0 \
     XDG_SESSION_TYPE=wayland DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus \
     GDK_BACKEND=wayland snipdraft capture --region
   ```
   Expect `Type=wayland`, a portal backend owning `org.freedesktop.impl.portal.desktop.xapp`, Cinnamon's own area-selection UI, a saved PNG in `~/Pictures/Snipdraft` sized to the chosen region, and the editor opening with annotation/OCR/copy/save working. Press Escape in the selector to confirm exit 2 with no file. The drag and editor checks need someone at the laptop; SSH can verify logs, session type, portal names, and the saved PNG.
4. **Fallback if Cinnamon Wayland cannot be validated:** boot Ubuntu 26.04 or Fedora 45 GNOME Wayland in a VM or live session on the laptop (qemu-system-x86 is installed), install the matching `.deb` or `.rpm`, and repeat step 3. The invariant is the same: portal request returns a local PNG URI and no network syscalls occur.

## Skips and known gaps

- Linux Mint 22 is no longer the Mint validation target; Linux Mint 27 (Ubuntu 26.04 base) is recorded above. A Mint 27 `.deb` apt install/uninstall is not yet run on the laptop (no non-interactive sudo); package smoke covers `ubuntu:26.04` and `debian:13`.
- Multi-monitor X11 selection is deferred by Kristian for 0.1.0 and is not a release blocker. A real Wayland portal session remains untested (laptop has one X11 output and switching sessions requires a console login); the mock-portal test covers only the snipdraft portal protocol path. Flatpak real-session desktop interaction and immutable-host validation remain manual.
- Flatpak-only desktop with immutable/ostree software (for example Fedora Silverblue) was not run; the Flatpak fallback path was exercised on Debian 12 arm64.
- Flathub, AUR, COPR/OBS, and APT repository publication are out of scope and require separate approval.

## Release approval checklist

- [ ] Kristian approves the `v0.1.0` tag and GitHub Release publication.
- [ ] Final `Package` workflow run on the approved commit passes `checks`, `build-deb`, `build-rpm`, `build-arch`, `build-flatpak`, and all smoke jobs (candidate run `52111698650` at `6bd169c` passed; re-run required only if the release commit changes).
- [x] Manual Linux Mint 27 x86_64 Cinnamon X11 check passes and is recorded (2026-12-28 source install and run evidence above; Mint 27 `.deb` apt install pending).
- [ ] Manual desktop capture/annotation/OCR/copy/close and shortcut check passes on a Wayland portal session (Cinnamon X11 evidence recorded).
- [x] Combine per-job checksums into one root `SHA256SUMS` and verify every entry with `sha256sum -c SHA256SUMS` (2026-12-27, run `52111698650`).
- [x] Confirm no release, tag, or package repository artifact has been published before approval (2026-12-27 checks were empty).

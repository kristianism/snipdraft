# Snipdraft 0.1.0 release handoff

Status: package workflow run `51746138075` on commit `55e5137` passed all jobs (checks, installer tests, Debian amd64/arm64, Fedora/openSUSE RPM, Arch, Flatpak x86_64/aarch64, and every smoke job); local Debian 13 arm64 installer and Debian 12 Flatpak-only checks passed. No GitHub Release, tag, Flathub submission, or package repository publication has been performed. Publication requires Kristian's separate approval.

This document tracks the SD-11 install matrix, SD-09 metadata checks, SD-06 privacy evidence, skipped checks, and the approval gates for the first release. The checksum manifest below is the collected artifact manifest from the green package workflow run; it is recorded for handoff only and does not publish anything.

## Current state (2026-12-27)

The latest package-level evidence remains run `51746138075` at commit `55e5137`. After that run, slices 29 through 33 and the documentation cleanup changed application source and `Cargo.lock`; packaging files and `scripts/install.sh` are unchanged. The manifest below is historical until a fresh Package workflow run on the final release-candidate commit replaces it; that rerun also covers the new `ubuntu:26.04` Debian smoke row. See README for the current distribution compatibility matrix, including Flatpak-only guidance for Debian 12 and Ubuntu 22.04 and the non-native RHEL-family status.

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

## Release checksum manifest

Collected for package workflow run [`51746138075`](https://github.com/kristianism/snipdraft/actions/runs/51746138075) at commit `55e5137` (green across all jobs). Artifact files are SHA-256 checksums of the exact workflow artifacts:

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

Before publication, re-run the package workflow on the approved release commit, place `install.sh` and all packages in one directory, regenerate `SHA256SUMS` with `sha256sum * > SHA256SUMS`, and verify with `sha256sum -c SHA256SUMS`.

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
| Linux Mint 22 x86_64 | Blocked | No x86_64 host or emulation is available to the engineering profile, and Linux Mint has no official arm64 container image. Requires a manual Mint 22 x86_64 check before release; not marked pass. |
| Fedora 45 x86_64 (current Fedora) | Pass (package smoke, after fix) | Package workflow `smoke-rpm (fedora:45, fedora)` installed the main `.rpm` with dnf, checked paths, and ran `snipdraft --version`. Verification found `build-rpm.sh` copied debuginfo/debugsource subpackages over the main artifact; fixed by copying only `snipdraft-<version>-*.rpm` and failing if absent. Installer dnf selection is covered by mocked tests; one-line installer execution on a Fedora host remains a manual pre-release check. |
| openSUSE Leap 16.0 x86_64 | Pass (package smoke, after fix) | Package workflow `smoke-rpm (opensuse/leap:16.0, opensuse)` installed the `.rpm` with zypper, checked paths, and ran `snipdraft --version`. Verification found zypper's `--allow-unsigned-rpm` must follow the `install` subcommand; fixed. Installer zypper selection is covered by mocked tests; one-line installer execution on openSUSE remains a manual pre-release check. |
| Arch x86_64 | Pass (package smoke, after fix) | Package workflow `smoke-arch` installs the `.pkg.tar.zst` with `pacman -U --noconfirm` and checks paths/version. Slice verification found `build-arch.sh` omitted the Arch `rust` package (cargo), fixed by installing `rust` and recording `rustc`/`cargo` versions; `PKGBUILD` ran cargo from `$srcdir` instead of the extracted source directory, and its debug subpackage matched the installer suffix alongside the main package. `check`, `build`, and `package` now enter `$pkgname-$pkgver`; `options=('!debug')` and main-package filtering keep only the installable artifact. Installer pacman selection is covered by mocked tests; Arch arm64 is unsupported. |
| Debian 12 arm64 (Flatpak-only: GTK 4.8 < 4.10) | Pass | Local installer `--dry-run`; `--fallback flatpak` verified the bundle checksum and ran `flatpak install --user --noninteractive`; permissions showed no network; `flatpak run --command=snipdraft ... --version` printed `snipdraft 0.1.0`; bundled Tesseract 5.5.2 exposed `eng`; `--uninstall --fallback flatpak` removed the user build. Flatpak 1.16.6 on Debian 12. |
| Real Linux Mint Cinnamon desktop (shortcut, capture overlay, Wayland portal, network trace) | Blocked | Requires a real desktop session. Shortcut steps are documented for Cinnamon, GNOME, KDE Plasma, XFCE, MATE, and Budgie with `Ctrl+Alt+S`; no shortcut settings are mutated by Snipdraft. |

## SD-06 and SD-09 checks

- Flatpak `flatpak info --show-permissions` for the installed bundle showed only `shared=ipc`, `sockets=x11;wayland;fallback-x11`, `devices=dri`, `filesystems=xdg-pictures/Snipdraft:create`, and `TESSDATA_PREFIX=/app/share/tessdata`; no `share=network`, no host/home filesystem access.
- Bundle contents checked: `/app/bin/snipdraft`, desktop entry, AppStream metainfo, app icon, and 15 action icons (at least the 12 required).
- `appstreamcli validate --no-net assets/io.github.kristianism.Snipdraft.metainfo.xml` succeeds; the Flatpak build also ran the host `appstreamcli compose` step successfully after installing `librsvg2-common` and `elfutils`.
- A syscall-level `strace -f -e trace=network` during interactive capture/annotate/OCR/save/copy/close was not run because those actions need a real display session; record as a remaining manual evidence gap. The codebase contains no network client and the Flatpak permissions grant no network.

## Skips and known gaps

- Real Mint 22 x86_64 installer run, real desktop capture/OCR/annotation interaction, global shortcut execution, HiDPI multi-monitor verification, and syscall network trace remain manual checks.
- Flatpak-only desktop with immutable/ostree software (for example Fedora Silverblue) was not run; the Flatpak fallback path was exercised on Debian 12 arm64.
- Flathub, AUR, COPR/OBS, and APT repository publication are out of scope and require separate approval.

## Release approval checklist (all unchecked)

- [ ] Kristian approves the `v0.1.0` tag and GitHub Release publication.
- [ ] Final `Package` workflow run on the approved commit passes `checks`, `build-deb`, `build-rpm`, `build-arch`, `build-flatpak`, and all smoke jobs.
- [ ] Manual Linux Mint 22 x86_64 check passes and is recorded.
- [ ] Manual desktop capture/annotation/OCR/copy/close and shortcut check passes on Cinnamon X11 and a Wayland portal session.
- [ ] Combine per-job checksums into one root `SHA256SUMS` and verify every entry with `sha256sum -c SHA256SUMS`.
- [ ] Confirm no release, tag, or package repository artifact has been published before approval.

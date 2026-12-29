# Snipdraft release handoff

Status: `v0.1.0` is published (2026-12-29). Tag `v0.1.0` points at commit `eb9ffd7`; package workflow run [`52465548797`](https://github.com/kristianism/snipdraft/actions/runs/52465548797) passed every job (`checks`, `installer-tests`, Debian amd64/arm64, Fedora/openSUSE x86_64 RPMs, Arch x86_64, Flatpak x86_64/aarch64, all Debian/RPM/Arch/Flatpak smoke jobs). The GitHub Release carries `install.sh`, `SHA256SUMS`, both `.deb`s, both RPMs, the Arch package, and both Flatpak bundles; every asset URL was checked and re-downloaded checksums verified. The signed APT repository workflow run [`52465548853`](https://github.com/kristianism/snipdraft/actions/runs/52465548853) deployed the signed repository to GitHub Pages on the same tag. Flathub, AUR, COPR/OBS, and official distro archives were not published.

This document tracks the SD-11 install matrix, SD-09 metadata checks, SD-06 privacy evidence, skipped checks, and the approval gates for the first release. The checksum manifest below is the collected artifact manifest from the green package workflow run; it is recorded for handoff only and does not publish anything.

## Current state: 0.1.1 (2026-12-29)

Release [`v0.1.1`](https://github.com/kristianism/snipdraft/releases/tag/v0.1.1) is public (annotated signed tag `v0.1.1` at commit `37eaa20`). Package workflow run [`52517287196`](https://github.com/kristianism/snipdraft/actions/runs/52517287196) passed every job (`checks`, `installer-tests`, Debian amd64/arm64, Fedora 45 and openSUSE Leap 16.0 x86_64 RPMs, Arch x86_64, Flatpak x86_64/aarch64, `smoke-deb` for Ubuntu 24.04/26.04 and Debian 13, `smoke-rpm`, `smoke-arch`, and both `smoke-flatpak`). The GitHub Release carries `install.sh`, `SHA256SUMS`, both `.deb`s, both RPMs, the Arch package, and both Flatpak bundles; all 9 asset URLs returned HTTP 200, and a fresh `gh release download v0.1.1` verified with `sha256sum -c SHA256SUMS`. The signed APT repository workflow run [`52517287163`](https://github.com/kristianism/snipdraft/actions/runs/52517287163) deployed `snipdraft_0.1.1-1` for `amd64` and `arm64` to GitHub Pages; `InRelease` verified with the committed keyring (`F061E20F30E0BE9635AC304E48B0DEA326B5EDBE`), the published `Packages` indexes list `0.1.1-1`, and both `.deb` SHA-256 values match the release assets. In a disposable Debian 13 arm64 container, `releases/latest/download/install.sh` installed `snipdraft 0.1.1-1` (`snipdraft --version` printed `snipdraft 0.1.1`), and `--uninstall` removed the package and `/usr/bin/snipdraft`; `install.sh --dry-run` on Debian 13 arm64 resolved latest to the `v0.1.1` checksum manifest.

### 0.1.1 checksum manifest (package workflow run 52517287196)

```text
60e8983c7be9a46cc0bc07cbfb336656154093eee3c7d4939734ddc74f1bdccf  install.sh
866d45589c15e6cb8edef51c2af89ea0795d4597676a6b078dee9a25362790f5  snipdraft_0.1.1-1_amd64.deb
450c6ea7bfe4176a5942d6237c564926c0a839530eb9abf730375f93417dcc7a  snipdraft_0.1.1-1_arm64.deb
626147cf60fe40235b9b352b679a635fae29f268ad02331d3c48d6720880c9c8  snipdraft-0.1.1-fedora-x86_64.rpm
c1b02287c68d97ca26baaf691e0956cae74f443be044d01b74e83b4c5e786895  snipdraft-0.1.1-opensuse-x86_64.rpm
bba31b4f4528706e05eda78dc249bfa843c66236012fa7bc3d4bc7e6d93779e4  snipdraft-0.1.1-1-x86_64.pkg.tar.zst
f7c5cbfa5d347444e6536fb528fa81fba4efda3e7ee65a6ca70e731c5f0771a0  snipdraft-0.1.1-aarch64.flatpak
df45be8f0d5a430651484fc70045798cda194b8b9944f2f777a6bd5035ac24b4  snipdraft-0.1.1-x86_64.flatpak
```

The signed APT repository publishes `snipdraft_0.1.1-1_amd64.deb` (SHA-256 `866d4558...`) and `snipdraft_0.1.1-1_arm64.deb` (SHA-256 `450c6ea7...`), matching the release artifacts.

## 0.1.0 release state (2026-12-29, historical)

Release [`v0.1.0`](https://github.com/kristianism/snipdraft/releases/tag/v0.1.0) is public (annotated signed tag `v0.1.0`, commit `eb9ffd7`). Package workflow run [`52465548797`](https://github.com/kristianism/snipdraft/actions/runs/52465548797) on the tag passed all jobs, including `smoke-deb` for Ubuntu 24.04/26.04 and Debian 13, both RPM smoke jobs, `smoke-arch`, and both Flatpak smoke jobs. Artifacts were downloaded from that run, combined into one root `SHA256SUMS`, verified with `sha256sum -c`, and uploaded with the release. Every release asset URL returned HTTP 200, and a fresh `gh release download v0.1.0` verified with `sha256sum -c SHA256SUMS`.

The signed APT repository is live at `https://kristianism.github.io/snipdraft/apt` (suite `stable`, component `main`, architectures `amd64` and `arm64`) from APT repository workflow run [`52465548853`](https://github.com/kristianism/snipdraft/actions/runs/52465548853). Its `InRelease` verifies with the committed keyring (`F061E20F30E0BE9635AC304E48B0DEA326B5EDBE`), and the published Packages indexes list `snipdraft 0.1.0-1` for both architectures. The published `.deb` SHA-256 values match the GitHub Release assets.

Installer verification: `install.sh --dry-run` resolved latest and `--release v0.1.0` on Debian 13 arm64; in a disposable Debian 13 arm64 container, `releases/latest/download/install.sh` installed `snipdraft 0.1.0-1` (`snipdraft --version` printed `snipdraft 0.1.0`), `--uninstall` removed it, pinned `--release v0.1.0` installed and verified again, and `--uninstall` removed it again.

Published APT verification: in a disposable Debian 13 arm64 container as a normal user, the helper from `https://kristianism.github.io/snipdraft/apt/install-apt-repo.sh` installed the keyring and signed source, `apt-get install snipdraft` installed `0.1.0-1`, `apt-cache policy snipdraft` showed `500 https://kristianism.github.io/snipdraft/apt stable/main arm64 Packages`, `snipdraft --version` printed `snipdraft 0.1.0`, `--remove` deleted the repository files, and `apt-get remove snipdraft` removed the package.

The earlier package run `52111698650` at `6bd169c` (2026-12-27) and run `51746138075` at `55e5137` are retained below as historical evidence. Linux Mint 27 desktop and Cinnamon Wayland evidence below is unchanged; multi-monitor selection and real non-Cinnamon/Flatpak Wayland interactions remain deferred follow-ups.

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

## Release checksum manifest (2026-12-29, v0.1.0)

Collected for package workflow run [`52465548797`](https://github.com/kristianism/snipdraft/actions/runs/52465548797) on tag `v0.1.0` at commit `eb9ffd7` (all jobs green). Artifacts were downloaded, the root manifest was generated from `install.sh` and every release package, verified locally with `sha256sum -c`, uploaded to the GitHub Release, then re-downloaded from the release and verified again:

```text
d55745704526b7ba94dcc62956c2895814532517eff28cd93f25bc9ab6942773  install.sh
68e6d7804c6e3e7ae4cb01c22ba99ddda3d5497355dcb804287d6bdfde75ee3a  snipdraft_0.1.0-1_amd64.deb
41b67f3b39b2263339249cac5f521f8add11096c06e14763bfae53e0e2142d70  snipdraft_0.1.0-1_arm64.deb
cbfb3ad7f1b4bcec98852d743fbc6332d54e5b9a5681694ad6bea35b6ebb0618  snipdraft-0.1.0-fedora-x86_64.rpm
c8591943146984b3b8794a9d423d342ab945b018a877d8ca9d5f7b5a5457b140  snipdraft-0.1.0-opensuse-x86_64.rpm
c73967d5d030ed4b919536727ea1cb86f79ff07fc76255cb5c5b470385b800ba  snipdraft-0.1.0-1-x86_64.pkg.tar.zst
113cf88633646deae63cafa5275522d02906f1596c66de5bd793e57825ac4f07  snipdraft-0.1.0-aarch64.flatpak
b7184ad6a338a72d4f657193e0333643319167a37f8990f0cdcece18ad97fbe5  snipdraft-0.1.0-x86_64.flatpak
```

The signed APT repository publishes `snipdraft_0.1.0-1_amd64.deb` (SHA-256 `68e6d780...`) and `snipdraft_0.1.0-1_arm64.deb` (SHA-256 `41b67f3b...`), matching the release artifacts.

## Historical manifest (2026-12-27 run 52111698650)

Collected for package workflow run `52111698650` at commit `6bd169c` before publication; superseded by the v0.1.0 release manifest above. Per-job `SHA256SUMS` files verified, then the single root manifest was generated from `install.sh` and every package and verified with `sha256sum -c`:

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
- `apt-repo.yml` runs the same Rust checks plus the APT helper and repository tooling tests before building Debian packages for amd64/arm64; the publish job requires the `APT_SIGNING_KEY` secret and a `github-pages` environment that permits `v*` tag deployments.

## Verification matrix

Recorded evidence is from the engineering container host (aarch64) and package workflow smoke jobs. Every row lists the exact target tested; untested targets are marked blocked rather than claimed.

| Target | Result | Evidence |
| --- | --- | --- |
| Debian 13 arm64 | Pass | Local `cargo deb --locked` checksum `1434328203e7ebb8fcd7384c29cc2147a9870763301eb741b96c57f2618a8e61`; installer `--dry-run` resolved the Debian artifact; installer installed through `apt-get`, `snipdraft --version` printed `snipdraft 0.1.0`, desktop entry, metainfo, and icon were present; `--uninstall` removed the package and `/usr/bin/snipdraft`. |
| Debian 13 x86_64 | Pass | Package workflow `smoke-deb (debian:13)` installed the `.deb` with apt and checked paths/version. |
| Ubuntu 24.04 x86_64 | Pass | Package workflow `smoke-deb (ubuntu:24.04)` installed the `.deb` with apt and checked paths/version. |
| Ubuntu 26.04 x86_64 (GTK 4.22) | Pass | Package workflow `smoke-deb (ubuntu:26.04)` installed the `.deb` with apt and checked paths/version in run `52111698650`. |
| Linux Mint 27 x86_64 (Cinnamon 6.8.7, X11) | Pass (source install, apt install/remove, and desktop evidence) | KRISTIAN-YOGA, 2026-12-28: Linux Mint 27, kernel `7.0.0-56-generic`, i7-1360P, 16 GB, eDP-1 3200x2000, Cinnamon X11, `snipdraft 0.1.0` installed from source at `/usr/local/bin`. Capture/OCR, privacy trace, HiDPI, startup, and RSS evidence recorded below. The amd64 `.deb` was also installed with `apt install -y /tmp/snipdraft_0.1.0-1_amd64.deb` at 22:14:02 and removed with `apt remove -y snipdraft` at 22:39:14 on 2026-12-28, confirmed in `/var/log/apt/history.log`; package smoke also covers Ubuntu 26.04 and Debian 13. |
| Fedora 45 x86_64 (current Fedora) | Pass (package smoke, after fix) | Package workflow `smoke-rpm (fedora:45, fedora)` installed the main `.rpm` with dnf, checked paths, and ran `snipdraft --version`. Verification found `build-rpm.sh` copied debuginfo/debugsource subpackages over the main artifact; fixed by copying only `snipdraft-<version>-*.rpm` and failing if absent. Installer dnf selection is covered by mocked tests; one-line installer execution on a Fedora host remains a manual pre-release check. |
| openSUSE Leap 16.0 x86_64 | Pass (package smoke, after fix) | Package workflow `smoke-rpm (opensuse/leap:16.0, opensuse)` installed the `.rpm` with zypper, checked paths, and ran `snipdraft --version`. Verification found zypper's `--allow-unsigned-rpm` must follow the `install` subcommand; fixed. Installer zypper selection is covered by mocked tests; one-line installer execution on openSUSE remains a manual pre-release check. |
| Arch x86_64 | Pass (package smoke, after fix) | Package workflow `smoke-arch` installs the `.pkg.tar.zst` with `pacman -U --noconfirm` and checks paths/version. Slice verification found `build-arch.sh` omitted the Arch `rust` package (cargo), fixed by installing `rust` and recording `rustc`/`cargo` versions; `PKGBUILD` ran cargo from `$srcdir` instead of the extracted source directory, and its debug subpackage matched the installer suffix alongside the main package. `check`, `build`, and `package` now enter `$pkgname-$pkgver`; `options=('!debug')` and main-package filtering keep only the installable artifact. Installer pacman selection is covered by mocked tests; Arch arm64 is unsupported. |
| Debian 12 arm64 (Flatpak-only: GTK 4.8 < 4.10) | Pass | Local installer `--dry-run`; `--fallback flatpak` verified the bundle checksum and ran `flatpak install --user --noninteractive`; permissions showed no network; `flatpak run --command=snipdraft ... --version` printed `snipdraft 0.1.0`; bundled Tesseract 5.5.2 exposed `eng`; `--uninstall --fallback flatpak` removed the user build. Flatpak 1.16.6 on Debian 12. |
| Real Linux Mint Cinnamon X11 desktop (capture overlay, OCR, privacy trace, startup/RSS, HiDPI) | Pass (scripted and idle checks) | KRISTIAN-YOGA evidence below, 2026-12-28; native shortcut click-through remains manual. |
| Real Mint 27 Cinnamon Wayland desktop (compositor capture, Snipdraft selection overlay, OCR, network trace) | Pass (capture, selection, editor, privacy trace) | KRISTIAN-YOGA, 2026-12-28: Cinnamon (Wayland) session, `Type=wayland`, `org.cinnamon.Screenshot` owned by `/usr/bin/cinnamon --replace`; branch build captured through the compositor with no `cinnamon-screenshot` process and no portal permission entry; overlay drag saved original and annotated PNGs both `1410x640`; network trace had 0 IPv4/IPv6 and 15 AF_UNIX lines. Shortcut click-through with the installed `.deb` and GNOME Wayland/Flatpak Wayland sessions were deferred as follow-up checks on 2026-12-29. |
| Real Wayland portal fallback (non-Cinnamon desktop or Flatpak) | Deferred follow-up | The standard non-interactive portal path is covered by mock D-Bus tests; real GNOME Wayland and Flatpak session checks are deferred as follow-ups (2026-12-29). |
| Multi-monitor X11 selection | Deferred (not required for 0.1.0) | Kristian deferred multi-monitor selection on 2026-12-28; the laptop has one output `eDP-1`. INTENT SD-08 was updated accordingly. |
| Published v0.1.0 GitHub Release | Pass | Tag `v0.1.0` at `eb9ffd7`; Package run `52465548797` green; 9 assets uploaded, all URLs HTTP 200, release `SHA256SUMS` downloaded and verified; disposable Debian 13 arm64 latest and pinned installs and uninstalls passed (2026-12-29). |
| Published signed APT repository | Pass | APT repository run `52465548853`; `InRelease` verified against the committed keyring `F061E20F30E0BE9635AC304E48B0DEA326B5EDBE`; amd64/arm64 Packages list `0.1.0-1`; disposable Debian 13 arm64 helper setup, apt install, `apt-cache policy`, `--remove`, and apt removal passed (2026-12-29). |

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
  - Wayland mock D-Bus capture tests (`scripts/tests/portal_mock_test.py`, 7 scenarios) ran on the Mint 27 laptop against the branch binary extracted from the amd64 `.deb` artifact under `dbus-run-session` and `xvfb-run`: portal success sent `modal=true`, `interactive=false`, no `target`; a version 3 portal still received no `target`; cancel exited 2; non-local URI exited 3; portal "other" error exited 3; Cinnamon compositor success captured through `org.cinnamon.Screenshot` without calling the portal; Cinnamon failure fell back to the portal; portal source PNG and Cinnamon temp PNG cleanup both verified.
  - Real Cinnamon Wayland session (2026-12-28, KRISTIAN-YOGA): seat0 session 73 was `Type=wayland`, `WAYLAND_DISPLAY=wayland-0`, `XDG_CURRENT_DESKTOP=X-Cinnamon`, portal front-end Screenshot version 2 with `xapp` backend version 3, and `org.cinnamon.Screenshot` owned by `/usr/bin/cinnamon --replace`. A capture launched with the branch binary under `strace -f -e trace=network` used the compositor path: no `cinnamon-screenshot` application process, no portal permission-store entry, and no leftover `Pictures/Screenshot from ...png`. The Snipdraft selection overlay accepted a drag and saved `snipdraft-20261228-233611-324-00.png` (1410x640, SHA-256 `88a2de56...`); pen/Read Text/Copy/Save annotated/Close produced `snipdraft-20261228-233646-208-00-annotated.png` (1410x640, SHA-256 `454fa7dc...`). Trace `/tmp/snipdraft-wayland-network.trace` had 5506 lines, 0 lines with AF_INET/AF_INET6/sin_addr/sin6_addr, and 15 AF_UNIX lines. The selection-overlay icons were slightly soft because the Cinnamon Wayland session uses fractional scale 1.6 (`2560x1600` physical over `1600x1000` logical) while GDK reports scale 2; this is recorded as a session scaling limitation.
  - Multi-monitor selection remains deferred for 0.1.0 (laptop has one output `eDP-1`); GNOME Wayland and Flatpak Wayland sessions remain pending manual verification.

## Wayland portal testing

Test the layers separately so a failure is localized:

1. **Mock D-Bus capture test (implemented, CI):** `make portal-test` (or `python3 scripts/tests/portal_mock_test.py`) runs the real `snipdraft` binary in a private D-Bus session against mock `org.cinnamon.Screenshot` and `org.freedesktop.portal.Screenshot` services. It checks Cinnamon vs portal source selection, `modal=true`/`interactive=false`/no `target`, `handle_token`, URI decoding, cancellation exit 2, invalid URI exit 3, portal error exit 3, Cinnamon-failure fallback, and source-file cleanup. It needs Python 3 with `dbus-python` and PyGObject, plus `dbus-run-session` and a display or `xvfb-run`.
2. **Real Mint 27 Cinnamon Wayland session:** log into **Cinnamon (Wayland)** on the laptop. Verify `loginctl` shows `Type=wayland` and `org.cinnamon.Screenshot` is owned:
   ```bash
   XDG_RUNTIME_DIR=/run/user/1000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus \
     gdbus call --session --dest org.freedesktop.DBus \
     --object-path /org/freedesktop/DBus \
     --method org.freedesktop.DBus.NameHasOwner org.cinnamon.Screenshot
   XDG_RUNTIME_DIR=/run/user/1000 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus \
     WAYLAND_DISPLAY=wayland-0 XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=X-Cinnamon \
     GDK_BACKEND=wayland snipdraft capture --region
   ```
   Expect Snipdraft's own selection overlay (dimmed desktop, Snip / Read Text / Cancel toolbar, pixel label), no `cinnamon-screenshot` process or Mint screenshot app, no portal permission dialog, a cropped PNG in `~/Pictures/Snipdraft`, and no extra `~/Pictures/Screenshot from ...png`. Escape exits 2 with no file. Fractional scaling 1.6 can make icon edges slightly soft.
3. **Standard portal fallback (GNOME Wayland on Ubuntu 26.04/Fedora 45 VM or Flatpak):** run the same `snipdraft capture --region`; expect a one-time XDG access permission dialog where required, then Snipdraft's own selection overlay and the same save/editor/OCR flow. Flatpak must never call `org.cinnamon.Screenshot`.

## Skips and known gaps

- Linux Mint 22 is no longer the Mint validation target; Linux Mint 27 (Ubuntu 26.04 base) is recorded above. Mint 27 `.deb` apt install and remove were confirmed on 2026-12-28 in `/var/log/apt/history.log` (installed `0.1.0-1` at 22:14:02, removed at 22:39:14); package smoke also covers `ubuntu:26.04` and `debian:13`.
- Multi-monitor X11 and Wayland selection is deferred by Kristian for 0.1.0 and is not a release blocker. Cinnamon Wayland capture/selection/editor evidence is recorded above; shortcut click-through with the installed `.deb`, a GNOME Wayland VM, and Flatpak Wayland desktop interaction are deferred follow-up checks (2026-12-29). Selection-overlay icon edges appear slightly soft under Cinnamon Wayland fractional scale 1.6 while GDK reports scale 2.
- Flatpak-only desktop with immutable/ostree software (for example Fedora Silverblue) was not run; the Flatpak fallback path was exercised on Debian 12 arm64.
- Flathub, AUR, COPR/OBS, and official distro archive inclusion are out of scope and require separate approval. The signed APT repository was approved as Slice 42 (#85) and published on 2026-12-29.

## Release approval checklist

- [x] Kristian approved the `v0.1.0` tag and GitHub Release publication (directed completion of the remaining project cards on 2026-12-29).
- [x] Final `Package` workflow run on the approved commit passes `checks`, `build-deb`, `build-rpm`, `build-arch`, `build-flatpak`, and all smoke jobs (run `52465548797` at `eb9ffd7`, 2026-12-29; all green).
- [x] Manual Linux Mint 27 x86_64 Cinnamon X11 check passes and is recorded (2026-12-28 source install and run evidence above; Mint 27 `.deb` apt install/remove confirmed in apt history).
- [x] Manual desktop capture/annotation/OCR/copy/close and shortcut check passes on a Wayland session (Cinnamon Wayland capture/OCR/editor pass recorded 2026-12-28; shortcut click-through and GNOME/Flatpak Wayland sessions deferred as follow-ups on 2026-12-29).
- [x] Combine per-job checksums into one root `SHA256SUMS` and verify every entry with `sha256sum -c SHA256SUMS` (2026-12-29, run `52465548797`; re-verified after release download).
- [x] Confirm no release, tag, or package repository artifact existed before approval and no older tag/release exists (`git ls-remote --tags` and `gh release list` showed only `v0.1.0` on 2026-12-29).
- [x] Verify every release asset URL and checksum; test `install.sh` latest and `--release v0.1.0` dry-run and disposable install/uninstall (2026-12-29, Debian 13 arm64).
- [x] Publish the signed APT repository (Slice 42 / #85) and verify its signature and disposable install/remove (2026-12-29, run `52465548853`).

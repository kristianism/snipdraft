# Snipdraft

Snipdraft is a native Linux screenshot tool for capturing a screen region, saving it locally, making simple annotations, and reading text locally with OCR. It is designed for Linux Mint Cinnamon on X11 first, with Wayland capture through the XDG Desktop Portal.

## Project status

This repository is at the Slice 0 baseline. It contains the contract, Rust package manifest, dependency set, and CI workflow; capture, editor, OCR, packaging, and shortcut integration are tracked in GitHub issues #2 through #8 and on Project #6.

- Project board: https://github.com/users/kristianism/projects/6
- Issue #1: Slice 0 repository contract and build baseline

## Development requirements

- Rust 1.100 or newer (`rustc --version` tested with 1.100.1)
- Debian/Ubuntu development packages: `build-essential pkg-config libgtk-4-dev libcairo2-dev`
- For later slices: `tesseract-ocr tesseract-ocr-eng xvfb xauth lintian desktop-file-utils appstream strace xdotool`

## Build and check

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
make check
```

`make check` is the declared verification-gate target. It runs formatting, lint, and tests.

## Planned invocation

```bash
snipdraft capture --region
```

The planned default save folder is `${XDG_PICTURES_DIR:-$HOME/Pictures}/Snipdraft`. Nothing is uploaded, and the application is designed to leave no process running after exit.

## Privacy

Snipdraft is local-first: capture, annotation, OCR, and save are designed to run on the device with no account, telemetry, or network upload. See `SECURITY.md` for reporting guidance.

## License

MIT. See `LICENSE`.

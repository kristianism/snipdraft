# Contributing to Snipdraft

## Before opening a change

- Read `INTENT.md`, `PRODUCT.md`, `DESIGN.md`, and the relevant issue on GitHub Project #6.
- Check for an existing branch or PR for the same slice.
- Keep the approved identifiers (`Snipdraft`, `snipdraft`, `io.github.kristianism.Snipdraft`) consistent.

## Development flow

1. Branch from current `main`, for example `feat/slice-1-core`.
2. Follow TDD for behavior changes: add the named failing test, confirm the intended failure, implement minimally, then make the check pass.
3. Do not add runtime networking, telemetry, cloud OCR, or background daemons.
4. Run `make check` and `cargo build --release` before committing.
5. Stage intended files and run the profile verification gate. Do not bypass it.
6. Open a PR that links the slice issue and lists the commands actually run, evidence, skipped checks, and risks.

## Tests and fixtures

Use synthetic images, TSV fixtures, and temp directories. Do not commit real screenshots or personal data. Manual desktop checks are required for GUI behavior and must state whether the check ran on X11, Wayland, or was blocked.

## Commit style

Use conventional commits, for example `feat(capture): add X11 root capture` or `chore(repo): establish slice 0 baseline`.

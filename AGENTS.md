# Repository instructions for Snipdraft

## Start here

Read `INTENT.md`, `PRODUCT.md`, and `DESIGN.md` before changing behavior. The live slice board is GitHub Project #6 for `kristianism/snipdraft`; slice issues #1 through #8 are the execution cards. Do not change the approved name, application ID, default save directory, OCR language scope, or visual direction without Kristian's explicit decision.

## Commands

```bash
# Formatting, lint, and tests (also the declared verify-gate target)
make check

# Individual checks
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release

# X11 capture tests when that test exists
xvfb-run -a -s "-screen 0 800x600x24" cargo test --all-features -- --ignored
```

The engineering profile verification gate is:

```bash
/home/mkmpios/.hermes/profiles/software-engineering/bin/verify-gate.sh
```

Stage changes before running the gate. Run it again after a commit before pushing, opening a PR, or merging.

## Working rules

- Work one slice issue at a time from `main` in a dedicated branch; keep unrelated changes out.
- Use vertical TDD: write the named failing test, confirm the intended failure, implement the minimum change, rerun the test, then run the full suite.
- Keep runtime behavior local. No HTTP client, telemetry, analytics, updater, account, or cloud OCR; SD-06 is binding.
- Do not commit personal screenshots, credentials, or system secrets. Use synthetic fixtures in tests.
- Keep the single-instance GTK application ID and all desktop identifiers synchronized with `io.github.kristianism.Snipdraft`.
- Do not add a resident daemon, autostart entry, or automatic shortcut mutation.
- Do not merge, release, tag, install system-wide, or publish to a store without separate approval.
- Report real commands, results, skipped checks, and blocked hardware checks honestly in the issue and PR.

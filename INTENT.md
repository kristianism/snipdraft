# Snipdraft intent

## Purpose

Snipdraft is a native Linux screenshot utility that captures a selected screen region, saves it locally, lets the user mark it up, and can read text from the image with local OCR. It must feel like a built-in desktop tool: fast to launch, keyboard-first, and quiet when idle.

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
- No compositor-specific Wayland screencopy implementation.
- No promise of identical selection UI across X11 and Wayland.
- No screen recording, delayed capture, scrolling capture, or full image editor in the MVP.
- No publication to apt, Flathub, Snap Store, or GitHub Releases without a separate approved release task.

## Invariants

- The display name is `Snipdraft`; binary and Debian package are `snipdraft`; reverse-DNS application ID is `io.github.kristianism.Snipdraft` across the desktop entry, AppStream metadata, D-Bus name, icon name, and Flatpak ID.
- Runtime behavior makes no IPv4 or IPv6 network request.
- Screenshots are written locally and never overwritten.
- X11 selection coordinates are stored in root-image physical pixels; transforms happen only at the UI boundary.
- X11 is the first-class target on Linux Mint Cinnamon; Wayland uses the XDG Desktop Portal.
- The application leaves no process running after exit.
- The repository uses the existing MIT license.

## Acceptance criteria

- **SD-01 Capture:** `snipdraft capture --region` captures a region on Cinnamon X11 and uses the interactive XDG portal on Wayland. Escape or portal cancellation creates no file and exits with the documented cancellation code.
- **SD-02 Local storage:** a successful capture is immediately saved as PNG in `${XDG_PICTURES_DIR:-$HOME/Pictures}/Snipdraft`; writes are atomic, filenames are unique, and existing files are never overwritten.
- **SD-03 Annotation:** the editor supports pen, rectangle, arrow, undo, and clear. Export renders annotations into a new PNG while retaining the original.
- **SD-04 OCR:** a Read Text action runs Tesseract locally on the current flattened image, displays recognized lines with bounding boxes, and copies only user-selected lines.
- **SD-05 Native activation:** documented Cinnamon setup binds `Shift+Print` to region capture. No background process remains after exit.
- **SD-06 Privacy:** capture, annotation, OCR, and save perform no IPv4 or IPv6 network operations, contain no telemetry, and require no account.
- **SD-07 Native usability:** keyboard operation, visible focus, 44 px minimum tool targets, explicit loading/empty/error states, and readable UI at 640x480 through 1440x900 are verified on a real desktop.
- **SD-08 Display correctness:** selection and annotation coordinates remain correct at integer HiDPI scale factors and on multi-monitor X11 layouts. A selection is confined to the monitor where its drag starts.
- **SD-09 Packaging:** a `.deb` installs the binary, desktop entry, AppStream metadata, and icon, and passes metadata validation plus `lintian` review.
- **SD-10 Engineering quality:** core geometry, storage, annotation, OCR parsing, and backend selection have deterministic tests with observed RED-GREEN cycles; CI runs formatting, linting, tests, and Xvfb capture tests.

## Surfaces that need explicit approval

App name, application ID, binary/package name, default screenshot directory, OCR language scope, global shortcut replacement, and desktop visual direction must not change without the owner's decision. The MVP name `Snipdraft` and plan deliverables were approved by Kristian on 2026-12-22.

## Out of scope tracking

The deferred scope above is tracked on GitHub Project #6, in the slice issues for the MVP. Any follow-up discovered during a slice is reported in that slice's issue or handoff, not filed as a new Linear issue.

## Risks and known limits

- Wayland selection UI and global shortcuts are controlled by the desktop and XDG portals; compositor-specific behavior is not promised.
- `Shift+Print` conflicts with Linux Mint's built-in area screenshot and must be replaced explicitly.
- Auto-saved screenshots remain unencrypted in the user's Pictures folder until the user deletes them.
- Tesseract accuracy varies; English is the only promised initial language.
- Clipboard ownership after exit depends on a desktop clipboard manager.
- Multi-monitor and HiDPI behavior require real hardware evidence; missing hardware is recorded as blocked, not passed.

## Approval and current state

- Approved by Kristian on 2026-12-22: application name `Snipdraft`, MVP scope, and acceptance criteria.
- Repository: https://github.com/kristianism/snipdraft, default branch `main`, initial commit `b5203e7`, MIT license.
- Project board: https://github.com/users/kristianism/projects/6.
- Slices 0 through 7 are implemented: contract, Rust core, X11/portal capture, atomic storage, annotations, GTK selection/editor UI, local OCR, desktop metadata, and Debian packaging.
- Interactive X11/Wayland desktop checks, real OCR execution, shortcut execution, privacy syscall trace, startup/RSS measurements, and native visual review are blocked on the headless engineering host and remain required manual evidence.
- Slice issues: #1 through #8 on `kristianism/snipdraft`.

Last reviewed: 2026-12-23 (implementation baseline); plan deliverables approved 2026-12-22 by Kristian.

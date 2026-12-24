# Snipdraft design

## Visual direction

Snipdraft borrows from Linux Mint's native Screenshot utility and restrained GTK system tools, refuses web-style hero layouts, gradients, marketing copy, and custom cross-platform chrome, and fits because the user wants an immediately available operating-system utility rather than a branded workspace.

## Layout and typography

- Use the system GTK font and theme for all application chrome. Do not ship a web font.
- Type scale: 12 px caption/status, 14 px body and controls, 18 px window title. OCR text uses the system UI font, not a novelty face.
- Spacing rhythm: 6 px, 12 px, and 18 px. Toolbar targets are at least 44x44 px.
- Use icon-only toolbar actions with accessible labels and tooltips. Toolbar icons are the custom 16 px symbolic line set in `assets/icons/hicolor/scalable/actions/`; no emoji. OCR panel actions use the same icon-only treatment at 36 px.
- Editor default window: 1100x750; minimum 640x480. The canvas fits images without enlarging them.

## Color and contrast tokens

System GTK colors are authoritative. The following fallback tokens apply only when a theme color is unavailable:

| Token | Light fallback | Dark fallback |
|---|---|---|
| Surface | `#f5f5f5` | `#242424` |
| Primary text | `#1d1d1d` | `#f2f2f2` |
| Secondary text / disabled | `#6b6b6b` | `#b0b0b0` |
| Border / separator | `#8a8a8a` | `#9a9a9a` |
| Accent / focus | `#1c71d8` | `#78aeed` |

Documented contrast checks: primary text on surface is 15.46:1 light and 13.87:1 dark. Border on surface is 3.17:1 light and 5.52:1 dark. Accent on light surface is 4.37:1 and is used for non-text focus/selection indicators with an accompanying border, not as body text on dark surfaces. Do not use color alone to communicate state.

Overlay and annotation tokens:

- Scrim: black at 55 percent opacity.
- Selection border: 2 physical pixels, white with a dark outer edge at 65 percent opacity for contrast on light and dark content.
- OCR highlight: system accent at 35 percent fill opacity; `#3584e4` is the documented fallback accent.
- Annotation default: red `#d93025` at 3 px width, chosen from a small accessible palette when a color picker lands.

## Motion

Only the OCR side panel may animate, with a 120 ms opacity transition. Selection and editor state changes are immediate. Honor reduced-motion settings and disable the transition when requested.

## Required states and accessibility

- Hover, focus-visible, active, disabled, loading, empty, error, long content, and narrow-window states must be designed and checked.
- Focus rings must remain visible against both the canvas and the surrounding theme.
- Every control must be reachable by keyboard in logical order; Escape cancels selection; Ctrl+Z undoes annotation; Ctrl+S saves.
- Selection overlay instructions: `Drag to select. Esc to cancel.`
- OCR states: `Reading text locally`; `No text detected. Try a tighter crop with larger text.`; explicit install/error guidance.
- OCR runs only on explicit Read Text activation, never automatically after capture. Results enter a text-selection mode that highlights every recognized line on the canvas, with stronger treatment for selected lines; users can drag or click directly on the image and the result list stays synchronized.
- Close confirmation order: `Save and Close`, `Discard Annotations`, `Cancel`, with initial focus on `Cancel`.
- Destructive actions appear only in confirmation contexts.

## Visual verification

Before the first UI edit, run `impeccable context` and read `impeccable/reference/craft-floor.md`. Browser detector and viewport screenshots are not evidence for this GTK surface. Capture the real application at 640x480, 1024x768, and 1440x900, review the images, list what reads as generic, and revise once. Record the reviewed paths in the handoff.

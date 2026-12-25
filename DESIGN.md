# Snipdraft design

## Visual direction

Snipdraft borrows the supplied dark screen-capture reference's compact Operate surface: charcoal chrome, one floating toolbar, a light-blue accent on the primary action and the active tool, and an uncluttered centered canvas. It refuses web-style gradients, marketing copy, ornamental cards, and controls for unshipped features, and fits because Snipdraft should read as a quiet desktop utility at capture speed.

## Layout and typography

- Use the system UI font only. Do not ship a web font.
- Type scale: 12 px footer/status and OCR action bar, 13 px window title, 14 px toolbar labels and controls, 20 px idle shortcut hint. OCR text uses the system UI font.
- Spacing rhythm: 4 px, 8 px, 12 px, 18 px. Toolbar controls are 44x44 px hit targets. Editor default window: 1100x750; minimum 640x480. Idle window default: 600x330; minimum 420x280. The canvas fits images without enlarging them.
- Window chrome: 1 px `#2e2e2e` outer border on all sides with a 40 px dark title bar. The title bar background and bottom divider span the full window width with no horizontal inset, and the title bar is wrapped in a window handle so pointer drag moves the window. On `solid-csd` the frame padding is removed and corners stay square; composited CSD may keep its 8 px corners.
- Editor toolbar: single row, 56 px high, grouped as `New | Pen, Rectangle, Arrow | Read Text, Undo, Clear | Copy, Save, Close`. Use 1 px separators with 10 px vertical inset. All controls except New are icon-only with tooltips and accessible labels.
- Icons are the authored 16 px symbolic SVG set in `assets/icons/hicolor/scalable/actions/`; no unicode glyphs or emoji. OCR action-bar icons use the same set at 36 px.
- Home body contains one centered shortcut line only. Home toolbar exposes only New, selected Snip, and the overflow menu; there is no inert shape control. Editor footer is one muted path/status line, never a second toolbar. OCR results never open a sidebar or right-side result list; the only OCR chrome is a compact floating action bar at the bottom center of the canvas.
- Deliberately omitted reference controls: video/record mode, delay timer, freeform/window/full-screen shape menus, highlighter, eraser, crop, redo, Edit in Paint, and share/export. Do not add them without an approved INTENT scope change.

## Color and contrast tokens

App-owned CSS tokens are authoritative across the idle window, editor, OCR action bar, and selection overlay, independent of the desktop GTK theme.

| Token | Value | Usage | Contrast on base |
|---|---|---|---|
| Base surface | `#202020` | Window, toolbar, editor canvas, idle body, footer | n/a |
| Raised surface | `#2b2b2b` | New button, hover cells, popover, menu | n/a |
| Raised hover | `#333333` | Hover on New button and raised cells | n/a |
| Selected tool | `#2a2a2a` | Active pen, rectangle, or arrow button fill | n/a |
| OCR action bar | `#252525` | Floating Read Text action bar | n/a |
| Border | `#3d3d3d` | Button borders, toolbar group edges | decorative |
| Subtle border | `#2e2e2e` | Toolbar and footer separators | decorative |
| Primary text and icons | `#f2f2f2` | Titles, labels, icons, idle hint | 14.55:1 |
| Secondary text | `#b3b3b3` | OCR status, footer path, helper copy | 7.77:1 |
| Disabled text and icons | `#7a7a7a` | Disabled toolbar actions | 2.95:1, non-body state |
| Accent | `#4cc2ff` | New plus, selected-tool border, selected-mode underline, focus ring, OCR highlights | 8.12:1 |
| Accent hover | `#60cdff` | Accent hover and pressed emphasis | 9.06:1 |
| Annotation red | `#d93025` | Pen, rectangle, and arrow strokes at 3 px | 3.6:1 on light images |
| Scrim | `rgba(0, 0, 0, 0.55)` | Selection overlay dim | n/a |

Documented contrast checks: primary text on base is 14.55:1 and on raised is 12.65:1; secondary text on base is 7.77:1 and on raised is 6.75:1; accent on base is 8.12:1 and on raised is 7.06:1. Disabled text is a non-text state signal paired with `sensitive=false`, not body copy. Border tokens are decorative and never the sole carrier of state.

Overlay and annotation tokens:

- Selection border: 2 physical pixels white with a 4 px dark outer edge at 65 percent opacity for contrast on light and dark content.
- OCR highlight: accent `#4cc2ff` at 32 percent fill and 95 percent stroke for selected lines, 10 percent fill and 55 percent stroke for unselected lines.
- Focus ring: 2 px accent `#4cc2ff` with 2 px offset, visible on base, raised, and canvas surfaces.

## Radius and elevation

- Buttons and New: 6 px radius. Mode segment and menus: 8 px. Floating selection toolbar: 10 px radius. Window corners: 8 px where the compositor allows.
- Only the floating selection toolbar, OCR action bar, and popovers carry a soft shadow (`0 4px 14px rgba(0,0,0,0.45)`). The window chrome, toolbar, footer, and canvas stay flat.

## Motion

State changes are immediate: tool selection, mode selection, canvas updates, and panel appearance do not animate. Hover and focus use static color and outline changes. Do not add entrance animations or looping effects; the reference is a still utility surface and motion would slow capture.

## Required states and accessibility

- Hover, focus-visible, pressed, checked/selected, and disabled states are designed for every toolbar control. Selected tools use a border plus fill; selected modes use an underline plus checked state; color is never the only signal.
- Focus rings remain visible against base, raised, and canvas surfaces. Every control is reachable by keyboard in logical order; Escape cancels selection and clears OCR line selection; Ctrl+Z undoes annotations; Ctrl+S saves; Ctrl+A selects all OCR lines.
- Idle shortcut hint: `Press Ctrl + Alt + S to start a snip` with `Ctrl`, `Alt`, and `S` emphasized. The shortcut is documented, never mutated by the app.
- Selection overlay accessibility label: `Drag to select a screen region. Escape to cancel.` The visible overlay uses the floating toolbar without corner instruction text.
- OCR states in the floating action bar: `Reading text locally`; `Read N line(s) · click or drag to select`; `No text detected. Try a tighter crop with larger text.`; explicit install/error guidance; `Copied N line(s)`. OCR runs only after explicit Read Text activation.
- OCR results highlight every recognized line on the canvas; selected lines use the stronger accent treatment. Select All, Clear Selection, and Copy Selected live in the compact OCR action bar; there is no sidebar or result list. Copy Selected is disabled until at least one line is selected.
- Close confirmation order: `Save and Close`, `Discard Annotations`, `Cancel`, with initial focus on `Cancel`. Destructive actions appear only in confirmation contexts.
- Toolbar controls are at least 44x44 px targets; window controls and footer text remain legible at 640x480 through 1440x900.

## Visual verification

Before the first UI edit, read the supplied reference captures and this token file. Browser detector and viewport screenshots are not evidence for this GTK surface. Capture the real application under Xvfb or a real desktop at the idle, selection-overlay, editor-at-640x480, editor-at-1024x768, and editor-at-1440x900 states, review the images with vision, list what still reads as generic or mismatched, and revise once. Record reviewed paths in the handoff. Selected-tool, disabled, OCR-loading, OCR-empty, OCR grouping, and unsaved-close states require inspection as well.

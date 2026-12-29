# Snipdraft design

## Visual direction

Snipdraft borrows the supplied dark screen-capture reference's compact Operate surface: charcoal chrome, one floating toolbar, a light-blue accent on the primary action and the active tool, and an uncluttered centered canvas. It refuses web-style gradients, marketing copy, ornamental cards, and controls for unshipped features, and fits because Snipdraft should read as a quiet desktop utility at capture speed.

## Layout and typography

- Use the system UI font only. Do not ship a web font.
- Type scale: 12 px footer/status and OCR action bar, 13 px window title, 14 px toolbar labels and controls, 20 px idle shortcut hint. OCR text uses the system UI font.
- Spacing rhythm: 1 px editor toolbar control gap, 2 px, 4 px, 8 px, 12 px, 18 px. Toolbar controls are 44x44 px hit targets. The editor toolbar uses 5 px horizontal padding and 1 px horizontal separator insets so the full grouped row fits at 640x480 without clipping. Editor default window: 1100x750; minimum 640x480. Idle window default: 600x330; minimum 420x280. The canvas fits images without enlarging them.
- Window chrome: 1 px `#2e2e2e` outer border on all sides with a 40 px dark title bar. The title bar background and bottom divider span the full window width with no horizontal inset, and the title bar is wrapped in a window handle so pointer drag moves the window. A plain click never moves the window: the move begins only after the pointer travels 8 px from the press point, so a click with slight hand jitter does not enter a window-manager grab. On `solid-csd` the frame padding is removed and corners stay square; composited CSD may keep its 8 px corners.
- Editor toolbar: single row, 56 px high, grouped as `New | Pen, Rectangle, Ellipse, Arrow, Line, Color | Read Text, Undo, Clear | Copy, Save, Close`. The Ellipse and Line tools are explicit direct buttons, not a shape menu. Use 1 px separators with 10 px vertical inset. All controls except New are icon-only with tooltips and accessible labels. Gaps are 1 px and New uses 8 px left and 12 px right horizontal padding with its icon and label vertically centered so the row fits at 640x480.
- The Color menu is one 44x44 toolbar button after Line. Its icon takes the active annotation color; pressing it opens a compact popover with a muted `Annotation color` heading and five 44x44 swatches in the order Red, Amber, Green, Blue, Purple. The active swatch uses the checked toggle state plus the accent border and selected fill so color is not the only signal. Selecting a swatch updates new annotations only, closes the popover, and updates the button tooltip and accessible name to `Annotation color: <Color>`.
- Icons are the authored symbolic SVG set in `assets/icons/hicolor/scalable/actions/`; no unicode glyphs or emoji. Symbolic action icons use filled paths only, with no `stroke` or `fill="none"`, so GTK 4.22 restores them reliably on Linux Mint 27. Toolbar, selection-overlay, and OCR action-bar glyphs render at 20 px (at least 3 pt larger than the earlier 16 px); the title-bar app icon renders at 22 px. OCR action-bar buttons keep 36x36 px targets.
- Home body contains one centered shortcut line only. Home toolbar exposes only New, selected Snip, and the overflow menu; there is no inert shape control. The capture selection overlay toolbar exposes only Snip, Read Text, and Cancel. Snip is the default selection mode; choosing Read Text and dragging a region crops it, saves the original as usual, opens the editor, and runs local OCR on it. There is no inert rectangle control. Editor footer is one muted path/status line, never a second toolbar. OCR results never open a sidebar or right-side result list; the only OCR chrome is a compact floating action bar at the bottom center of the canvas.
- Deliberately omitted reference controls: video/record mode, delay timer, freeform/window/full-screen shape menus, highlighter, eraser, crop, redo, Edit in Paint, and share/export. Do not add them without an approved INTENT scope change.

## Color and contrast tokens

App-owned CSS tokens are authoritative across the idle window, editor, OCR action bar, and selection overlay, independent of the desktop GTK theme.

| Token | Value | Usage | Contrast on base |
|---|---|---|---|
| Base surface | `#202020` | Window, toolbar, editor canvas, idle body, footer | n/a |
| Raised surface | `#2b2b2b` | New button, hover cells, popover, menu | n/a |
| Raised hover | `#333333` | Hover on New button and raised cells | n/a |
| Selected tool | `#2a2a2a` | Active pen, rectangle, ellipse, arrow, or line button fill | n/a |
| OCR action bar | `#252525` | Floating Read Text action bar | n/a |
| Border | `#3d3d3d` | Button borders, toolbar group edges | decorative |
| Subtle border | `#2e2e2e` | Toolbar and footer separators | decorative |
| Primary text and icons | `#f2f2f2` | Titles, labels, icons, idle hint | 14.55:1 |
| Secondary text | `#b3b3b3` | OCR status, footer path, helper copy | 7.77:1 |
| Disabled text and icons | `#7a7a7a` | Disabled toolbar actions | 2.95:1, non-body state |
| Accent | `#4cc2ff` | New plus, selected-tool border, selected-mode underline, focus ring, OCR highlights | 8.12:1 |
| Accent hover | `#60cdff` | Accent hover and pressed emphasis | 9.06:1 |
| Annotation red (default) | `#d93025` | Pen, rectangle, ellipse, arrow, and line strokes at 3 px; default swatch | 3.41:1 on base; 4.57:1 on light |
| Annotation amber | `#b86e00` | Swatch; pen, rectangle, ellipse, arrow, and line strokes | 4.09:1 on base; 3.82:1 on light |
| Annotation green | `#1e8e4f` | Swatch; pen, rectangle, ellipse, arrow, and line strokes | 3.91:1 on base; 3.99:1 on light |
| Annotation blue | `#1f6feb` | Swatch; pen, rectangle, ellipse, arrow, and line strokes | 3.52:1 on base; 4.44:1 on light |
| Annotation purple | `#9a4fd0` | Swatch; pen, rectangle, ellipse, arrow, and line strokes | 3.42:1 on base; 4.57:1 on light |
| Scrim | `rgba(0, 0, 0, 0.55)` | Selection overlay dim | n/a |

Documented contrast checks: primary text on base is 14.55:1 and on raised is 12.65:1; secondary text on base is 7.77:1 and on raised is 6.75:1; accent on base is 8.12:1 and on raised is 7.06:1. Disabled text is a non-text state signal paired with `sensitive=false`, not body copy. Border tokens are decorative and never the sole carrier of state.

Overlay and annotation tokens:

- Annotation palette: red `#d93025` is the default; amber `#b86e00`, green `#1e8e4f`, blue `#1f6feb`, and purple `#9a4fd0` are the alternatives. Every color clears 3:1 contrast on the dark chrome and 3.8:1 on the light captured page. The chosen color applies to new pen, rectangle, ellipse, arrow, and line annotations; already committed annotations keep their own stored color. Color is local editor state and resets to red for each new editor.
- Selection border: 2 physical pixels white with a 4 px dark outer edge at 65 percent opacity for contrast on light and dark content.
- OCR highlight: accent `#4cc2ff` at 32 percent fill and 95 percent stroke for selected lines, 10 percent fill and 55 percent stroke for unselected lines.
- Focus ring: 2 px accent `#4cc2ff` with 2 px offset, visible on base, raised, and canvas surfaces.

## Radius and elevation

- Buttons and New: 6 px radius. Mode segment and menus: 8 px. Floating selection toolbar: 10 px radius. Window corners: 8 px where the compositor allows.
- Only the floating selection toolbar, OCR action bar, and popovers carry a soft shadow (`0 4px 14px rgba(0,0,0,0.45)`). The window chrome, toolbar, footer, and canvas stay flat.

## Motion

State changes are immediate: tool selection, mode selection, canvas updates, and panel appearance do not animate. Hover and focus use static color and outline changes. Do not add entrance animations or looping effects; the reference is a still utility surface and motion would slow capture.

## Required states and accessibility

- Before every capture, all visible Snipdraft windows (home and editor) get opacity 0 and unmap; capture waits 250 ms for the compositor hide animation before reading the X11 root, then restores hidden windows on cancel/failure, closes a hidden home window on success, and restores hidden editors. No captured image may contain a Snipdraft window.
- Hover, focus-visible, pressed, checked/selected, open, and disabled states are designed for every toolbar control. Selected tools use a border plus fill; selected modes use an underline plus checked state; selected color swatches use the checked toggle state plus the accent border and selected fill; color is never the only signal.
- The color menu is keyboard reachable in toolbar order. Enter/Space opens it, the grouped swatches take focus with a visible focus ring, the active swatch is checked, selecting applies the color to new annotations only, and Escape closes the popover without changing the color. Toolbar targets remain at least 44 px; the full toolbar fits at 640x480 without clipping.
- Focus rings remain visible against base, raised, and canvas surfaces. Every control is reachable by keyboard in logical order; Escape cancels selection and clears OCR line selection; Ctrl+Z undoes annotations; Ctrl+S saves; Ctrl+A selects all OCR lines.
- Idle shortcut hint: `Press Ctrl + Alt + S to start a snip` with `Ctrl`, `Alt`, and `S` emphasized. The shortcut is documented, never mutated by the app.
- Selection overlay accessibility label: `Drag to select a screen region. Escape to cancel.` The visible overlay uses the floating toolbar without corner instruction text. Snip and Read Text are 44 px mode buttons with tooltips and accessible labels (`Snip region, selected` / `Read Text, selected` for the active mode); the active mode uses the accent underline, and clicking the other mode moves the underline and updates both labels. Escape, right-click, and tiny drags still cancel in either mode.
- OCR states in the floating action bar: `Reading text locally`; `Read N line(s) · click or drag to select`; `No text detected. Try a tighter crop with larger text.`; explicit install/error guidance; `Copied N line(s)`. OCR runs only after explicit Read Text activation from the editor toolbar or the selection overlay's Read Text mode. Choosing any annotation tool (including the active one) exits Read Text mode: highlights and the OCR action bar disappear, any pending OCR request is cancelled, and canvas drags annotate again. OCR input is locally tile contrast-normalized (64 px tiles) before Tesseract; no image leaves the device.
- OCR results highlight every recognized line on the canvas; selected lines use the stronger accent treatment. Select All, Clear Selection, and Copy Selected live in the compact OCR action bar; there is no sidebar or result list. Copy Selected is disabled until at least one line is selected.
- Close confirmation order: `Save and Close`, `Discard Annotations`, `Cancel`, with initial focus on `Cancel`. Destructive actions appear only in confirmation contexts.
- Toolbar controls are at least 44x44 px targets; window controls and footer text remain legible at 640x480 through 1440x900.

## Visual verification

Before the first UI edit, read the supplied reference captures and this token file. Browser detector and viewport screenshots are not evidence for this GTK surface. Capture the real application under Xvfb or a real desktop at the idle, selection-overlay with Snip selected, selection-overlay with Read Text selected, editor-at-640x480, editor-at-1024x768, and editor-at-1440x900 states, review the images with vision, list what still reads as generic or mismatched, and revise once. Record reviewed paths in the handoff. Selected-tool, disabled, OCR-loading, OCR-empty, OCR grouping, unsaved-close, color-popover open, selected-color-swatch, and multi-color annotation states require inspection as well.

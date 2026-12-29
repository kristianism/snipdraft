//! Shared editor state controller; UI modules interact through this type.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::{Rc, Weak};

use chrono::Local;
use gtk4::gdk;
use gtk4::prelude::*;

use crate::error::AppError;
use crate::model::annotation::{Annotation, Color, Tool};
use crate::model::document::Document;
use crate::ocr::selection::TextSelection;
use crate::render::{RenderError, render_document};
use crate::storage::{default_screenshot_dir, save_png_atomic};
use crate::ui::ocr_panel::OcrPanel;

struct EditorState {
    document: RefCell<Document>,
    tool: Cell<Tool>,
    annotation_color: Cell<Color>,
    text_selection: RefCell<Option<TextSelection>>,
    force_close: Cell<bool>,
    refresh: RefCell<Option<Rc<dyn Fn()>>>,
    canvas: RefCell<Option<gtk4::DrawingArea>>,
    panel: RefCell<Option<OcrPanel>>,
    ocr_generation: Cell<u64>,
    ocr_task: RefCell<Option<tokio::task::JoinHandle<()>>>,
}

/// Shared editor state passed as a concrete handle to UI components.
#[derive(Clone)]
pub(crate) struct EditorController {
    inner: Rc<EditorState>,
}

/// Weak editor handle used by GTK callbacks to avoid reference cycles.
#[derive(Clone)]
pub(crate) struct ControllerWeak {
    inner: Weak<EditorState>,
}

impl EditorController {
    pub(crate) fn new(document: Document) -> Self {
        Self {
            inner: Rc::new(EditorState {
                document: RefCell::new(document),
                tool: Cell::new(Tool::Pen),
                annotation_color: Cell::new(Color::RED),
                text_selection: RefCell::new(None),
                force_close: Cell::new(false),
                refresh: RefCell::new(None),
                canvas: RefCell::new(None),
                panel: RefCell::new(None),
                ocr_generation: Cell::new(0),
                ocr_task: RefCell::new(None),
            }),
        }
    }

    pub(crate) fn downgrade(&self) -> ControllerWeak {
        ControllerWeak {
            inner: Rc::downgrade(&self.inner),
        }
    }

    pub(crate) fn tool(&self) -> Tool {
        self.inner.tool.get()
    }

    pub(crate) fn set_tool(&self, tool: Tool) {
        self.inner.tool.set(tool);
        self.exit_text_mode();
    }

    /// Exits Read Text interaction, hides OCR results, and invalidates any pending request.
    pub(crate) fn exit_text_mode(&self) {
        self.begin_ocr_request();
        self.set_text_selection(None);
        let panel = self.inner.panel.borrow().clone();
        if let Some(panel) = panel {
            panel.hide();
        }
        self.notify_changed();
    }

    pub(crate) fn annotation_color(&self) -> Color {
        self.inner.annotation_color.get()
    }

    pub(crate) fn set_annotation_color(&self, color: Color) {
        self.inner.annotation_color.set(color);
    }

    pub(crate) fn with_document<R>(&self, f: impl FnOnce(&Document) -> R) -> R {
        let document = self.inner.document.borrow();
        f(&document)
    }

    pub(crate) fn with_document_mut<R>(&self, f: impl FnOnce(&mut Document) -> R) -> R {
        let mut document = self.inner.document.borrow_mut();
        f(&mut document)
    }

    pub(crate) fn annotation_count(&self) -> usize {
        self.with_document(|document| document.annotations().len())
    }

    pub(crate) fn add_annotation(&self, annotation: Annotation) {
        self.with_document_mut(|document| document.add_annotation(annotation));
    }

    pub(crate) fn undo(&self) -> bool {
        self.with_document_mut(Document::undo)
    }

    pub(crate) fn clear_annotations(&self) -> bool {
        self.with_document_mut(Document::clear_annotations)
    }

    pub(crate) fn can_undo(&self) -> bool {
        self.with_document(Document::can_undo)
    }

    pub(crate) fn is_dirty(&self) -> bool {
        self.with_document(Document::is_dirty)
    }

    pub(crate) fn original_path_display(&self) -> String {
        self.with_document(|document| document.original_path().display().to_string())
    }

    pub(crate) fn flatten_png(&self) -> Result<Vec<u8>, AppError> {
        self.with_document(|document| -> Result<Vec<u8>, AppError> {
            let flattened = render_document(document.surface(), document.annotations())?;
            let mut png = Vec::new();
            flattened
                .write_to_png(&mut png)
                .map_err(RenderError::Encode)?;
            Ok(png)
        })
    }

    pub(crate) fn copy_flattened(&self) -> Result<(), AppError> {
        let png = self.flatten_png()?;
        let bytes = gtk4::glib::Bytes::from_owned(png);
        let texture = gdk::Texture::from_bytes(&bytes)?;
        let display = gdk::Display::default().ok_or(AppError::NoDisplay)?;
        display.clipboard().set_texture(&texture);
        Ok(())
    }

    pub(crate) fn save_annotated(&self) -> Result<PathBuf, AppError> {
        self.with_document_mut(|document| -> Result<PathBuf, AppError> {
            let flattened = render_document(document.surface(), document.annotations())?;
            let directory = default_screenshot_dir()?;
            let path = save_png_atomic(&flattened, &directory, Local::now(), true)?;
            document.mark_saved();
            Ok(path)
        })
    }

    pub(crate) fn text_mode(&self) -> bool {
        self.inner.text_selection.borrow().is_some()
    }

    pub(crate) fn set_text_selection(&self, selection: Option<TextSelection>) {
        *self.inner.text_selection.borrow_mut() = selection;
    }

    pub(crate) fn with_text_selection<R>(&self, f: impl FnOnce(Option<&TextSelection>) -> R) -> R {
        let selection = self.inner.text_selection.borrow();
        f(selection.as_ref())
    }

    pub(crate) fn with_text_selection_mut<R>(
        &self,
        f: impl FnOnce(Option<&mut TextSelection>) -> R,
    ) -> R {
        let mut selection = self.inner.text_selection.borrow_mut();
        f(selection.as_mut())
    }

    pub(crate) fn selected_count(&self) -> usize {
        self.with_text_selection(|selection| {
            selection.map_or_default(TextSelection::selected_count)
        })
    }

    pub(crate) fn selected_text_and_count(&self) -> (String, usize) {
        self.with_text_selection(|selection| {
            selection.map_or_default(|state| (state.selected_text(), state.selected_count()))
        })
    }

    pub(crate) fn select_all_text(&self) -> bool {
        self.with_text_selection_mut(|selection| {
            let Some(selection) = selection else {
                return false;
            };
            let before = selection.selected_text();
            selection.select_all();
            selection.selected_text() != before
        })
    }

    pub(crate) fn clear_text_selection(&self) -> bool {
        self.with_text_selection_mut(|selection| {
            let Some(selection) = selection else {
                return false;
            };
            let before = selection.selected_text();
            selection.clear();
            selection.selected_text() != before
        })
    }

    pub(crate) fn force_close(&self) -> bool {
        self.inner.force_close.get()
    }

    pub(crate) fn set_force_close(&self, force: bool) {
        self.inner.force_close.set(force);
    }

    pub(crate) fn set_refresh<F>(&self, refresh: F)
    where
        F: Fn() + 'static,
    {
        *self.inner.refresh.borrow_mut() = Some(Rc::new(refresh));
    }

    pub(crate) fn set_canvas(&self, canvas: gtk4::DrawingArea) {
        *self.inner.canvas.borrow_mut() = Some(canvas);
    }

    pub(crate) fn set_panel(&self, panel: OcrPanel) {
        *self.inner.panel.borrow_mut() = Some(panel);
    }

    /// Starts a new OCR request generation and aborts any previous task.
    pub(crate) fn begin_ocr_request(&self) -> u64 {
        let generation = self.inner.ocr_generation.get().wrapping_add(1);
        self.inner.ocr_generation.set(generation);
        if let Some(task) = self.inner.ocr_task.borrow_mut().take() {
            task.abort();
        }
        generation
    }

    /// Returns whether an OCR result still belongs to the active request.
    #[must_use]
    pub(crate) fn is_current_ocr_request(&self, generation: u64) -> bool {
        self.inner.ocr_generation.get() == generation
    }

    pub(crate) fn set_ocr_task(&self, task: tokio::task::JoinHandle<()>) {
        *self.inner.ocr_task.borrow_mut() = Some(task);
    }

    /// Releases widget observers, cancels OCR, and breaks callback cycles on window destruction.
    pub(crate) fn detach(&self) {
        self.begin_ocr_request();
        self.inner.refresh.borrow_mut().take();
        self.inner.canvas.borrow_mut().take();
        self.inner.panel.borrow_mut().take();
        self.inner.text_selection.borrow_mut().take();
    }

    /// Notifies refresh, canvas, and panel observers without holding state borrows.
    ///
    /// Callbacks may read controller state or replace observers through `set_refresh`
    /// while this method is running.
    pub(crate) fn notify_changed(&self) {
        let refresh = self.inner.refresh.borrow().as_ref().cloned();
        if let Some(refresh) = refresh {
            refresh();
        }
        let canvas = self.inner.canvas.borrow().clone();
        if let Some(canvas) = canvas {
            canvas.queue_draw();
        }
        let panel = self.inner.panel.borrow().clone();
        if let Some(panel) = panel {
            panel.sync_from_selection();
        }
    }
}

impl ControllerWeak {
    pub(crate) fn upgrade(&self) -> Option<EditorController> {
        self.inner.upgrade().map(|inner| EditorController { inner })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::geometry::{IntRect, Point};
    use crate::ocr::OcrLine;

    fn controller() -> EditorController {
        EditorController::new(Document::new(
            cairo::ImageSurface::create(cairo::Format::ARgb32, 8, 8).unwrap(),
            PathBuf::from("/tmp/snipdraft-controller-test.png"),
        ))
    }

    #[test]
    fn shared_document_state_and_notifications_stay_consistent() {
        let controller = controller();
        assert!(!controller.is_dirty());
        let annotation =
            Annotation::rectangle(IntRect::new(1, 1, 3, 3).unwrap(), Color::RED, 2.0).unwrap();
        controller.add_annotation(annotation);
        assert_eq!(controller.annotation_count(), 1);
        assert!(controller.is_dirty());
        assert!(controller.can_undo());
        assert!(controller.undo());
        assert_eq!(controller.annotation_count(), 0);
        assert!(!controller.is_dirty());
    }

    #[test]
    fn annotation_color_starts_red_and_changes_only_future_annotations() {
        let controller = controller();
        assert_eq!(controller.annotation_color(), Color::RED);
        controller.set_annotation_color(Color::BLUE);
        assert_eq!(controller.annotation_color(), Color::BLUE);
        controller.add_annotation(
            Annotation::stroke(
                vec![Point { x: 1.0, y: 2.0 }, Point { x: 5.0, y: 2.0 }],
                controller.annotation_color(),
                3.0,
            )
            .unwrap(),
        );
        controller.set_annotation_color(Color::AMBER);
        assert_eq!(controller.annotation_color(), Color::AMBER);
        assert_eq!(controller.annotation_count(), 1);
    }

    #[test]
    fn text_selection_is_only_reached_through_controller_methods() {
        let controller = controller();
        let line = OcrLine {
            id: 0,
            text: "hello".to_string(),
            bounds: IntRect::new(0, 0, 4, 4).unwrap(),
            confidence: 90.0,
            words: Vec::new(),
        };
        assert!(!controller.text_mode());
        controller.set_text_selection(Some(TextSelection::new(vec![line])));
        assert!(controller.text_mode());
        assert_eq!(controller.selected_count(), 0);
        controller.with_text_selection_mut(|selection| selection.unwrap().select_all());
        assert_eq!(
            controller.selected_text_and_count(),
            ("hello".to_string(), 1)
        );
        controller.set_text_selection(None);
        assert!(!controller.text_mode());
        assert_eq!(controller.selected_text_and_count(), (String::new(), 0));
    }

    #[test]
    fn refresh_callback_can_be_hot_swapped_and_reenter_safely() {
        let controller = controller();
        let calls = Rc::new(Cell::new(0));
        let reentrant = controller.clone();
        controller.set_refresh({
            let calls = Rc::clone(&calls);
            move || {
                calls.set(calls.get() + 1);
                let _ = reentrant.is_dirty();
            }
        });
        controller.notify_changed();
        assert_eq!(calls.get(), 1);

        let replacement = Rc::new(Cell::new(0));
        controller.set_refresh({
            let replacement = Rc::clone(&replacement);
            move || replacement.set(replacement.get() + 1)
        });
        controller.notify_changed();
        assert_eq!(calls.get(), 1);
        assert_eq!(replacement.get(), 1);
    }

    #[test]
    fn ocr_request_generations_ignore_stale_results() {
        let controller = controller();
        let first = controller.begin_ocr_request();
        assert!(controller.is_current_ocr_request(first));
        let second = controller.begin_ocr_request();
        assert_ne!(first, second);
        assert!(!controller.is_current_ocr_request(first));
        assert!(controller.is_current_ocr_request(second));
    }

    #[test]
    fn weak_handle_expires_when_the_controller_is_dropped() {
        let controller = controller();
        let weak = controller.downgrade();
        assert!(weak.upgrade().is_some());
        drop(controller);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn detach_breaks_observer_cycles_and_releases_the_controller() {
        let controller = controller();
        let weak = controller.downgrade();
        let captured = controller.clone();
        controller.set_refresh(move || {
            let _ = captured.is_dirty();
        });
        controller.detach();
        drop(controller);
        assert!(
            weak.upgrade().is_none(),
            "detach must release callbacks that capture the controller"
        );
    }

    #[test]
    fn selecting_annotation_tool_exits_read_text_mode_and_cancels_ocr_requests() {
        let controller = controller();
        let line = OcrLine {
            id: 0,
            text: "hello".to_string(),
            bounds: IntRect::new(0, 0, 4, 4).unwrap(),
            confidence: 90.0,
            words: Vec::new(),
        };
        let pending = controller.begin_ocr_request();
        controller.set_text_selection(Some(TextSelection::new(vec![line])));
        assert!(controller.text_mode());
        controller.set_tool(Tool::Arrow);
        assert_eq!(controller.tool(), Tool::Arrow);
        assert!(!controller.text_mode());
        assert_eq!(controller.selected_count(), 0);
        assert!(!controller.is_current_ocr_request(pending));

        let pending_while_loading = controller.begin_ocr_request();
        assert!(controller.is_current_ocr_request(pending_while_loading));
        controller.set_tool(Tool::Arrow);
        assert!(!controller.is_current_ocr_request(pending_while_loading));
    }

    #[test]
    fn tool_and_annotation_helpers_keep_state_private() {
        let controller = controller();
        controller.set_tool(Tool::Arrow);
        assert_eq!(controller.tool(), Tool::Arrow);
        let annotation = Annotation::arrow(
            Point { x: 0.0, y: 0.0 },
            Point { x: 4.0, y: 0.0 },
            Color::RED,
            2.0,
        )
        .unwrap();
        controller.add_annotation(annotation);
        assert_eq!(controller.annotation_count(), 1);
    }
}

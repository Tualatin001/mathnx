//! requestAnimationFrame driver for Dioxus components, with cancellation on
//! unmount, plus small DOM helpers shared by the simulation views.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

/// A self-rescheduling `requestAnimationFrame` loop. Dropping the driver sets
/// the active flag and cancels the pending frame so unmounting a view stops
/// all simulation work immediately.
#[derive(Clone)]
pub struct RafDriver {
    _inner: Rc<RafInner>,
}

struct RafInner {
    active: Rc<Cell<bool>>,
    in_callback: Rc<Cell<bool>>,
    raf_id: Rc<Cell<Option<i32>>>,
    holder: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>,
}

impl RafDriver {
    pub fn start<F>(mut f: F) -> Self
    where
        F: FnMut(f64) + 'static,
    {
        let active = Rc::new(Cell::new(true));
        let in_callback = Rc::new(Cell::new(false));
        let raf_id = Rc::new(Cell::new(None));
        let holder: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));

        let active_c = active.clone();
        let in_cb_c = in_callback.clone();
        let raf_c = raf_id.clone();
        let holder_c = holder.clone();
        let closure = Closure::<dyn FnMut(f64)>::new(move |ts: f64| {
            if !active_c.get() {
                return;
            }
            in_cb_c.set(true);
            f(ts);
            in_cb_c.set(false);
            if !active_c.get() {
                return;
            }
            if let Some(win) = web_sys::window() {
                if let Some(c) = holder_c.borrow().as_ref() {
                    if let Ok(id) = win.request_animation_frame(c.as_ref().unchecked_ref()) {
                        raf_c.set(Some(id));
                    }
                }
            }
        });
        *holder.borrow_mut() = Some(closure);
        if let Some(win) = web_sys::window() {
            if let Some(c) = holder.borrow().as_ref() {
                if let Ok(id) = win.request_animation_frame(c.as_ref().unchecked_ref()) {
                    raf_id.set(Some(id));
                }
            }
        }
        Self {
            _inner: Rc::new(RafInner {
                active,
                in_callback,
                raf_id,
                holder,
            }),
        }
    }
}

impl Drop for RafInner {
    fn drop(&mut self) {
        self.active.set(false);
        if let Some(id) = self.raf_id.take() {
            if let Some(win) = web_sys::window() {
                let _ = win.cancel_animation_frame(id);
            }
        }
        // Dropping a Closure while its JS function is still on the stack is
        // unsafe; if unmount happened synchronously from inside a frame the
        // closure stays leaked (loop stopped) rather than risking UB.
        if !self.in_callback.get() {
            let _ = self.holder.borrow_mut().take();
        }
    }
}

pub fn canvas_by_id(id: &str) -> Option<HtmlCanvasElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id(id)?
        .dyn_into::<HtmlCanvasElement>()
        .ok()
}

pub fn element_dimensions(canvas: &HtmlCanvasElement) -> (f64, f64) {
    let el: &web_sys::Element = canvas.unchecked_ref();
    (
        el.client_width().max(0) as f64,
        el.client_height().max(0) as f64,
    )
}

/// Capture the active pointer on a canvas/container so drags continue outside
/// the element bounds (matches the native desktop interaction contract).
pub fn capture_pointer(id: &str, pointer_id: i32) {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.set_pointer_capture(pointer_id);
    }
}

pub fn release_pointer(id: &str, pointer_id: i32) {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.release_pointer_capture(pointer_id);
    }
}

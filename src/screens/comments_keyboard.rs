//! Keeps the 댓글 input bar directly above the iOS keyboard (DEC-261119-sticky-entry-9c3d).
//!
//! While the keyboard is open, the visual viewport is shorter than the layout viewport. The
//! covered height (layout height minus the visual viewport's bottom edge) is written to the
//! `--comments-keyboard-inset` custom property on `<html>`, which the sticky composer wrappers
//! add to their bottom offset (`comments.css`). With the keyboard closed the value is `0px`, so
//! the bar returns to the safe-area bottom. Listeners and the property are removed on unmount,
//! using the same `StoredValue::new_local` + `on_cleanup` pattern as `home_feed.rs`.
use {
  leptos::prelude::*,
  wasm_bindgen::{JsCast, closure::Closure},
};

/// The custom property read by `.comments-section > .comments-main-composer` and the reply wrapper.
pub const INSET_PROPERTY: &str = "--comments-keyboard-inset";

/// Installs the visual-viewport listeners for the Comments screen. Call from the component body;
/// the listeners are torn down when the component unmounts.
pub fn track_keyboard_inset() {
  let Some(window) = web_sys::window() else { return };
  let Some(viewport) = window.visual_viewport() else { return };
  let Some(root) = window.document().and_then(|document| document.document_element()) else { return };
  write_inset(&window, &viewport, &root);
  let handler = {
    let window = window.clone();
    let viewport = viewport.clone();
    let root = root.clone();
    Closure::<dyn FnMut()>::new(move || write_inset(&window, &viewport, &root))
  };
  let function = handler.as_ref().unchecked_ref::<js_sys::Function>();
  let _ = viewport.add_event_listener_with_callback("resize", function);
  let _ = viewport.add_event_listener_with_callback("scroll", function);
  let held = StoredValue::new_local(Some(handler));
  on_cleanup(move || {
    held.with_value(|slot| {
      if let Some(handler) = slot.as_ref() {
        let function = handler.as_ref().unchecked_ref::<js_sys::Function>();
        let _ = viewport.remove_event_listener_with_callback("resize", function);
        let _ = viewport.remove_event_listener_with_callback("scroll", function);
      }
    });
    if let Some(element) = root.dyn_ref::<web_sys::HtmlElement>() {
      let _ = element.style().remove_property(INSET_PROPERTY);
    }
  });
}

/// The keyboard height in CSS pixels: how far the visual viewport's bottom edge sits above the
/// layout viewport's bottom. Never negative, so a zoomed or unchanged viewport gives `0px`.
fn write_inset(window: &web_sys::Window, viewport: &web_sys::VisualViewport, root: &web_sys::Element) {
  let layout_height = window.inner_height().ok().and_then(|value| value.as_f64()).unwrap_or(0.0);
  let covered = (layout_height - (viewport.offset_top() + viewport.height())).max(0.0);
  let _ = root.dyn_ref::<web_sys::HtmlElement>().map(|element| {
    element.style().set_property(INSET_PROPERTY, &format!("{covered:.0}px")).ok()
  });
}

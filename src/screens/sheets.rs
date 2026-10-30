//! Shared bottom-sheet shell: Figma `Sheet/Header` (10:260) plus the same
//! open/close lifecycle the Home sheet uses — opener capture, body scroll lock,
//! close-button focus, Escape, overlay click and unmount restore — so every
//! sheet behaves identically for keyboard and assistive tech.
use super::home_sheet::{lock_body, restore_sheet};
use leptos::{ev::KeyboardEvent, html, prelude::*};
use wasm_bindgen::JsCast;

/// What a sheet must do for an `(open, was_open)` transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetPhase {
    Opening,
    Closing,
    Idle,
}

pub fn sheet_phase(open: bool, was_open: bool) -> SheetPhase {
    match (open, was_open) {
        (true, false) => SheetPhase::Opening,
        (false, true) => SheetPhase::Closing,
        _ => SheetPhase::Idle,
    }
}

/// Elements the focus trap cycles through, in document order.
const FOCUSABLE_SELECTOR: &str = "button, [href], input, select, textarea, [tabindex]:not([tabindex='-1'])";

/// A dialog sheet with the shared handle/header chrome and lifecycle. Callers
/// pass the open signal they already own; closing always goes through `on_close`
/// so the overlay click, the close button and Escape agree.
#[component]
pub fn SheetShell(
    open: Signal<bool>,
    on_close: Callback<()>,
    title: &'static str,
    overlay_class: &'static str,
    section_class: &'static str,
    children: Children,
) -> impl IntoView {
    let close_ref = NodeRef::<html::Button>::new();
    let opener = RwSignal::new(None::<web_sys::Element>);
    let was_open = RwSignal::new(false);

    Effect::new(move |_| match sheet_phase(open.get(), was_open.get_untracked()) {
        SheetPhase::Opening => {
            was_open.set(true);
            opener.set(document().active_element());
            lock_body();
            if let Some(button) = close_ref.get() {
                let _ = button.focus();
            }
        },
        SheetPhase::Closing => restore_sheet(opener, was_open),
        SheetPhase::Idle => {},
    });
    on_cleanup(move || restore_sheet(opener, was_open));
    let section_ref = NodeRef::<html::Section>::new();
    let keydown = move |event: KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            on_close.run(());
            return;
        }
        if event.key() != "Tab" {
            return;
        }
        // Keep the keyboard inside the dialog: Tab on the last focusable wraps to
        // the first, Shift+Tab on the first wraps to the last.
        let Some(section) = section_ref.get() else { return; };
        let Ok(nodes) = section.query_selector_all(FOCUSABLE_SELECTOR) else { return; };
        let focusables: Vec<web_sys::Element> = (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
            .collect();
        let (Some(first), Some(last)) = (focusables.first(), focusables.last()) else { return; };
        let active = document().active_element();
        if event.shift_key() {
            if active.as_ref().is_some_and(|element| element == first) {
                event.prevent_default();
                if let Ok(target) = last.clone().dyn_into::<web_sys::HtmlElement>() { let _ = target.focus(); }
            }
        } else if active.as_ref().is_some_and(|element| element == last) {
            event.prevent_default();
            if let Ok(target) = first.clone().dyn_into::<web_sys::HtmlElement>() { let _ = target.focus(); }
        }
    };
    // Rendered unconditionally (like the Home sheet frame); callers mount it only
    // while their sheet is open, so `open` still drives the lifecycle.
    view! {
        <div class=overlay_class role="presentation" on:click=move |_| on_close.run(())>
            <section class=section_class role="dialog" aria-modal="true" aria-label=title
                node_ref=section_ref tabindex="-1" on:click=move |event| event.stop_propagation() on:keydown=keydown>
                <div class="prism-sheet-handle" aria-hidden="true"></div>
                <header class="prism-sheet-header">
                    <h2>{title}</h2>
                    <button type="button" class="prism-sheet-close" node_ref=close_ref
                        aria-label="닫기" on:click=move |_| on_close.run(())>"×"</button>
                </header>
                {children()}
            </section>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{sheet_phase, SheetPhase};

    const COMPONENTS_CSS: &str = include_str!("../../components.css");

    #[test]
    fn a_sheet_locks_and_focuses_once_then_restores_once() {
        assert_eq!(sheet_phase(true, false), SheetPhase::Opening);
        assert_eq!(sheet_phase(true, true), SheetPhase::Idle);
        assert_eq!(sheet_phase(false, true), SheetPhase::Closing);
        assert_eq!(sheet_phase(false, false), SheetPhase::Idle);
    }

    #[test]
    fn the_sheet_chrome_classes_are_defined_in_components_css() {
        for class in ["prism-sheet-handle", "prism-sheet-header", "prism-sheet-close"] {
            assert!(COMPONENTS_CSS.contains(class), "shared sheet class `{class}` is missing from components.css");
        }
    }
}

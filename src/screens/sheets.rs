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

/// What the focus trap must do for a Tab press, given where focus is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrapAction {
    FocusFirst,
    FocusLast,
    Recover,
    None,
}

/// Decide the trap action. `inside` is false when focus was forced outside the
/// dialog, which must recover to it instead of letting the keyboard escape.
pub fn trap_action(shift: bool, inside: bool, at_first: bool, at_last: bool) -> TrapAction {
    if !inside {
        return TrapAction::Recover;
    }
    if shift && at_first {
        TrapAction::FocusLast
    } else if !shift && at_last {
        TrapAction::FocusFirst
    } else {
        TrapAction::None
    }
}

/// Run the Tab trap for a sheet dialog. Returns true when the event was handled
/// (focus moved), so callers can share one implementation.
pub fn run_focus_trap<T>(section: Option<T>, event: &KeyboardEvent) -> bool
where
    T: wasm_bindgen::JsCast,
{
    if event.key() != "Tab" {
        return false;
    }
    let Some(section) = section.and_then(|element| element.dyn_into::<web_sys::Element>().ok()) else { return false; };
    let Ok(nodes) = section.query_selector_all(FOCUSABLE_SELECTOR) else { return false; };
    let focusables: Vec<web_sys::Element> = (0..nodes.length())
        .filter_map(|index| nodes.item(index))
        .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
        .collect();
    let (Some(first), Some(last)) = (focusables.first(), focusables.last()) else { return false; };
    let active = document().active_element();
    let inside = active.as_ref().is_some_and(|element| focusables.iter().any(|candidate| candidate == element));
    let at_first = active.as_ref().is_some_and(|element| element == first);
    let at_last = active.as_ref().is_some_and(|element| element == last);
    let target = match trap_action(event.shift_key(), inside, at_first, at_last) {
        TrapAction::FocusLast => last.clone(),
        TrapAction::FocusFirst | TrapAction::Recover => first.clone(),
        TrapAction::None => return false,
    };
    event.prevent_default();
    if let Ok(target) = target.dyn_into::<web_sys::HtmlElement>() {
        let _ = target.focus();
    }
    true
}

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
        // Keep the keyboard inside the dialog, and recover if focus was forced
        // outside it: Tab/Shift+Tab wrap at the edges.
        run_focus_trap(section_ref.get(), &event);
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
    fn the_focus_trap_wraps_and_recovers() {
        use super::{trap_action, TrapAction};
        // Focus inside: only the edges wrap.
        assert_eq!(trap_action(false, true, false, false), TrapAction::None);
        assert_eq!(trap_action(false, true, false, true), TrapAction::FocusFirst);
        assert_eq!(trap_action(true, true, true, false), TrapAction::FocusLast);
        // Focus forced outside the dialog is pulled back.
        assert_eq!(trap_action(false, false, false, false), TrapAction::Recover);
        assert_eq!(trap_action(true, false, false, false), TrapAction::Recover);
    }

    #[test]
    fn the_sheet_chrome_classes_are_defined_in_components_css() {
        for class in ["prism-sheet-handle", "prism-sheet-header", "prism-sheet-close"] {
            assert!(COMPONENTS_CSS.contains(class), "shared sheet class `{class}` is missing from components.css");
        }
    }
}

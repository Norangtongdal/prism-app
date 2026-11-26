//! Shared bottom-sheet shell: Figma `Sheet/Header` (10:260) plus the same
//! open/close lifecycle the Home sheet uses — opener capture, body scroll lock,
//! close-button focus, Escape, overlay click and unmount restore — so every
//! sheet behaves identically for keyboard and assistive tech.
use {
  super::home_sheet::{lock_body, restore_sheet},
  leptos::{ev::KeyboardEvent, html, prelude::*},
  wasm_bindgen::JsCast,
};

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
const FOCUSABLE_SELECTOR: &str =
  ":is(button, [href], input, select, textarea, summary, [tabindex]):not(:disabled, [hidden], [tabindex='-1'])";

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

/// The sheet that currently owns the keyboard: the one opened most recently.
/// Nested sheets therefore never fight over focus, and a sheet that closes out
/// of order leaves focus with the one still on top.
#[derive(Default)]
struct SheetRegistry {
  next_id: u64,
  open:    Vec<u64>,
}

impl SheetRegistry {
  fn open(&mut self) -> u64 {
    self.next_id = self.next_id.wrapping_add(1);
    self.open.push(self.next_id);
    self.next_id
  }

  fn close(&mut self, id: u64) { self.open.retain(|candidate| *candidate != id); }

  fn is_active(&self, id: u64) -> bool { self.open.last() == Some(&id) }
}

thread_local! {
    static SHEETS: std::cell::RefCell<SheetRegistry> = std::cell::RefCell::new(SheetRegistry::default());
}

/// Register a newly opened sheet and return its id.
pub fn open_sheet() -> u64 { SHEETS.with(|sheets| sheets.borrow_mut().open()) }

/// Drop a sheet that closed.
pub fn close_sheet(id: u64) { SHEETS.with(|sheets| sheets.borrow_mut().close(id)); }

/// Whether this sheet is the topmost one (and so owns the keyboard).
pub fn is_active_sheet(id: u64) -> bool { SHEETS.with(|sheets| sheets.borrow().is_active(id)) }

/// The focusables inside a dialog, in document order.
fn focusables(section: &web_sys::Element) -> Vec<web_sys::Element> {
  let Ok(nodes) = section.query_selector_all(FOCUSABLE_SELECTOR) else {
    return Vec::new();
  };
  (0..nodes.length())
    .filter_map(|index| nodes.item(index))
    .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
    .filter(|element| {
      element.dyn_ref::<web_sys::HtmlElement>().is_some_and(|el| el.offset_width() > 0 || el.offset_height() > 0)
    })
    .collect()
}

/// Focus the first focusable inside `section`, if any.
pub fn focus_first(section: Option<web_sys::Element>) -> bool {
  let Some(first) = section
    .as_ref()
    .and_then(|section| focusables(section).into_iter().next())
  else {
    return false;
  };
  if let Ok(target) = first.dyn_into::<web_sys::HtmlElement>() {
    let _ = target.focus();
    return true;
  }
  false
}

/// Whether the document's focus is currently inside `section`.
pub fn focus_is_inside(section: Option<web_sys::Element>) -> bool {
  let Some(section) = section else {
    return false;
  };
  let active = document().active_element();
  active.as_ref().is_some_and(|element| {
    focusables(&section)
      .iter()
      .any(|candidate| candidate == element)
  })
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
  let Some(section) = section.and_then(|element| element.dyn_into::<web_sys::Element>().ok()) else {
    return false;
  };
  let candidates = focusables(&section);
  let (Some(first), Some(last)) = (candidates.first(), candidates.last()) else {
    return false;
  };
  let active = document().active_element();
  let inside = active
    .as_ref()
    .is_some_and(|element| candidates.iter().any(|candidate| candidate == element));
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
/// pass the open signal they already own; closing always goes through
/// `on_close` so the overlay click, the close button and Escape agree.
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
  view! {
      <div class=overlay_class role="presentation" on:click=move |_| on_close.run(())>
          <SheetDialog open=open on_close=on_close title=title section_class=section_class initial_focus=close_ref>
              <div class="prism-sheet-handle" aria-hidden="true"></div>
              <header class="prism-sheet-header">
                  <h2>{title}</h2>
                  <button type="button" class="prism-sheet-close" node_ref=close_ref
                      aria-label="닫기" on:click=move |_| on_close.run(())>"×"</button>
              </header>
              {children()}
              <div class="prism-sheet-safe-area" aria-hidden="true"></div>
          </SheetDialog>
      </div>
  }
}

/// Modal keyboard behavior without requiring the shared visual header.
#[component]
pub fn SheetDialog(
  open: Signal<bool>,
  on_close: Callback<()>,
  title: &'static str,
  section_class: &'static str,
  #[prop(optional)] initial_focus: Option<NodeRef<html::Button>>,
  #[prop(optional)] suspended: Option<Signal<bool>>,
  children: Children,
) -> impl IntoView {
  let section_ref = NodeRef::<html::Section>::new();
  let section = move || section_ref.get_untracked().map(|element| element.unchecked_into::<web_sys::Element>());
  let opener = RwSignal::new(None::<web_sys::Element>);
  let was_open = RwSignal::new(false);

  let sheet_id = open_sheet();
  Effect::new(
    move |_| match sheet_phase(open.get(), was_open.get_untracked()) {
      SheetPhase::Opening => {
        was_open.set(true);
        opener.set(document().active_element());
        lock_body();
        // Only the topmost sheet takes the keyboard.
        if is_active_sheet(sheet_id) {
          if let Some(button) = initial_focus.and_then(|button| button.get_untracked()) {
            let _ = button.focus();
          } else {
            focus_first(section());
          }
        }
      },
      SheetPhase::Closing => {
        let topmost = is_active_sheet(sheet_id);
        close_sheet(sheet_id);
        restore_sheet(opener, was_open, topmost);
      },
      SheetPhase::Idle => {},
    },
  );
  on_cleanup(move || {
    let topmost = is_active_sheet(sheet_id);
    close_sheet(sheet_id);
    restore_sheet(opener, was_open, topmost);
  });
  let owns_keyboard = move || is_active_sheet(sheet_id) && !suspended.is_some_and(|signal| signal.get_untracked());
  let keydown = move |event: KeyboardEvent| {
    if !owns_keyboard() {
      return;
    }
    if event.key() == "Escape" {
      event.prevent_default();
      on_close.run(());
      return;
    }
    // Keep the keyboard inside the dialog: Tab/Shift+Tab wrap at the edges.
    run_focus_trap(section_ref.get(), &event);
  };
  // The keydown above only fires while focus is inside the dialog. `focusout`
  // still fires when focus is forced outside, so it pulls the keyboard back —
  // but only for the topmost sheet, so a background sheet never steals focus.
  let recover_focus = move |_| {
    if !owns_keyboard() {
      return;
    }
    let section = section_ref
      .get()
      .and_then(|element| element.dyn_into::<web_sys::Element>().ok());
    set_timeout(
      move || {
        if !owns_keyboard() {
          return;
        }
        if !focus_is_inside(section.clone()) {
          focus_first(section);
        }
      },
      std::time::Duration::from_millis(0),
    );
  };
  // Rendered unconditionally (like the Home sheet frame); callers mount it only
  // while their sheet is open, so `open` still drives the lifecycle.
  view! {
          <section class=section_class role="dialog" aria-modal="true" aria-label=title
              node_ref=section_ref tabindex="-1" on:click=move |event| event.stop_propagation()
              on:keydown=keydown on:focusout=recover_focus>
              {children()}
          </section>
  }
}

#[cfg(test)]
mod tests {
  use super::{SheetPhase, sheet_phase};

  const COMPONENTS_CSS: &str = include_str!("../../components.css");

  #[test]
  fn a_sheet_locks_and_focuses_once_then_restores_once() {
    assert_eq!(sheet_phase(true, false), SheetPhase::Opening);
    assert_eq!(sheet_phase(true, true), SheetPhase::Idle);
    assert_eq!(sheet_phase(false, true), SheetPhase::Closing);
    assert_eq!(sheet_phase(false, false), SheetPhase::Idle);
  }

  #[test]
  fn the_newest_sheet_owns_the_keyboard() {
    use super::SheetRegistry;
    let mut sheets = SheetRegistry::default();
    let first = sheets.open();
    assert!(sheets.is_active(first));
    let second = sheets.open();
    assert!(!sheets.is_active(first));
    assert!(sheets.is_active(second));
    // Closing out of order leaves the keyboard with the sheet still on top.
    sheets.close(first);
    assert!(sheets.is_active(second));
    sheets.close(second);
    assert!(!sheets.is_active(second));
  }

  #[test]
  fn the_focus_trap_wraps_and_recovers() {
    use super::{TrapAction, trap_action};
    // Focus inside: only the edges wrap.
    assert_eq!(trap_action(false, true, false, false), TrapAction::None);
    assert_eq!(
      trap_action(false, true, false, true),
      TrapAction::FocusFirst
    );
    assert_eq!(trap_action(true, true, true, false), TrapAction::FocusLast);
    // Focus forced outside the dialog is pulled back.
    assert_eq!(trap_action(false, false, false, false), TrapAction::Recover);
    assert_eq!(trap_action(true, false, false, false), TrapAction::Recover);
  }

  #[test]
  fn the_sheet_chrome_classes_are_defined_in_components_css() {
    for class in [
      "prism-sheet-handle",
      "prism-sheet-header",
      "prism-sheet-close",
    ] {
      assert!(
        COMPONENTS_CSS.contains(class),
        "shared sheet class `{class}` is missing from components.css"
      );
    }
  }
}

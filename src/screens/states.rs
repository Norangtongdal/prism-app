//! Figma section 07 (node 35:3639) reusable state views: loading, error, empty
//! and dialogs.
//!
//! Pure presentation: no network calls, no generated copy. Callers own the
//! state machine and must render `ErrorState` for failures so an error never
//! masquerades as an empty list.
use {
    leptos::{ev::KeyboardEvent, html, prelude::*},
    wasm_bindgen::JsCast,
};

const SPINNER: &str = "public/brand/spinner.png";

/// A-S01 initial/extra loading. `label` is announced politely to screen
/// readers.
#[component]
pub fn LoadingState(#[prop(into)] label: String) -> impl IntoView {
    view! {
        <div class="state-view state-loading" role="status" aria-live="polite">
            <img class="state-spinner" src=SPINNER alt="" aria-hidden="true"/>
            <p class="state-message">{label}</p>
        </div>
    }
}

/// A-S01 skeleton placeholder rows (`Skeleton/Post`); hidden from assistive
/// technology.
#[component]
pub fn SkeletonList(rows: usize) -> impl IntoView {
    view! {
        <div class="state-skeleton" aria-hidden="true">
            {(0..rows).map(|_| view! {
                <div class="skeleton-post">
                    <span class="skeleton-line short"></span>
                    <span class="skeleton-line"></span>
                    <span class="skeleton-line"></span>
                </div>
            }).collect_view()}
        </div>
    }
}

/// A-S02 full-area failure (e.g. network). Always offers a retry action.
#[component]
pub fn ErrorState(
    #[prop(into)] title: String,
    #[prop(into)] message: String,
    #[prop(into)] retry_label: String,
    #[prop(into)] on_retry: Callback<()>,
    /// Disables retry while the caller re-requests (prevents duplicate
    /// presses).
    #[prop(optional, into)]
    retrying: Signal<bool>,
) -> impl IntoView {
    view! {
        <div class="state-view state-error" role="alert">
            <img class="state-character" src="public/brand/character-surprised.png" alt=""/>
            <h2 class="state-title">{title}</h2>
            <p class="state-message">{message}</p>
            <button type="button" class="state-action" disabled=move || retrying.get()
                on:click=move |_| on_retry.run(())>{retry_label}</button>
        </div>
    }
}

/// A-S02 partial failure inside one section (`SectionError`); the rest of the
/// screen stays.
#[component]
pub fn SectionError(
    #[prop(into)] message: String,
    #[prop(into)] retry_label: String,
    #[prop(into)] on_retry: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="section-error" role="alert">
            <p>{message}</p>
            <button type="button" class="text-button" on:click=move |_| on_retry.run(())>
                {retry_label}
            </button>
        </div>
    }
}

/// A-S03/A-S04 empty or unavailable content. The action is optional and
/// caller-defined.
#[component]
pub fn EmptyState(
    #[prop(into)] title: String,
    #[prop(into)] message: String,
    #[prop(optional, into)] action_label: Option<String>,
    #[prop(optional, into)] on_action: Option<Callback<()>>,
) -> impl IntoView {
    let action = action_label.zip(on_action).map(|(label, callback)| {
        view! {
            <button type="button" class="state-action secondary"
                on:click=move |_| callback.run(())>{label}</button>
        }
    });
    view! {
        <div class="state-view state-empty">
            <img class="state-character" src="public/brand/character-pout.png" alt=""/>
            <h2 class="state-title">{title}</h2>
            <p class="state-message">{message}</p>
            {action}
        </div>
    }
}

/// A-S06 save failure banner (`InlineAlert`); caller keeps the user's input
/// intact.
#[component]
pub fn InlineAlert(#[prop(into)] message: String) -> impl IntoView {
    view! { <p class="inline-alert" role="alert">{message}</p> }
}

/// Visual tone of the confirm button (`Dialog` Type=Confirm / Type=Danger).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogTone {
    #[default]
    Confirm,
    Danger,
}

/// M11 / A-D01 / M12 modal confirmation. Cancel and confirm are separate
/// callbacks.
///
/// Keyboard: focus starts on cancel (safe default), Tab/Shift+Tab cycle inside
/// the dialog, Escape cancels. `pending` disables both actions while the caller
/// performs the work.
#[component]
pub fn ConfirmDialog(
    #[prop(into)] open: Signal<bool>,
    /// Unique DOM id prefix used for `aria-labelledby` / `aria-describedby`.
    id: &'static str,
    #[prop(into)] title: String,
    #[prop(into)] message: String,
    #[prop(into)] confirm_label: String,
    #[prop(into)] cancel_label: String,
    #[prop(into)] on_confirm: Callback<()>,
    #[prop(into)] on_cancel: Callback<()>,
    #[prop(optional)] tone: DialogTone,
    #[prop(optional, into)] pending: Signal<bool>,
) -> impl IntoView {
    let cancel_ref = NodeRef::<html::Button>::new();
    let confirm_ref = NodeRef::<html::Button>::new();
    let opened = RwSignal::new(false);
    let opener = RwSignal::new(None::<web_sys::Element>);
    let prior_overflow = RwSignal::new(None::<String>);
    on_cleanup(move || {
        if !opened.get_untracked() {
            return;
        }
        if let Some(body) = document().body() {
            let old = prior_overflow.get_untracked().unwrap_or_default();
            let _ = body.style().set_property("overflow", &old);
        }
        if let Some(element) = opener.get_untracked() {
            if let Ok(button) = element.dyn_into::<web_sys::HtmlElement>() {
                let _ = button.focus();
            }
        }
    });
    Effect::new(move |_| {
        let is_open = open.get();
        if is_open && !opened.get_untracked() {
            opened.set(true);
            opener.set(document().active_element());
            if let Some(body) = document().body() {
                prior_overflow.set(body.style().get_property_value("overflow").ok());
                let _ = body.style().set_property("overflow", "hidden");
            }
            if let Some(button) = cancel_ref.get() {
                let _ = button.focus();
            }
        } else if !is_open && opened.get_untracked() {
            opened.set(false);
            if let Some(body) = document().body() {
                let old = prior_overflow.get_untracked().unwrap_or_default();
                let _ = body.style().set_property("overflow", &old);
            }
            if let Some(element) = opener.get_untracked() {
                if let Ok(button) = element.dyn_into::<web_sys::HtmlElement>() {
                    let _ = button.focus();
                }
            }
        }
    });
    let on_keydown = move |ev: KeyboardEvent| match ev.key().as_str() {
        "Escape" if !pending.get_untracked() => {
            ev.prevent_default();
            on_cancel.run(());
        },
        "Tab" => {
            ev.prevent_default();
            let on_confirm_button = confirm_ref
                .get_untracked()
                .zip(document().active_element())
                .is_some_and(|(button, active)| button.is_same_node(Some(&active)));
            let next = if on_confirm_button {
                cancel_ref.get_untracked()
            } else {
                confirm_ref.get_untracked()
            };
            if let Some(button) = next {
                let _ = button.focus();
            }
        },
        _ => {},
    };
    let title_id = format!("{id}-title");
    let message_id = format!("{id}-message");
    let confirm_class = match tone {
        DialogTone::Confirm => "dialog-confirm",
        DialogTone::Danger => "dialog-confirm danger",
    };
    view! {
        <Show when=move || open.get()>
            <div class="dialog-overlay">
                <div class="dialog" role="alertdialog" aria-modal="true"
                    aria-labelledby=title_id.clone() aria-describedby=message_id.clone()
                    on:keydown=on_keydown>
                    <h2 class="dialog-title" id=title_id.clone()>{title.clone()}</h2>
                    <p class="dialog-message" id=message_id.clone()>{message.clone()}</p>
                    <div class="dialog-actions">
                        <button type="button" class=confirm_class node_ref=confirm_ref
                            disabled=move || pending.get() aria-busy=move || pending.get().to_string()
                            on:click=move |_| on_confirm.run(())>{confirm_label.clone()}</button>
                        <button type="button" class="dialog-cancel" node_ref=cancel_ref
                            disabled=move || pending.get()
                            on:click=move |_| on_cancel.run(())>{cancel_label.clone()}</button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

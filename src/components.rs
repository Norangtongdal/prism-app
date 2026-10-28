//! Shared presentation primitives mapped to final Figma Controls and Content.
use leptos::prelude::*;

pub mod comments;
pub mod feedback;
pub mod map;
pub mod issue_header;
pub mod settings;
pub mod bottom_nav;

/// Button variants in the final Figma Controls component set (`8:54`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

impl ButtonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Primary => "prism-button--primary",
            Self::Secondary => "prism-button--secondary",
            Self::Ghost => "prism-button--ghost",
            Self::Danger => "prism-button--danger",
        }
    }
}

/// Primary/secondary/ghost/danger control with shared size, disabled state, and callback.
#[component]
pub fn PrismButton(
    label: String,
    variant: ButtonVariant,
    #[prop(default = false)] disabled: bool,
    #[prop(optional, into)] class: String,
    on_click: impl Fn(leptos::ev::MouseEvent) + 'static,
) -> impl IntoView {
    let class = format!("prism-button {} {class}", variant.class());
    view! {
        <button type="button" class=class disabled=disabled on:click=on_click>
            {label}
        </button>
    }
}

/// Reusable issue-post surface from Figma Content `IssuePost` (`10:216`).
#[component]
pub fn PrismCard(
    children: Children,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class = if class.is_empty() {
        "prism-card".to_owned()
    } else {
        format!("prism-card {class}")
    };
    view! { <div class=class>{children()}</div> }
}

/// Interest chip with the Figma Controls selected/default/disabled states (`9:52`).
#[component]
pub fn PrismChip(
    label: String,
    #[prop(optional)] icon: Option<String>,
    #[prop(default = false)] selected: bool,
    #[prop(default = false)] disabled: bool,
    on_click: impl Fn(leptos::ev::MouseEvent) + 'static,
) -> impl IntoView {
    let class = if selected { "prism-chip is-selected" } else { "prism-chip" };
    view! {
        <button type="button" class=class aria-pressed=selected disabled=disabled on:click=on_click>
            {icon.map(|src| view! { <img class="prism-chip-icon" src=src alt=""/> })}
            <span>{label}</span>
            {selected.then(|| view! { <span class="prism-chip-check"><img src="public/brand/icons/check.svg" alt=""/></span> })}
        </button>
    }
}

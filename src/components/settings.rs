//! Settings rows from final Figma Brand & System (`4059:492`, `4059:507`).
use leptos::prelude::*;

#[derive(Clone, Debug)]
pub struct SettingsItemData {
    pub label: String,
    pub description: Option<String>,
    pub value: Option<String>,
    pub icon: Option<String>,
    pub show_chevron: bool,
}

impl Default for SettingsItemData {
    fn default() -> Self {
        Self {
            label: String::new(),
            description: None,
            value: None,
            icon: None,
            show_chevron: true,
        }
    }
}

/// Configurable settings navigation row (`4059:492`).
#[component]
pub fn SettingsItem(
    props: SettingsItemData,
    on_click: impl Fn(leptos::ev::MouseEvent) + 'static,
) -> impl IntoView {
    view! {
        <button type="button" class="settings-item" on:click=on_click>
            {props.icon.map(|src| view! { <span class="settings-icon"><img src=src alt=""/></span> })}
            <span class="settings-copy">
                <span class="settings-label">{props.label}</span>
                {props.description.map(|text| view! { <span class="settings-description">{text}</span> })}
            </span>
            {props.value.map(|text| view! { <span class="settings-value">{text}</span> })}
            {props.show_chevron.then(|| view! { <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/> })}
        </button>
    }
}

#[derive(Clone, Debug, Default)]
pub struct SettingsToggleData {
    pub label: String,
    pub description: Option<String>,
    pub checked: bool,
    pub disabled: bool,
}

/// Description and switch row (`4059:507`), with state owned by the caller. A
/// disabled switch blocks the toggle callback while its write is in flight, so
/// two writes for the same setting cannot race.
#[component]
pub fn SettingsToggleItem(
    props: SettingsToggleData,
    on_toggle: impl Fn(bool) + 'static,
) -> impl IntoView {
    let accessible_label = props.label.clone();
    view! {
        <div class="settings-toggle-item">
            <span class="settings-copy">
                <span class="settings-label">{props.label}</span>
                {props.description.map(|text| view! { <span class="settings-description">{text}</span> })}
            </span>
            <button type="button" class=if props.checked { "settings-switch is-on" } else { "settings-switch" }
                role="switch" aria-checked=props.checked aria-label=accessible_label
                aria-busy=props.disabled.to_string() disabled=props.disabled
                on:click=move |_| on_toggle(!props.checked)>
                <span class="settings-switch-thumb"></span>
            </button>
        </div>
    }
}

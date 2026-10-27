mod api;
mod app;
pub mod components;
mod core;
#[cfg(debug_assertions)]
mod debug;
mod pagination;
mod records;
mod screens;
mod session;
mod types;

use {app::*, leptos::prelude::*};

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| {
        view! {
            <App/>
        }
    })
}

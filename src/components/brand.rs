//! Demo-web brand lockup: the burst symbol plus the cropped "Prism" wordmark.
use leptos::prelude::*;

#[component]
pub fn PrismLogo(#[prop(optional, into)] class: Option<String>) -> impl IntoView {
  let class = class.map_or_else(|| "demo-lockup".to_owned(), |extra| format!("demo-lockup {extra}"));
  view! {
      <span class=class role="img" aria-label="Prism">
          <img class="demo-lockup-sym" src="public/brand/demo/logo-symbol.png" alt=""/>
          <span class="demo-lockup-wm"><img src="public/brand/demo/logo-wordmark.png" alt=""/></span>
      </span>
  }
}

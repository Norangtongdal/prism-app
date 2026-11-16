//! Opinion-map bubble component from final Figma `MapBubble` (`4044:501`).
use leptos::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapBubbleState {
  Default,
  Selected,
  Dim,
  Issue,
}

impl MapBubbleState {
  fn class(self) -> &'static str {
    match self {
      Self::Default => "map-bubble",
      Self::Selected => "map-bubble is-selected",
      Self::Dim => "map-bubble is-dim",
      Self::Issue => "map-bubble is-issue",
    }
  }
}

#[derive(Clone, Debug)]
pub struct MapBubbleData {
  pub label:    String,
  pub value:    Option<String>,
  pub diameter: u16,
  pub state:    MapBubbleState,
  /// Absolute centre inside the bubble canvas (Figma 8010:946 ring layout).
  /// `None` keeps the bubble in normal flow.
  pub center:   Option<(f32, f32)>,
}

impl Default for MapBubbleData {
  fn default() -> Self {
    Self {
      label:    String::new(),
      value:    None,
      diameter: 120,
      state:    MapBubbleState::Default,
      center:   None,
    }
  }
}

/// Bubble exposes label, proportional size, optional percentage, and selection
/// callback.
#[component]
pub fn MapBubble(props: MapBubbleData, on_select: Callback<()>) -> impl IntoView {
  let diameter = props.diameter.max(72);
  let style = match props.center {
    Some((x, y)) => format!("left:{x:.1}px;top:{y:.1}px;width:{diameter}px;height:{diameter}px"),
    None => format!("width:{diameter}px;height:{diameter}px"),
  };
  view! {
      <button type="button" class=props.state.class() style=style on:click=move |_| on_select.run(())>
          <span class="map-bubble-label">{props.label}</span>
          {props.value.map(|value| view! { <strong class="map-bubble-value">{value}</strong> })}
      </button>
  }
}

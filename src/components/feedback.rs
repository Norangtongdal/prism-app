//! Reaction and suggestion-bar controls from final Figma Comments.
use leptos::prelude::*;

/// Toggleable lightbulb reaction (`4007:418`); zero count is hidden by design.
#[component]
pub fn ReactionChip(
  #[prop(default = 0)] count: u32,
  #[prop(default = false)] selected: bool,
  on_toggle: Callback<()>,
) -> impl IntoView {
  let label = if count > 0 {
    count.to_string()
  } else {
    String::new()
  };
  // The count must be announced with the accessible name (4007:418).
  let accessible = if count > 0 {
    format!("생각이 생겼어요 {}개", count)
  } else {
    "생각이 생겼어요".to_string()
  };
  view! {
      // HIDDEN (MVP E/D2): 반응(전구) 버튼. 반응 정책은 MVP 범위 밖이라
      // 진입점만 숨기고 컴포넌트·요청 배선은 보존한다.
      <button type="button" class="reaction-chip" hidden=true
          aria-label=accessible aria-pressed=selected on:click=move |_| on_toggle.run(())>
          <span class=if selected { "reaction-pill is-selected" } else { "reaction-pill" }>
              <img src=if selected { "public/brand/icons/lightbulb-filled.svg" } else { "public/brand/icons/lightbulb.svg" } alt=""/>
              {(!label.is_empty()).then(|| view! { <span>{label}</span> })}
          </span>
      </button>
  }
}

/// Question or next-word suggestion bar (`4030:596`), with caller-owned
/// actions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SuggestMode {
  #[default]
  Question,
  Next,
}

#[derive(Clone, Debug, Default)]
pub struct SuggestBarData {
  pub mode:        SuggestMode,
  pub question:    String,
  pub suggestions: Vec<String>,
}

#[component]
pub fn SuggestBar(
  props: SuggestBarData,
  on_refresh: Callback<()>,
  on_select: Callback<String>,
  on_more: Callback<()>,
) -> impl IntoView {
  match props.mode {
    SuggestMode::Question => view! {
        <div class="suggest-bar suggest-question" role="group" aria-label="생각해 볼 질문">
            <span>{props.question}</span>
            <button type="button" aria-label="다른 질문" on:click=move |_| on_refresh.run(())>"↻"</button>
        </div>
    }
    .into_any(),
    SuggestMode::Next => {
      let items = props.suggestions.into_iter().take(3).map(|suggestion| {
                let callback = on_select;
                let selected_text = suggestion.clone();
                view! { <button type="button" class="suggest-item" on:click=move |_| callback.run(selected_text.clone())>{suggestion}</button> }
            }).collect_view();
      view! {
                <div class="suggest-bar suggest-next" role="group" aria-label="이어 쓸 표현">
                    {items}
                    <button type="button" class="suggest-more" aria-label="추천 더보기" on:click=move |_| on_more.run(())>"⌃"</button>
                </div>
            }.into_any()
    },
  }
}

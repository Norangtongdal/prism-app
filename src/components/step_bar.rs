//! Demo-aligned STEP n/4 bar: back, pill, step name, and a 4-segment progress
//! line. Shared by briefing, comments and the opinion map.
use leptos::prelude::*;

pub const STEP_LABELS: [&str; 5] = ["", "브리핑 읽기", "내 생각 정리", "댓글 남기기", "의견 지도 보기"];

#[component]
pub fn StepBar(step: u8, on_back: Callback<()>) -> impl IntoView {
  let step = step.clamp(1, 4);
  view! {
      <div class="demo-stepbar">
          <div class="demo-stepbar-row">
              <button type="button" class="demo-stepbar-back" aria-label="홈으로" on:click=move |_| on_back.run(())>
                  <img src="public/brand/icons/arrow-left.svg" alt=""/>
              </button>
              <span class="demo-stepbar-pill">{format!("STEP {step}/4")}</span>
              <span class="demo-stepbar-label">{STEP_LABELS[usize::from(step)]}</span>
          </div>
          <div class="demo-stepbar-progress" aria-hidden="true">
              {(1..=4).map(|index| view! { <i class:on=index <= step></i> }).collect_view()}
          </div>
      </div>
  }
}

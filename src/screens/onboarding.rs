//! Phase 1 Figma section `4091:13913`: splash and onboarding frames `41:4348`,
//! `41:4407`, `41:4445`, `41:4488`.
//!
//! The 1.2-second splash timer and first-run routing stay in `app.rs`; this
//! module only renders the screens and owns the onboarding completion write.
use {
  crate::{
    components::{ButtonVariant, PrismButton},
    types::Screen,
  },
  leptos::prelude::*,
};

/// Local storage key shared with `app.rs`, which reads it at startup.
pub const ONBOARDED_KEY: &str = "prism-onboarded";
/// Brand tagline (splash, booth splash). "올바른 관점" implied one correct view,
/// which contradicts the multi-perspective, neutral principle (DEC-261202-feedback).
pub const TAGLINE: &str = "여러 관점으로, 내 생각을 정리해요";
/// Number of onboarding pages (A-OB01..A-OB03).
pub const STEP_COUNT: u8 = 3;
/// Handoff note: X (skip) and the last page's "시작하기" both continue to the
/// MVP nickname screen; the login/start screen is no longer in the flow.
pub const AFTER_ONBOARDING: Screen = Screen::Nickname;
/// Minimum horizontal pointer travel treated as a page swipe.
const SWIPE_THRESHOLD_PX: i32 = 48;
const ICONS: &str = "public/brand/icons";
const BRAND: &str = "public/brand";

/// Out-of-range steps are clamped so every `Screen::Onboarding(n)` renders.
pub fn clamp_step(step: u8) -> u8 { step.clamp(1, STEP_COUNT) }

/// `Some(next)` while pages remain, `None` when onboarding is complete.
pub fn advance(step: u8) -> Option<u8> {
  let step = clamp_step(step);
  (step < STEP_COUNT).then_some(step + 1)
}

pub fn retreat(step: u8) -> u8 { clamp_step(step).saturating_sub(1).max(1) }

struct StepCopy {
  title:             &'static str,
  body:              [&'static str; 2],
  subtle_background: bool,
}

/// Copy follows the final Figma onboarding frames `41:4407`, `41:4445`, and
/// `41:4488`.
fn copy(step: u8) -> StepCopy {
  match clamp_step(step) {
    1 => StepCopy {
      title:             "관심 분야 이슈를 한눈에",
      body:              [
        "사회, 과학·기술, 교육 분야 이슈의",
        "핵심만 짧고 중립적으로 정리해 드려요",
      ],
      subtle_background: false,
    },
    2 => StepCopy {
      title:             "하나의 이슈, 여러 개의 관점",
      body:              [
        "서로 다른 입장을 나란히 놓고",
        "왜 그렇게 생각하는지 비교해 보세요",
      ],
      subtle_background: true,
    },
    _ => StepCopy {
      title:             "읽고 난 뒤, 내 생각을 기록해요",
      body:              [
        "가장 중요하게 본 점을 고르거나 직접 적어 두면",
        "나만의 생각 기록이 쌓여요",
      ],
      subtle_background: false,
    },
  }
}

/// Persist completion, then leave onboarding. A storage failure is logged and
/// navigation still proceeds; onboarding then reappears on the next launch.
fn finish(screen: RwSignal<Screen>) {
  let stored = web_sys::window()
    .and_then(|w| w.local_storage().ok().flatten())
    .map(|storage| storage.set_item(ONBOARDED_KEY, "yes").is_ok());
  if stored != Some(true) {
    leptos::logging::warn!("onboarding: could not persist `{ONBOARDED_KEY}`");
  }
  screen.set(AFTER_ONBOARDING);
}

/// A-SP01: brand background, white wordmark and slogan (Figma 41:4348).
#[component]
pub fn Splash() -> impl IntoView {
  view! {
      <section class="splash" role="status" aria-label="Prism 시작 중">
          <img class="splash-wordmark" src=format!("{BRAND}/prism-wordmark.png") alt="Prism"/>
          <p class="splash-slogan">{TAGLINE}</p>
      </section>
  }
}

/// A-OB01~03 with skip (X), page indicator, next/start and left/right swipe.
#[component]
pub fn Onboarding(screen: RwSignal<Screen>, step: u8) -> impl IntoView {
  let step = clamp_step(step);
  let text = copy(step);
  let go_next = move || match advance(step) {
    Some(next) => screen.set(Screen::Onboarding(next)),
    None => finish(screen),
  };
  let swipe_start = StoredValue::new(None::<i32>);
  let on_swipe_end = move |x: i32| {
    let Some(start) = swipe_start.get_value() else {
      return;
    };
    swipe_start.set_value(None);
    let dx = x - start;
    if dx <= -SWIPE_THRESHOLD_PX && step < STEP_COUNT {
      go_next();
    } else if dx >= SWIPE_THRESHOLD_PX && step > 1 {
      screen.set(Screen::Onboarding(retreat(step)));
    }
  };
  let class = format!(
    "onboard-screen onboard-step-{step}{}",
    if text.subtle_background {
      " is-subtle"
    } else {
      ""
    }
  );
  let label = if step == STEP_COUNT {
    "시작하기"
  } else {
    "다음"
  };
  view! {
      <section class=class aria-label=format!("온보딩 {step}/{STEP_COUNT}")
          on:pointerdown=move |ev| swipe_start.set_value(Some(ev.client_x()))
          on:pointerup=move |ev| on_swipe_end(ev.client_x())
          on:pointercancel=move |_| swipe_start.set_value(None)>
          <div class="onboard-topbar">
              <button type="button" class="icon-button onboard-close" aria-label="건너뛰기"
                  on:click=move |_| finish(screen)>
                  <img src=format!("{ICONS}/x.svg") alt=""/>
              </button>
          </div>
          <div class="onboard-copy">
              <h1 class="onboard-title">{text.title}</h1>
              <p class="onboard-body">{text.body[0]}<br/>{text.body[1]}</p>
          </div>
          <div class="onboard-illustration" aria-hidden="true">{illustration(step)}</div>
          <div class="onboard-actions">
              <PageIndicator step=step/>
              <PrismButton label=label.to_owned() variant=ButtonVariant::Primary on_click=move |_| go_next()/>
          </div>
      </section>
  }
}

/// Figma PageIndicator 40:4404: active dot 20x8 brand, inactive 8x8, gap 8.
#[component]
fn PageIndicator(step: u8) -> impl IntoView {
  let dots = (1..=STEP_COUNT)
    .map(|n| {
      let class = if n == step {
        "page-dot is-active"
      } else {
        "page-dot"
      };
      view! { <span class=class></span> }
    })
    .collect_view();
  view! {
      <div class="page-indicator" role="img" aria-label=format!("{STEP_COUNT}단계 중 {step}단계")>
          {dots}
      </div>
  }
}

/// Inline coordinates are Figma px relative to the 393px-wide Illustration
/// frame.
fn place(left: u16, top: u16, size: u16) -> String { format!("left:{left}px;top:{top}px;width:{size}px") }

/// A decorative speech bubble with a short, neutral reason.
fn talk(text: &'static str, icon: &'static str, left: u16, top: u16) -> impl IntoView {
  view! {
      <span class="onboard-talk" style=format!("left:{left}px;top:{top}px")>
          <img src=format!("{ICONS}/{icon}.svg") alt=""/>{text}
      </span>
  }
}

fn bubble(icon: &'static str, left: u16, top: u16, size: u16) -> impl IntoView {
  view! {
      <span class="onboard-bubble" style=format!("{};height:{size}px", place(left, top, size))>
          <img src=format!("{ICONS}/{icon}.svg") alt=""/>
      </span>
  }
}

fn dot(left: u16, top: u16, size: u16) -> impl IntoView {
  view! { <span class="onboard-bubble-dot" style=format!("{};height:{size}px", place(left, top, size))></span> }
}

fn character(name: &'static str, position: (u16, u16), size: (f32, f32), extra: &'static str) -> impl IntoView {
  let style = format!(
    "left:{}px;top:{}px;width:{}px;height:{}px",
    position.0, position.1, size.0, size.1
  );
  view! {
      <img class=format!("onboard-character {extra}") src=format!("{BRAND}/character-{name}.png")
          alt="" style=style/>
  }
}

fn illustration(step: u8) -> AnyView {
  match clamp_step(step) {
    1 => view! {
        {character("confident", (153, 162), (210.0, 262.5), "")}
        {dot(135, 248, 10)}
        {dot(107, 218, 16)}
        {bubble("graduation-cap", 102, 106, 68)}
        {bubble("cpu", 58, 156, 56)}
        <div class="onboard-chips is-decorative" style="left:46px;top:448px">
            <span class="select-chip is-decorative is-highlighted"><img src=format!("{ICONS}/check.svg") alt=""/>"교육"</span>
            <span class="select-chip is-decorative is-highlighted"><img src=format!("{ICONS}/check.svg") alt=""/>"사회"</span>
            <span class="select-chip is-decorative">"과학·기술"</span>
        </div>
    }
    .into_any(),
    // Several different reasons, not an O/X split: the opinion map groups
    // comments by reason, so the art must not read as pro versus con.
    2 => view! {
        {talk("효과부터 확인해요", "message-circle", 20, 176)}
        {talk("비용이 걱정돼요", "message-circle-question-mark", 204, 140)}
        {talk("누가 영향받을까요?", "users-round", 104, 84)}
        {character("confident", (101, 236), (190.0, 237.5), "")}
    }
    .into_any(),
    _ => view! {
        {character("thinking", (143, 264), (230.0, 230.0), "")}
        <div class="onboard-note" style="left:32px;top:130px;width:158px">
            <span class="onboard-note-head">
                <img src=format!("{ICONS}/notebook-pen.svg") alt=""/>"내 생각"
            </span>
            <span class="onboard-note-line" style="width:118px"></span>
            <span class="onboard-note-line" style="width:96px"></span>
            <span class="onboard-note-line" style="width:70px"></span>
        </div>
        {dot(285, 228, 20)}
        {dot(265, 254, 10)}
        {bubble("lightbulb", 275, 160, 52)}
    }
    .into_any(),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn steps_advance_then_finish() {
    assert_eq!(advance(1), Some(2));
    assert_eq!(advance(2), Some(3));
    assert_eq!(advance(3), None);
    assert_eq!(AFTER_ONBOARDING, Screen::Nickname);
  }

  #[test]
  fn out_of_range_steps_are_clamped() {
    assert_eq!(clamp_step(0), 1);
    assert_eq!(clamp_step(9), STEP_COUNT);
    assert_eq!(advance(0), Some(2));
    assert_eq!(advance(200), None);
    assert_eq!(retreat(1), 1);
    assert_eq!(retreat(3), 2);
  }

  #[test]
  fn onboarding_copy_matches_final_figma_frames() {
    assert_eq!(copy(1).title, "관심 분야 이슈를 한눈에");
    assert_eq!(copy(2).title, "하나의 이슈, 여러 개의 관점");
    assert_eq!(
      copy(3).body[0],
      "가장 중요하게 본 점을 고르거나 직접 적어 두면"
    );
    assert!(copy(2).subtle_background);
    assert!(!copy(1).subtle_background);
    assert!(!copy(3).subtle_background);
  }
}

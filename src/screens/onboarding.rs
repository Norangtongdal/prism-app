//! Splash and onboarding in Figma file `quVtmWRccVBXIxNPf3fXrY`:
//! `1:249`, `1:256`, `1:282`, and `1:323`.
//!
//! The 1.2-second splash timer and first-run routing stay in `app.rs`; this
//! module only renders the screens and owns the onboarding completion write.
use {
  crate::{
    components::{ButtonVariant, PrismButton},
    types::{CATEGORIES, Screen},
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

/// Frames `1:256`, `1:282`, and `1:323`, with the active app categories.
fn copy(step: u8) -> StepCopy {
  match clamp_step(step) {
    1 => StepCopy {
      title:             "관심 분야 이슈를 한눈에",
      body:              [
        "사회, 과학·기술, 교육 등 관심 있는 분야의",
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

/// A-SP01: brand background, white wordmark and slogan (Figma 1:249).
#[component]
pub fn Splash() -> impl IntoView {
  view! {
      <section class="splash" role="status" aria-label="Prism 시작 중">
          <span class="splash-wordmark" role="img" aria-label="Prism"></span>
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
                  <img src="public/brand/demo/x.svg" alt=""/>
              </button>
          </div>
          <div class="onboard-copy">
              <h1 class="onboard-title">{text.title}</h1>
              <p class="onboard-body">{text.body[0]}<br/>{text.body[1]}</p>
          </div>
          // The stage is the Figma Illustration frame (393x500). CSS scales it as
          // one piece to fit the space left between the copy and the actions, so
          // the art keeps its proportions and share of the screen on every device.
          <div class="onboard-illustration" aria-hidden="true">
              <div class="onboard-stage">{illustration(step)}</div>
          </div>
          <div class="onboard-actions">
              <PageIndicator step=step/>
              <PrismButton label=label.to_owned() variant=ButtonVariant::Primary on_click=move |_| go_next()/>
          </div>
      </section>
  }
}

/// Figma PageIndicator 1:153: active dot 20x8 brand, inactive 8x8, gap 8.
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

/// Inline coordinates are Figma px inside the 393x500 Illustration frame
/// (`.onboard-stage`), which CSS scales as a whole.
fn place(left: u16, top: u16, size: u16) -> String { format!("left:{left}px;top:{top}px;width:{size}px") }

/// A Figma `speech bubble` reason card: an 18px icon over two grey placeholder
/// lines, white body with a downward tail. The revised art carries no text.
fn reason(shape: &'static str, icon: &'static str, left: f32, top: f32, rotation: f32) -> impl IntoView {
  let style = if rotation == 0.0 {
    format!("left:{left}px;top:{top}px")
  } else {
    format!("left:{left}px;top:{top}px;transform:rotate({rotation}deg)")
  };
  view! {
      <span class="onboard-reason" style=style>
          <img class="onboard-reason-shape" src=format!("public/brand/demo/ob/{shape}.svg") alt=""/>
          <span class="onboard-reason-body">
              <img src=format!("public/brand/demo/ob/{icon}.svg") alt=""/>
              <span class="onboard-reason-line" style="width:64px"></span>
              <span class="onboard-reason-line" style="width:44px"></span>
          </span>
      </span>
  }
}

fn bubble(icon: &'static str, left: u16, top: u16, size: u16) -> impl IntoView {
  view! {
      <span class=format!("onboard-bubble is-{icon}") style=format!("{};height:{size}px", place(left, top, size))>
          <img src=format!("public/brand/demo/ob/{icon}.svg") alt=""/>
      </span>
  }
}

fn dot(file: &'static str, left: u16, top: u16, size: u16) -> impl IntoView {
  view! { <img class="onboard-bubble-dot" src=format!("public/brand/demo/ob/{file}.svg") alt="" style=format!("{};height:{size}px", place(left, top, size))/> }
}

fn character(file: &'static str, position: (u16, u16), size: (f32, f32), extra: &'static str) -> impl IntoView {
  let style = format!(
    "left:{}px;top:{}px;width:{}px;height:{}px",
    position.0, position.1, size.0, size.1
  );
  view! {
      <img class=format!("onboard-character {extra}") src=format!("public/brand/demo/{file}")
          alt="" style=style/>
  }
}

fn illustration(step: u8) -> AnyView {
  match clamp_step(step) {
    1 => view! {
        {character("ob/char-confident.webp", (153, 162), (210.0, 262.5), "")}
        {dot("dot10", 135, 248, 10)}
        {dot("dot16", 107, 218, 16)}
        {bubble("globe", 102, 106, 68)}
        {bubble("leaf", 58, 156, 56)}
        // Figma centers the chip row (left: 50%); the app's category count
        // differs from the frame's four chips, so center instead of a fixed left.
        <div class="onboard-chips is-decorative" style="top:448px">
            <span class="select-chip is-decorative is-highlighted"><img src="public/brand/demo/ob/check.svg" alt=""/>{CATEGORIES[0]}</span>
            <span class="select-chip is-decorative is-highlighted"><img src="public/brand/demo/ob/check.svg" alt=""/>{CATEGORIES[1]}</span>
            <span class="select-chip is-decorative">{CATEGORIES[2]}</span>
        </div>
    }
    .into_any(),
    // Several different reasons (사람/환경/경제) as icon-plus-placeholder cards,
    // not an O/X split: the opinion map groups comments by reason.
    2 => view! {
        {character("ob/char-stand.webp", (5, 167), (170.0, 212.5), "is-faded")}
        {character("ob/char-stand.webp", (223, 167), (170.0, 212.5), "is-faded is-mirrored")}
        {character("ob/char-hug.webp", (92, 273), (210.0, 210.0), "")}
        {reason("bubble-l", "users", 45.7723, 317.9804, -6.0)}
        {reason("bubble-c", "leaf2", 151.0, 196.0, 0.0)}
        {reason("bubble-r", "chart", 251.7234, 317.5974, 6.0)}
    }
    .into_any(),
    _ => view! {
        {character("ob/char-thinking.webp", (143, 264), (230.0, 230.0), "")}
        <div class="onboard-note" style="left:36.1885px;top:137.5985px;width:150px;height:88px;transform:rotate(-6deg)">
            <span class="onboard-note-head">
                <img src="public/brand/demo/ob/notebook.svg" alt=""/>"내 생각"
            </span>
            <span class="onboard-note-line" style="width:118px"></span>
            <span class="onboard-note-line" style="width:96px"></span>
            <span class="onboard-note-line" style="width:70px"></span>
        </div>
        {dot("dot20", 285, 228, 20)}
        {dot("dot10b", 265, 254, 10)}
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
    assert_eq!(
      copy(1).body,
      [
        "사회, 과학·기술, 교육 등 관심 있는 분야의",
        "핵심만 짧고 중립적으로 정리해 드려요",
      ]
    );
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

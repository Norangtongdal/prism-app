//! Section 08 settings (Figma IA23) with the block list (IA26), the
//! recommendation settings (IA25), the public nickname editor, the in-app
//! static notices list and the account controls (IA27). The screen renders
//! only: the loaded values and write slots live in the shell-owned
//! [`SettingsState`], so a request that is in flight while this screen unmounts
//! still lands and a second visit cannot start a duplicate write.
use {
  super::{
    logout::{Logout, LogoutContext},
    settings_actions::{connect, save_nickname, set_personalization, unblock},
    settings_logic::{
      BlocksBody, NICKNAME_MAX, SettingsView, blocked_count_label, blocked_on_label, blocks_body, requires_account,
      settings_title,
    },
    settings_state::SettingsState,
  },
  crate::{
    components::settings::{SettingsToggleData, SettingsToggleItem},
    records::{Load, thought_date},
    screens::states::{EmptyState, ErrorState, InlineAlert, SkeletonList},
    types::Screen,
  },
  leptos::prelude::*,
};

const SKELETON_ROWS: usize = 3;

/// One in-app notice. The source is an in-app static list (no API), and the
/// initial list is intentionally empty until there is content to publish.
struct Notice {
  title: &'static str,
  body:  &'static str,
}

const NOTICES: &[Notice] = &[];

/// The sub-page header with the Figma back affordance shared by every
/// destination.
#[component]
fn SubHeader(title: &'static str, on_back: Callback<()>) -> impl IntoView {
  view! {
    <header class="settings-header">
      <button type="button" class="text-button" aria-label="설정으로 돌아가기" on:click=move |_| on_back.run(())>"‹"</button>
      <h1>{title}</h1>
    </header>
  }
}

#[component]
pub fn Settings(state: SettingsState, interest_return_to: RwSignal<Screen>, logout: LogoutContext) -> impl IntoView {
  // Which destination is on screen is a pure UI concern of this visit, so it
  // stays local; everything a request touches is session-owned.
  let view = RwSignal::new(SettingsView::Main);
  connect(state);

  let go = move |target: SettingsView| view.set(target);
  let back = Callback::new(move |()| go(SettingsView::Main));

  let block_list = move || {
    let rows = match blocks_body(state.blocks.get()) {
      BlocksBody::Loading => view! { <div role="status" aria-busy="true" aria-label="차단 목록을 불러오는 중"><SkeletonList rows=SKELETON_ROWS/></div> }.into_any(),
      BlocksBody::Failed(message) => view! { <ErrorState title="차단 목록을 불러오지 못했어요" message=message retry_label="다시 시도" on_retry=move |()| { state.error.set(String::new()); state.reload.update(|value| *value = value.wrapping_add(1)); }/> }.into_any(),
      BlocksBody::Empty => view! { <EmptyState title="차단한 사용자가 없어요" message="댓글에서 사용자를 차단하면\n여기서 관리할 수 있어요" action_label="댓글 보러 가기" on_action=move |()| state.screen.set(Screen::Home)/> }.into_any(),
      BlocksBody::Ready(items) => view! { <ul class="blocked-list">
        {items.into_iter().map(|user| {
          let user_id = user.user_id;
          let remove = user.clone();
          view! { <li class="blocked-row">
            <span class="blocked-avatar" aria-hidden="true"><img src="public/brand/icons/user-round.svg" alt=""/></span>
            <span class="blocked-copy">
              <strong>{user.nickname.clone()}</strong>
              <span class="blocked-date">{blocked_on_label(&thought_date(user.created_at))}</span>
            </span>
            <button type="button" class="blocked-unblock"
              disabled=move || state.pending.with(|pending| pending.is_pending(user_id))
              on:click=move |_| unblock(state, remove.clone())>
              {move || if state.pending.with(|pending| pending.is_pending(user_id)) { "해제 중…" } else { "차단 해제" }}
            </button>
          </li> }
        }).collect_view()}
      </ul> }.into_any(),
    };
    view! { <SubHeader title=settings_title(SettingsView::Blocks) on_back=back/>{rows} }.into_any()
  };

  let recommendation_view = move || {
    let toggle = match state.personalization.get() {
      Load::Loading => view! { <div role="status" aria-busy="true" aria-label="추천 설정을 불러오는 중"><SkeletonList rows=1/></div> }.into_any(),
      Load::Failed(message) => view! { <ErrorState title="추천 설정을 불러오지 못했어요" message=message retry_label="다시 시도" on_retry=move |()| { state.error.set(String::new()); state.reload.update(|value| *value = value.wrapping_add(1)); }/> }.into_any(),
      Load::Ready(checked) => view! {
        <SettingsToggleItem
          props=SettingsToggleData {
            label: "개인화 추천".to_owned(),
            description: Some("관심 분야를 기준으로 이슈 순서와 추천 이유를 보여드려요".to_owned()),
            checked,
            // Serialized: the session-owned slot blocks a second write, and the
            // control mirrors that slot so a re-visit cannot start one either.
            disabled: state.recommendation_slot.with(|slot| slot.is_in_flight()),
          }
          on_toggle=move |next| set_personalization(state, next)/>
      }.into_any(),
    };
    let saving = move || state.recommendation_slot.with(|slot| slot.is_in_flight());
    view! {
      <SubHeader title=settings_title(SettingsView::Recommendation) on_back=back/>
      <div class="settings-body">
        {toggle}
        <p class="settings-description" aria-live="polite">
          {move || if saving() { "저장 중…".to_owned() } else { "추천 기준은 내 관심 분야 전체예요".to_owned() }}
        </p>
        <button type="button" class="prism-button prism-button--secondary" disabled=saving
          on:click=move |_| { interest_return_to.set(Screen::Settings); state.screen.set(Screen::Interests); }>
          "추천 기준(관심 분야) 변경"
        </button>
      </div>
    }
    .into_any()
  };

  let nickname_view = move || {
    let saving = move || state.nickname_slot.with(|slot| slot.is_in_flight());
    let body = match state.profile.get() {
      Load::Loading => view! { <div role="status" aria-busy="true" aria-label="닉네임을 불러오는 중"><SkeletonList rows=1/></div> }.into_any(),
      Load::Failed(message) => view! { <ErrorState title="닉네임을 불러오지 못했어요" message=message retry_label="다시 시도" on_retry=move |()| { state.error.set(String::new()); state.reload.update(|value| *value = value.wrapping_add(1)); }/> }.into_any(),
      Load::Ready(_) => view! {
        <label class="settings-field">
          <span class="settings-label">"공개 닉네임"</span>
          <input class="settings-nickname-input" type="text" maxlength=format!("{NICKNAME_MAX}")
            autocomplete="nickname" aria-label="공개 닉네임" disabled=saving
            prop:value=move || state.nickname_input.get()
            on:input=move |event| state.nickname_input.set(event_target_value(&event))/>
          <span class="settings-description">"댓글·프로필에는 여기서 정한 공개 닉네임이 표시돼요. 계정 이메일은 자동으로 공개되지 않아요. 같은 이름을 여러 명이 사용할 수 있어요."</span>
        </label>
        <button type="button" class="prism-button prism-button--primary" disabled=saving
          aria-busy=move || saving().to_string() on:click=move |_| save_nickname(state)>
          {move || if saving() { "저장 중" } else { "저장" }}
        </button>
      }.into_any(),
    };
    view! { <SubHeader title=settings_title(SettingsView::Nickname) on_back=back/><div class="settings-body">{body}</div> }.into_any()
  };

  let notices_view = move || {
    let notice_list = if NOTICES.is_empty() {
      view! { <EmptyState title="공지사항이 없어요" message="새로운 소식이 도착하면\n여기에 표시돼요"/> }.into_any()
    } else {
      view! { <ul class="settings-list">
        {NOTICES.iter().map(|notice| view! {
          <li class="settings-item">
            <span class="settings-copy">
              <span class="settings-label">{notice.title}</span>
              <span class="settings-description">{notice.body}</span>
            </span>
          </li> }).collect_view()}
      </ul> }
      .into_any()
    };
    view! { <SubHeader title=settings_title(SettingsView::Notices) on_back=back/>{notice_list} }.into_any()
  };

  let account_view = move || {
    view! {
      <SubHeader title=settings_title(SettingsView::Account) on_back=back/>
      <div class="settings-body">
        <p class="settings-description">"이 기기와 서버 세션에서 로그아웃합니다."</p>
        // The header control and this entry share one logout context, so the
        // server revoke flow and its failure handling stay identical.
        <Logout screen=state.screen token=state.token context=logout/>
      </div>
    }
    .into_any()
  };

  let settings_main = move || {
    let count = state.blocks.with(|current| match current {
      Load::Ready(items) => items.len(),
      _ => 0,
    });
    view! {
      <header class="settings-header"><h1>"설정"</h1></header>
      <ul class="settings-list">
        // Figma IA23 4067:13460 profile row; it opens the existing public
        // nickname editor (DEC-019/DEC-021), so no new account feature is added.
        <li class="settings-profile-row"><button type="button" class="settings-item settings-profile" on:click=move |_| go(SettingsView::Nickname)>
          <span class="settings-avatar" aria-hidden="true"></span>
          <span class="settings-copy"><span class="settings-label">{move || match state.profile.get() {
              Load::Ready(name) if !name.is_empty() => name,
              _ => "공개 닉네임".to_owned(),
            }}</span>
            <span class="settings-description">"공개 닉네임 · 설정하기"</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
        <li class="settings-section-gap" aria-hidden="true"></li>
        <li class="settings-section-label">"맞춤 설정"</li>
        <li><button type="button" class="settings-item" on:click=move |_| { interest_return_to.set(Screen::Settings); state.screen.set(Screen::Interests); }>
          <span class="settings-icon"><img src="public/brand/icons/layout-grid.svg" alt=""/></span>
          <span class="settings-copy"><span class="settings-label">"관심 분야"</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
        <li><button type="button" class="settings-item" on:click=move |_| go(SettingsView::Recommendation)>
          <span class="settings-icon"><img src="public/brand/icons/sliders-horizontal.svg" alt=""/></span>
          <span class="settings-copy"><span class="settings-label">"추천 설정"</span>
            <span class="settings-description">{move || match state.personalization.get() {
              Load::Ready(true) => "개인화 켜짐".to_owned(),
              Load::Ready(false) => "개인화 꺼짐".to_owned(),
              _ => String::new(),
            }}</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
        <li><button type="button" class="settings-item" on:click=move |_| go(SettingsView::Blocks)>
          <span class="settings-icon"><img src="public/brand/icons/user-round-x.svg" alt=""/></span>
          <span class="settings-copy"><span class="settings-label">"차단 목록"</span>
            <span class="settings-description">{blocked_count_label(count)}</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
        <li class="settings-section-gap" aria-hidden="true"></li>
        <li><button type="button" class="settings-item settings-item--plain" on:click=move |_| go(SettingsView::Notices)>
          <span class="settings-copy"><span class="settings-label">"공지사항"</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
        <li><button type="button" class="settings-item settings-item--plain" on:click=move |_| go(SettingsView::Account)>
          <span class="settings-copy"><span class="settings-label">"계정 관리"</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
      </ul>
    }.into_any()
  };

  view! { <section class="page settings">
    {move || {
      let current = view.get();
      // Account-only destinations prompt a token-less visitor instead of
      // rendering stale or empty private state; notices stay public.
      if requires_account(current) && state.token.get().is_none() {
        return view! {
          <SubHeader title=settings_title(current) on_back=back/>
          <EmptyState title="로그인하고 확인하세요" message="이 설정은 로그인한 뒤에\n사용할 수 있어요" action_label="로그인하기" on_action=move |()| state.screen.set(Screen::Login)/>
        }.into_any();
      }
      match current {
        SettingsView::Main => settings_main(),
        SettingsView::Blocks => block_list(),
        SettingsView::Recommendation => recommendation_view(),
        SettingsView::Nickname => nickname_view(),
        SettingsView::Notices => notices_view(),
        SettingsView::Account => account_view(),
      }
    }}
    {move || if state.error.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <InlineAlert message=state.error.get()/> }.into_any() }}
    {move || if state.toast.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <div class="toast" role="status">{state.toast.get()}<button type="button" on:click=move |_| state.toast.set(String::new())>"닫기"</button></div> }.into_any() }}
  </section> }
}

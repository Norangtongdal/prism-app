//! Section 08 settings (Figma IA23) with the block list (IA26), the
//! recommendation settings (IA25), the public nickname editor, the in-app
//! static notices list and the account controls (IA27). The screen renders
//! only: the loaded values and write slots live in the shell-owned
//! [`SettingsState`], so a request that is in flight while this screen unmounts
//! still lands and a second visit cannot start a duplicate write.
use {
  super::{
    logout::{Logout, LogoutContext},
    settings_actions::{connect, load_notices, set_personalization, unblock},
    settings_nickname::save_nickname,
    settings_logic::{
      BlocksBody, NICKNAME_MAX, NICKNAME_MIN, SUPPORT_URL, SettingsView, blocked_on_label, blocks_body,
      nickname_candidate, settings_title,
    },
    settings_state::SettingsState,
    settings_version::version_label,
  },
  crate::{
    api,
    components::settings::{SettingsToggleData, SettingsToggleItem},
    records::{Load, thought_date},
    screens::states::{EmptyState, ErrorState, InlineAlert, SkeletonList},
    types::{DocKind, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
};

const SKELETON_ROWS: usize = 3;
/// Shown in 설정 → 버전 정보. The compiled package version is the only value the
/// MVP displays (no build number, no server version).
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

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
pub fn Settings(
  state: SettingsState,
  nickname: RwSignal<Option<String>>,
  interest_return_to: RwSignal<Screen>,
  logout: LogoutContext,
) -> impl IntoView {
  // Which destination is on screen is a pure UI concern of this visit, so it
  // stays local; everything a request touches is session-owned.
  let view = RwSignal::new(SettingsView::Main);
  connect(state);

  // Notices are re-read on each visit to the notices view (and by its retry);
  // the loaded list lives in the shell-owned state. Only the row expansion is
  // screen-local UI state.
  let expanded = RwSignal::new(None::<i64>);
  // Spec 9-4: the settings toast (닉네임·차단 해제 확인) dismisses itself.
  crate::components::toast::auto_clear_message(state.toast);
  let go = move |target: SettingsView| {
    if target == SettingsView::Notices {
      load_notices(state);
    }
    view.set(target);
  };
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
          aria-busy=move || saving().to_string() on:click=move |_| save_nickname(state, nickname)>
          {move || if saving() { "저장 중" } else { "저장" }}
        </button>
      }.into_any(),
    };
    view! { <SubHeader title=settings_title(SettingsView::Nickname) on_back=back/><div class="settings-body">{body}</div> }.into_any()
  };

  let notices_view = move || {
    let notice_list = match state.notices.get() {
      Load::Loading => view! { <div role="status" aria-busy="true" aria-label="공지사항을 불러오는 중"><SkeletonList rows=SKELETON_ROWS/></div> }.into_any(),
      Load::Failed(message) => view! { <ErrorState title="공지사항을 불러오지 못했어요" message=message retry_label="다시 시도" on_retry=move |()| load_notices(state)/> }.into_any(),
      Load::Ready(items) => super::settings_notices::notice_items(items, expanded),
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

  // MVP D6: 약관·정책 opens the three static documents. Each document renders
  // its own title, pending-review notice, effective date and clauses.
  let policy_view = move || {
    view! {
      <SubHeader title=settings_title(SettingsView::Policy) on_back=back/>
      <ul class="settings-list">
        {[
          (DocKind::Terms, "서비스 이용약관"),
          (DocKind::Privacy, "개인정보 처리방침"),
          (DocKind::Licenses, "오픈소스 라이선스"),
        ].into_iter().map(|(kind, label)| view! {
          <li><button type="button" class="settings-item settings-item--plain"
            on:click=move |_| state.screen.set(Screen::Document(kind))>
            <span class="settings-copy"><span class="settings-label">{label}</span></span>
            <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
          </button></li>
        }).collect_view()}
      </ul>
    }
    .into_any()
  };

  // MVP G (8-14): the latest version is fetched once per visit; any failure
  // leaves it empty and the row shows the current app version only.
  let latest_version = state.latest_version;
  spawn_local(async move {
    if let Ok(Some(latest)) = api::fetch_latest_version().await {
      latest_version.set(Some(latest));
    }
  });
  let nickname_sheet = state.nickname_sheet;
  let open_nickname_sheet = move || {
    // Prefill with the current public nickname so the sheet edits the saved value.
    if let Load::Ready(name) = state.profile.get_untracked() {
      state.nickname_input.set(name);
    }
    state.error.set(String::new());
    nickname_sheet.set(true);
  };

  let settings_main = move || {
    view! {
      <header class="settings-header"><h1>"설정"</h1></header>
      <ul class="settings-list">
        // Figma 8010:1063 MVP 설정(간소화): 닉네임 · 약관·정책 · 문의하기 · 버전 정보.
        // MVP tier 3 (8-6): 닉네임 행 → 설정 위 시트에서 2~10자 수정 후 저장.
        <li class="settings-profile-row"><button type="button" class="settings-item settings-profile" on:click=move |_| open_nickname_sheet()>
          <span class="settings-avatar" aria-hidden="true"></span>
          <span class="settings-copy"><span class="settings-label">{move || match state.profile.get() {
              Load::Ready(name) if !name.is_empty() => name,
              _ => "닉네임".to_owned(),
            }}</span>
            <span class="settings-description">"닉네임으로 참여 중"</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
        <li class="settings-section-gap" aria-hidden="true"></li>
        // DEC-261124-settings-notices-row-b3e9: the notices row is the fifth row (spec said four).
        <li><button type="button" class="settings-item" on:click=move |_| go(SettingsView::Notices)>
          <span class="settings-copy"><span class="settings-label">"공지사항"</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
        <li><button type="button" class="settings-item" on:click=move |_| go(SettingsView::Policy)>
          <span class="settings-copy"><span class="settings-label">"약관·정책"</span></span>
          <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
        </button></li>
        // 문의하기: the external link comes from the single `SUPPORT_URL` config point in
        // settings_logic.rs. While it is unset the row stays disabled (user decision: "나중에").
        {match SUPPORT_URL {
          Some(url) => view! { <li><a class="settings-item" href=url target="_blank" rel="noopener noreferrer">
            <span class="settings-copy"><span class="settings-label">"문의하기 (카카오톡 채널)"</span></span>
            <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
          </a></li> }.into_any(),
          None => view! { <li><button type="button" class="settings-item" disabled
            aria-disabled="true" title="문의하기 준비 중">
            <span class="settings-copy"><span class="settings-label">"문의·개인정보 삭제 요청"</span>
              <span class="settings-description">"현재 접수 창구가 없어요. 제공 일정도 아직 정해지지 않았어요."</span></span>
          </button></li> }.into_any(),
        }}
        // MVP G (8-14): 현재 버전 + 최신 여부(API `GET /v1/app/version`). 조회 실패 시 현재 버전만.
        <li><div class="settings-item settings-item--plain">
          <span class="settings-copy"><span class="settings-label">"버전 정보"</span>
            {move || {
              let label = version_label(APP_VERSION, latest_version.get().as_deref());
              (!label.is_empty()).then(|| view! { <span class="settings-description">{label}</span> })
            }}
          </span>
          <span class="settings-version">{APP_VERSION}</span>
        </div></li>
      </ul>
    }.into_any()
  };

  view! { <section class="page settings">
    {move || match view.get() {
      SettingsView::Main => settings_main(),
      SettingsView::Blocks => block_list(),
      SettingsView::Recommendation => recommendation_view(),
      SettingsView::Nickname => nickname_view(),
      SettingsView::Notices => notices_view(),
      SettingsView::Account => account_view(),
      SettingsView::Policy => policy_view(),
    }}
    // While the 8-6 sheet is open its own input shows the error, so the page copy hides.
    {move || if state.error.get().is_empty() || nickname_sheet.get() { view! { <span></span> }.into_any() } else { view! { <InlineAlert message=state.error.get()/> }.into_any() }}
    {move || if state.toast.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <div class="toast" role="status">{state.toast.get()}<button type="button" on:click=move |_| state.toast.set(String::new())>"닫기"</button></div> }.into_any() }}
    <Show when=move || nickname_sheet.get()>
      <super::sheets::SheetShell open=Signal::derive(move || nickname_sheet.get())
        on_close=Callback::new(move |()| nickname_sheet.set(false))
        title="닉네임 수정" overlay_class="settings-sheet-overlay" section_class="settings-sheet">
        <label class="settings-field">
          <span class="settings-label">"공개 닉네임"</span>
          <input class="settings-nickname-input" type="text" maxlength=format!("{NICKNAME_MAX}")
            autocomplete="nickname" aria-label="공개 닉네임"
            prop:value=move || state.nickname_input.get()
            on:input=move |event| { state.nickname_input.set(event_target_value(&event)); state.error.set(String::new()); }/>
          <span class="settings-description">{format!("{NICKNAME_MIN}~{NICKNAME_MAX}자로 입력해 주세요. 계정 이메일은 자동으로 공개되지 않아요.")}</span>
        </label>
        {move || if state.error.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <InlineAlert message=state.error.get()/> }.into_any() }}
        <button type="button" class="prism-button prism-button--primary"
          disabled=move || nickname_candidate(&state.nickname_input.get()).is_none()
          on:click=move |_| save_nickname(state, nickname)>"저장"</button>
      </super::sheets::SheetShell>
    </Show>
  </section> }
}

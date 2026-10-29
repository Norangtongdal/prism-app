//! Section 08 settings (Figma IA23) with the block list (IA26) reachable from
//! the bottom nav and the comments filter sheet. Rows whose destinations are not
//! implemented stay disabled instead of implying behavior that does not exist.
use crate::{
    api,
    records::{thought_date, Load},
    screens::states::{EmptyState, ErrorState, InlineAlert, SkeletonList},
    types::{BlockedUser, Screen},
};
use leptos::{prelude::*, task::spawn_local};

const SKELETON_ROWS: usize = 3;

fn current_request(run: u64, generation: u64, active: Option<&str>, sent: &str) -> bool {
    run == generation && active == Some(sent)
}

/// Figma IA26 row caption: the blocked date plus the "차단" suffix.
pub fn blocked_on_label(date: &str) -> String {
    format!("{date} 차단")
}

/// Figma IA23 차단 목록 row caption: "3명".
pub fn blocked_count_label(count: usize) -> String {
    format!("{count}명")
}

/// Which block-list view to render. A guest has no list, and a failed fetch must
/// show an error — never a stale or misleadingly empty list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlocksView { Guest, Loading, Failed, Empty, Ready }

pub fn blocks_view(has_token: bool, load: &Load<Vec<BlockedUser>>) -> BlocksView {
    if !has_token { return BlocksView::Guest; }
    match load {
        Load::Loading => BlocksView::Loading,
        Load::Failed(_) => BlocksView::Failed,
        Load::Ready(items) if items.is_empty() => BlocksView::Empty,
        Load::Ready(_) => BlocksView::Ready,
    }
}

/// Drop a released block; the server response is the authority for the rest.
pub fn remove_blocked(items: &mut Vec<BlockedUser>, user_id: i64) {
    items.retain(|row| row.user_id != user_id);
}

#[component]
pub fn Settings(
    screen: RwSignal<Screen>,
    token: RwSignal<Option<String>>,
    interest_return_to: RwSignal<Screen>,
) -> impl IntoView {
    let blocked = RwSignal::new(false);
    let state = RwSignal::new(Load::<Vec<BlockedUser>>::Loading);
    let generation = RwSignal::new(0_u64);
    let retry = RwSignal::new(0_u32);
    let busy = RwSignal::new(None::<i64>);
    let error = RwSignal::new(String::new());
    let toast = RwSignal::new(String::new());

    // One fetch backs both the row caption and the IA26 sub-view; the
    // generation/session guard matches the other Activity tabs.
    Effect::new(move |_| {
        let _ = retry.get();
        let credential = token.get();
        generation.update(|value| *value = value.wrapping_add(1));
        let run = generation.get_untracked();
        busy.set(None);
        error.set(String::new());
        let Some(credential) = credential else { state.set(Load::Ready(Vec::new())); return; };
        state.set(Load::Loading);
        spawn_local(async move {
            let result = api::fetch_blocked_users(&credential).await;
            if current_request(run, generation.get_untracked(), token.get_untracked().as_deref(), &credential) {
                state.set(result.map(|items| items.items).map_or_else(Load::Failed, Load::Ready));
            }
        });
    });

    let unblock = move |user: BlockedUser| {
        let Some(credential) = token.get_untracked() else { screen.set(Screen::Login); return; };
        let run = generation.get_untracked();
        busy.set(Some(user.user_id));
        error.set(String::new());
        spawn_local(async move {
            let result = api::unblock_user(user.user_id, &credential).await;
            if !current_request(run, generation.get_untracked(), token.get_untracked().as_deref(), &credential) { return; }
            busy.set(None);
            match result {
                Ok(()) => {
                    state.update(|current| if let Load::Ready(items) = current { remove_blocked(items, user.user_id); });
                    toast.set("차단을 해제했어요".into());
                },
                Err(message) => error.set(message),
            }
        });
    };

    let block_list = move || {
        // A guest has no block list; prompt for login instead of an empty list.
        if blocks_view(token.get().is_some(), &state.get()) == BlocksView::Guest {
            return view! {
                <header class="settings-header">
                    <button type="button" class="text-button" aria-label="설정으로 돌아가기" on:click=move |_| blocked.set(false)>"‹"</button>
                    <h1>"차단 목록"</h1>
                </header>
                <EmptyState title="로그인하고 차단 목록을 관리하세요" message="댓글에서 사용자를 차단하면\n여기서 관리할 수 있어요" action_label="로그인하기" on_action=move |()| screen.set(Screen::Login)/>
            }.into_any();
        }
        let rows = match state.get() {
            Load::Loading => view! { <div role="status" aria-busy="true" aria-label="차단 목록을 불러오는 중"><SkeletonList rows=SKELETON_ROWS/></div> }.into_any(),
            Load::Failed(message) => view! { <ErrorState title="차단 목록을 불러오지 못했어요" message=message retry_label="다시 시도" on_retry=move |()| retry.update(|value| *value = value.wrapping_add(1))/> }.into_any(),
            Load::Ready(items) if items.is_empty() => view! { <EmptyState title="차단한 사용자가 없어요" message="댓글에서 사용자를 차단하면\n여기서 관리할 수 있어요" action_label="댓글 보러 가기" on_action=move |()| screen.set(Screen::Home)/> }.into_any(),
            Load::Ready(items) => view! { <ul class="blocked-list">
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
                            disabled=move || busy.get() == Some(user_id)
                            on:click=move |_| unblock(remove.clone())>
                            {move || if busy.get() == Some(user_id) { "해제 중…" } else { "차단 해제" }}
                        </button>
                    </li> }
                }).collect_view()}
            </ul> }.into_any(),
        };
        view! {
            <header class="settings-header">
                <button type="button" class="text-button" aria-label="설정으로 돌아가기" on:click=move |_| blocked.set(false)>"‹"</button>
                <h1>"차단 목록"</h1>
            </header>
            {rows}
        }.into_any()
    };

    let settings_main = move || {
        let count = state.with(|current| match current { Load::Ready(items) => items.len(), _ => 0 });
        view! {
            <header class="settings-header"><h1>"설정"</h1></header>
            <ul class="settings-list">
                <li><button type="button" class="settings-item" on:click=move |_| { interest_return_to.set(Screen::Settings); screen.set(Screen::Interests); }>
                    <span class="settings-icon"><img src="public/brand/icons/layout-grid.svg" alt=""/></span>
                    <span class="settings-copy"><span class="settings-label">"관심 분야"</span></span>
                    <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
                </button></li>
                <li><button type="button" class="settings-item" aria-disabled="true" aria-label="추천 설정 준비 중">
                    <span class="settings-icon"><img src="public/brand/icons/sliders-horizontal.svg" alt=""/></span>
                    <span class="settings-copy"><span class="settings-label">"추천 설정"</span>
                        <span class="settings-description">"준비 중"</span></span>
                </button></li>
                <li><button type="button" class="settings-item" on:click=move |_| blocked.set(true)>
                    <span class="settings-icon"><img src="public/brand/icons/user-round-x.svg" alt=""/></span>
                    <span class="settings-copy"><span class="settings-label">"차단 목록"</span>
                        <span class="settings-description">{blocked_count_label(count)}</span></span>
                    <img class="settings-chevron" src="public/brand/icons/chevron-right.svg" alt=""/>
                </button></li>
            </ul>
        }.into_any()
    };

    view! { <section class="page settings">
        {move || if blocked.get() { block_list() } else { settings_main() }}
        {move || if error.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <InlineAlert message=error.get()/> }.into_any() }}
        {move || if toast.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <div class="toast" role="status">{toast.get()}<button type="button" on:click=move |_| toast.set(String::new())>"닫기"</button></div> }.into_any() }}
    </section> }
}

#[cfg(test)]
mod tests {
    use super::{blocked_count_label, blocked_on_label, blocks_view, current_request, remove_blocked, BlocksView};
    use crate::{records::Load, types::BlockedUser};

    fn blocked(user_id: i64) -> BlockedUser {
        BlockedUser { user_id, nickname: "차단한 사용자".into(), created_at: 0 }
    }

    #[test]
    fn a_guest_or_a_failed_fetch_never_renders_a_block_list() {
        let ready = Load::Ready(vec![blocked(1)]);
        assert_eq!(blocks_view(false, &ready), BlocksView::Guest);
        assert_eq!(blocks_view(true, &Load::Loading), BlocksView::Loading);
        assert_eq!(blocks_view(true, &Load::Failed("boom".into())), BlocksView::Failed);
        assert_eq!(blocks_view(true, &Load::Ready(Vec::new())), BlocksView::Empty);
        assert_eq!(blocks_view(true, &ready), BlocksView::Ready);
    }

    #[test]
    fn releasing_a_block_drops_only_that_row() {
        let mut items = vec![blocked(1), blocked(2), blocked(3)];
        remove_blocked(&mut items, 2);
        assert_eq!(items.iter().map(|row| row.user_id).collect::<Vec<_>>(), vec![1, 3]);
        remove_blocked(&mut items, 99);
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn block_requests_are_scoped_to_current_generation_and_session() {
        assert!(current_request(2, 2, Some("account-a"), "account-a"));
        assert!(!current_request(1, 2, Some("account-a"), "account-a"));
        assert!(!current_request(2, 2, Some("account-b"), "account-a"));
    }

    #[test]
    fn block_rows_use_the_figma_captions() {
        assert_eq!(blocked_on_label("10월 20일"), "10월 20일 차단");
        assert_eq!(blocked_count_label(0), "0명");
        assert_eq!(blocked_count_label(3), "3명");
    }
}

//! Saved Activity tab: issue-level cards, immediate unsave, and account-safe
//! refresh.
use {
  crate::{
    api,
    records::{ActivityTabs, Load},
    screens::{
      HomeContext, HomeIssueCard,
      home::saved_issue_ids,
      states::{EmptyState, ErrorState, InlineAlert, SkeletonList},
    },
    types::{ActivitySavedIssue, Screen},
  },
  leptos::{
    prelude::{IsDisposed, *},
    task::spawn_local,
  },
};

const SKELETON_ROWS: usize = 3;

fn current_request(run: u64, generation: u64, active: Option<&str>, sent: &str) -> bool {
  run == generation && active == Some(sent)
}

/// Whether a request that already started still belongs to the current session.
/// Shell-owned values only, so it stays valid after this screen unmounted.
fn same_session(session_generation: u32, active: Option<&str>, sent: &str) -> bool {
  crate::session::generation() == session_generation && active == Some(sent)
}

/// Restore a failed release into the server's order (`saved_at` DESC, see
/// prism-api `activity.ts:savedIssues`) instead of a stale positional index, so
/// concurrent releases cannot reorder the list. A duplicate is never inserted.
pub fn restore_saved(items: &mut Vec<ActivitySavedIssue>, item: ActivitySavedIssue) {
  let key = item.issue_id.unwrap_or(item.issue.id);
  if items
    .iter()
    .any(|saved| saved.issue_id.unwrap_or(saved.issue.id) == key)
  {
    return;
  }
  let saved_at = item.saved_at.unwrap_or(i64::MIN);
  let position = items
    .iter()
    .position(|saved| saved.saved_at.unwrap_or(i64::MIN) < saved_at)
    .unwrap_or(items.len());
  items.insert(position, item);
}

/// Saved issues are off (user decision 2026-12-08: the bottom nav no longer
/// offers them). The list, its release flow and its fixtures stay in this file so
/// the feature can come back without rewriting them; a visit only shows the
/// notice and the activity strip's remaining tabs. Flipping this to `true` is the
/// whole revival.
fn saved_issues_active() -> bool { false }

#[component]
pub fn Saved(
  screen: RwSignal<Screen>,
  token: RwSignal<Option<String>>,
  selected: RwSignal<Option<crate::types::Article>>,
  positions: RwSignal<[i32; 3]>,
  home_context: HomeContext,
) -> AnyView {
  if !saved_issues_active() {
    return view! { <section class="page activity">
        <h1>"내 활동"</h1>
        <ActivityTabs screen=screen current=Screen::Saved/>
        <EmptyState title="저장한 이슈는 지금 사용할 수 없어요" message="내 댓글과 생각 기록은 그대로 볼 수 있어요" action_label="내 댓글 보기"
            on_action=move |()| screen.set(Screen::ActivityComments)/>
    </section> }.into_any();
  }
  let _ = selected;
  #[cfg(debug_assertions)]
  let fixture = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::activity_fixture);
  #[cfg(not(debug_assertions))]
  let initial: Option<Load<Vec<ActivitySavedIssue>>> = None;
  #[cfg(debug_assertions)]
  let initial = fixture.and_then(saved_fixture);
  #[cfg(debug_assertions)]
  let is_guest = fixture == Some(crate::debug::ActivityFixture::Guest);
  #[cfg(debug_assertions)]
  let fixture_member = matches!(
    fixture,
    Some(
      crate::debug::ActivityFixture::Saved
        | crate::debug::ActivityFixture::SavedOld
        | crate::debug::ActivityFixture::SavedEmpty
    )
  );
  #[cfg(not(debug_assertions))]
  let is_guest = false;
  #[cfg(not(debug_assertions))]
  let fixture_member = false;
  let state = RwSignal::new(initial.unwrap_or(Load::<Vec<ActivitySavedIssue>>::Loading));
  let generation = RwSignal::new(0_u64);
  let retry = RwSignal::new(0_u32);
  // One entry per release in flight: a single slot could not own two
  // concurrent releases, so an earlier response would free a later one.
  let busy = RwSignal::new(Vec::<i64>::new());
  let notice = RwSignal::new(String::new());
  let action_error = RwSignal::new(String::new());

  Effect::new(move |_| {
    let _ = retry.get();
    #[cfg(debug_assertions)]
    if fixture.is_some() {
      return;
    }
    let key = token.get();
    generation.update(|value| *value = value.wrapping_add(1));
    let run = generation.get_untracked();
    state.set(Load::Loading);
    busy.update(|ids| ids.clear());
    action_error.set(String::new());
    // Session invalidation is owned by the shell-level saved load
    // (`home_feed::connect`); this tab only publishes its own snapshots. The
    // epoch is read before the request so a snapshot that predates a release
    // is dropped instead of restoring it.
    let Some(key) = key else {
      return;
    };
    let ticket = std::cell::Cell::new(None);
    home_context
      .state
      .saved
      .update(|shared| ticket.set(Some(shared.begin_load())));
    let ticket = ticket.get();
    let session_generation = crate::session::generation();
    spawn_local(async move {
      let result = api::fetch_saved_issues(&key).await;
      // The shared set is shell-owned, so publish its snapshot even if this
      // screen unmounted — as long as the session still matches. Only the
      // local UI needs the disposed guard (a disposed signal panics on read).
      if let Ok(items) = &result {
        if let Some(ticket) = ticket {
          if same_session(
            session_generation,
            home_context.token.get_untracked().as_deref(),
            &key,
          ) {
            home_context
              .state
              .saved
              .update(|shared| shared.apply_snapshot(saved_issue_ids(&items.items), ticket));
          }
        }
      }
      if state.is_disposed() {
        return;
      }
      if !current_request(
        run,
        generation.get_untracked(),
        token.get_untracked().as_deref(),
        &key,
      ) {
        return;
      }
      match result {
        Ok(items) => state.set(Load::Ready(items.items)),
        Err(message) => state.set(Load::Failed(message)),
      }
    });
  });

  let unsave = move |item: ActivitySavedIssue| {
    let Some(key) = token.get_untracked() else {
      screen.set(Screen::Login);
      return;
    };
    let issue_key = item.issue_id.unwrap_or(item.issue.id);
    let run = generation.get_untracked();
    let is_issue = item.issue_id.is_some();
    // A release owns its row in the shared set too, so another screen cannot
    // start a second request for the same issue while this one is in flight.
    if busy.with(|ids| ids.contains(&issue_key)) {
      return;
    }
    if is_issue
      && home_context
        .state
        .saved
        .with(|shared| shared.is_pending(issue_key))
    {
      return;
    }
    busy.update(|ids| ids.push(issue_key));
    action_error.set(String::new());
    let article_id = item
      .issue
      .articles
      .first()
      .map(|article| article.id)
      .unwrap_or(issue_key);
    if is_issue {
      home_context
        .state
        .saved
        .update(|shared| shared.begin(issue_key, false));
    }
    state.update(|current| {
      if let Load::Ready(items) = current {
        items.retain(|saved| saved.issue_id.unwrap_or(saved.issue.id) != issue_key);
      }
    });
    let session_generation = crate::session::generation();
    spawn_local(async move {
      let result = if is_issue {
        api::unsave_issue(issue_key, &key).await
      } else {
        api::unsave_saved_article(article_id, &key).await
      };
      // The shared set is shell-owned, so this release must finish even if
      // the screen unmounted or the request went stale: otherwise the row
      // stays pending forever and can never be toggled again. Only the same
      // session may complete it.
      if is_issue
        && same_session(
          session_generation,
          home_context.token.get_untracked().as_deref(),
          &key,
        )
      {
        match &result {
          Ok(_) => home_context
            .state
            .saved
            .update(|shared| shared.settle(issue_key, false)),
          Err(_) => home_context
            .state
            .saved
            .update(|shared| shared.abandon(issue_key)),
        }
      }
      // Local UI only while this screen is mounted.
      if state.is_disposed() {
        return;
      }
      if !current_request(
        run,
        generation.get_untracked(),
        token.get_untracked().as_deref(),
        &key,
      ) {
        return;
      }
      busy.update(|ids| ids.retain(|id| *id != issue_key));
      match result {
        // The release already owns this row, so the optimistic removal
        // stands. A response snapshot is never written back wholesale:
        // with two releases in flight it would restore the other one.
        Ok(_) => notice.set("저장을 해제했어요".into()),
        Err(message) => {
          state.update(|current| {
            if let Load::Ready(items) = current {
              restore_saved(items, item);
            }
          });
          action_error.set(message);
        },
      }
    });
  };

  let list_view = move || {
    match state.get() {
        Load::Loading => view! { <div role="status" aria-busy="true" aria-label="저장한 이슈를 불러오는 중"><SkeletonList rows=SKELETON_ROWS/></div> }.into_any(),
        Load::Failed(message) => view! { <ErrorState title="저장한 이슈를 불러오지 못했어요" message=message retry_label="다시 시도" on_retry=move |()| retry.update(|value| *value = value.wrapping_add(1))/> }.into_any(),
        Load::Ready(items) if items.is_empty() => view! { <EmptyState title="저장한 이슈가 없어요" message="관심 있는 이슈를 저장하면\n여기서 다시 볼 수 있어요" action_label="이슈 둘러보기" on_action=move |()| screen.set(Screen::Home)/> }.into_any(),
        Load::Ready(items) => view! { <ul class="saved-list activity-saved-list">
            {items.into_iter().map(|item| {
                let remove = item.clone();
                let issue_key = item.issue_id.unwrap_or(item.issue.id);
                view! { <HomeIssueCard context=home_context issue=item.issue.clone() is_saved=true is_new=item.is_new
                        pending=Signal::derive(move || busy.with(|ids| ids.contains(&issue_key)))
                        on_unsave=Callback::new(move |()| unsave(remove.clone()))/>
                }
            }).collect_view()}
        </ul> }.into_any(),
    }
  };

  view! { <section class="page activity">
      <h1>"내 활동"</h1>
      <ActivityTabs screen=screen current=Screen::Saved/>
      {move || if is_guest || (token.get().is_none() && !fixture_member) {
          view! { <EmptyState title="로그인하고 내 활동을 모아보세요" message="저장한 이슈와 내 댓글, 생각 기록을 한곳에서 볼 수 있어요." action_label="로그인하기" on_action=move |()| screen.set(Screen::Login)/> }.into_any()
      } else { view! { <>
          {move || (!action_error.get().is_empty()).then(|| view! { <InlineAlert message=action_error.get()/> })}
          <crate::records::ActivityScrollPane index=0 positions=positions>{list_view}</crate::records::ActivityScrollPane>
          {move || if notice.get().is_empty() { view! { <span></span> }.into_any() } else { view! {
              <div class="toast" role="status"><span>{notice.get()}</span><button type="button" class="text-button" aria-label="알림 닫기" on:click=move |_| notice.set(String::new())>"닫기"</button></div>
          }.into_any() }}
      </> }.into_any() }}
  </section> }
  .into_any()
}

#[cfg(debug_assertions)]
fn saved_fixture(fixture: crate::debug::ActivityFixture) -> Option<Load<Vec<ActivitySavedIssue>>> {
  use crate::types::{Article, Issue};
  if !matches!(
    fixture,
    crate::debug::ActivityFixture::Saved
      | crate::debug::ActivityFixture::SavedOld
      | crate::debug::ActivityFixture::SavedEmpty
  ) {
    return None;
  }
  if fixture == crate::debug::ActivityFixture::SavedEmpty {
    return Some(Load::Ready(Vec::new()));
  }
  let now = (js_sys::Date::now() / 1000.0) as i64;
  let article = Article {
    id:            901,
    title:         "주말 도심 차량 통행 제한 검토".into(),
    url:           "https://example.com/debug-activity".into(),
    provider:      "출처 1".into(),
    category:      "사회".into(),
    published_at:  "2026-10-29".into(),
    summary:       Some("대기질 개선과 교통 영향을 함께 살펴봅니다.".into()),
    ai_generated:  true,
    summary_model: Some("debug".into()),
    image_url:     None,
    video_url:     None,
  };
  let issue = Issue {
    updates: Vec::new(),
    image_url: None,
    change_note: None,
    id: 90,
    title: "주말 도심 차량 통행 제한 검토".into(),
    category: "사회 · 환경".into(),
    updated_at: now - 600,
    summary: Some(
      "지자체가 대기질 개선을 위해 주말 통행 제한을 검토 중이다. 시민 의견 수렴 일정이 새로 안내됐다.".into(),
    ),
    ai_generated: true,
    summary_model: Some("debug".into()),
    comment_count: 31,
    recommendation_interest: None,
    articles: vec![article],
    briefing: None,
  };
  Some(Load::Ready(vec![ActivitySavedIssue {
    issue,
    issue_id: Some(90),
    saved_at: Some(now - 1800),
    is_new: fixture == crate::debug::ActivityFixture::Saved,
  }]))
}

#[cfg(test)]
mod tests {
  use {
    super::{current_request, restore_saved},
    crate::types::{ActivitySavedIssue, Article, Issue},
  };

  fn saved_item(id: i64, saved_at: i64) -> ActivitySavedIssue {
    ActivitySavedIssue {
      issue:    Issue {
        updates: Vec::new(),
        image_url: None,
        change_note: None,
        id,
        title: "제목".into(),
        category: "사회".into(),
        updated_at: 0,
        summary: None,
        ai_generated: false,
        summary_model: None,
        comment_count: 0,
        recommendation_interest: None,
        articles: vec![Article {
          id,
          title: "기사".into(),
          url: "https://example.com/a".into(),
          provider: "출처".into(),
          category: "사회".into(),
          published_at: "2026-10-29".into(),
          summary: None,
          ai_generated: false,
          summary_model: None,
          image_url: None,
          video_url: None,
        }],
        briefing: None,
      },
      issue_id: Some(id),
      saved_at: Some(saved_at),
      is_new:   false,
    }
  }

  #[test]
  fn saved_requests_are_scoped_to_current_generation_and_session() {
    assert!(current_request(4, 4, Some("account-a"), "account-a"));
    assert!(!current_request(3, 4, Some("account-b"), "account-a"));
    assert!(!current_request(4, 4, Some("account-b"), "account-a"));
  }

  #[test]
  fn a_failed_release_restores_the_row_in_the_server_order() {
    let mut items = vec![saved_item(3, 300), saved_item(1, 100)];
    restore_saved(&mut items, saved_item(2, 200));
    assert_eq!(
      items.iter().map(|item| item.issue.id).collect::<Vec<_>>(),
      vec![3, 2, 1]
    );
    // Restoring a row that is already present never duplicates it.
    restore_saved(&mut items, saved_item(2, 200));
    assert_eq!(items.len(), 3);
  }
}

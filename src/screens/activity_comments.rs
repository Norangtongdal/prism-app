//! Activity tab listing the signed-in user's own non-deleted comments.
use {
  crate::{
    api,
    components::comments::{ActionConfirm, ActivityCard, ActivityCardData, CommentMenu, MenuAction},
    records::{ActivityTabs, Load},
    screens::states::InlineAlert,
    types::{ActivityComment, Article, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
};

fn current_request(run: u64, generation: u64, active: Option<&str>, sent: &str) -> bool {
  run == generation && active == Some(sent)
}

/// True when a reaction toggle for `comment_id` may start. The row must not
/// already have an in-flight request: a second tap would toggle twice on the
/// server and the two responses could land out of order, leaving the chip out
/// of sync with the authoritative count.
fn reaction_allowed(inflight: &[i64], comment_id: i64) -> bool { !inflight.contains(&comment_id) }

#[component]
pub fn ActivityComments(
  screen: RwSignal<Screen>,
  token: RwSignal<Option<String>>,
  selected: RwSignal<Option<Article>>,
  /// Cleared on article-only entries: comment rows carry no issue id, so the
  /// detail screen must use its list-scan fallback instead of a stale id.
  selected_issue: RwSignal<Option<i64>>,
  reply_target: RwSignal<Option<i64>>,
  positions: RwSignal<[i32; 3]>,
) -> AnyView {
  #[cfg(debug_assertions)]
  if let Some(fixture @ (crate::debug::ActivityFixture::Comments | crate::debug::ActivityFixture::CommentsEmpty)) =
    crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::activity_fixture)
  {
    return comments_fixture(fixture, screen);
  }
  let state = RwSignal::new(Load::<Vec<ActivityComment>>::Loading);
  let generation = RwSignal::new(0_u64);
  let refresh = RwSignal::new(0_u32);
  let selected_menu = RwSignal::new(None::<i64>);
  let editing_id = RwSignal::new(None::<i64>);
  let editing_body = RwSignal::new(String::new());
  let error = RwSignal::new(String::new());
  let toast = RwSignal::new(String::new());
  // Spec 9-4: the toast dismisses itself after the shared 2–3 second window.
  crate::components::toast::auto_clear_message(toast);
  let pending = RwSignal::new(false);
  let delete_id = RwSignal::new(None::<i64>);
  let reactions_inflight = RwSignal::new(Vec::<i64>::new());

  Effect::new(move |_| {
    let _ = refresh.get();
    let credential = token.get();
    generation.update(|value| *value = value.wrapping_add(1));
    let run = generation.get_untracked();
    state.set(Load::Loading);
    selected_menu.set(None);
    let Some(credential) = credential else {
      state.set(Load::Ready(Vec::new()));
      return;
    };
    spawn_local(async move {
      let result = api::fetch_my_comments(&credential).await;
      if current_request(
        run,
        generation.get_untracked(),
        token.get_untracked().as_deref(),
        &credential,
      ) {
        state.set(
          result
            .map(|items| items.items)
            .map_or_else(Load::Failed, Load::Ready),
        );
      }
    });
  });

  let open_comment = move |item: ActivityComment| {
    let generation_now = generation.get_untracked();
    let target_comment = item.parent_id.unwrap_or(item.id);
    error.set(String::new());
    spawn_local(async move {
      let result = api::request::<Article>(
        "GET",
        &format!("/v1/articles/{}", item.article_id),
        None,
        None::<&()>,
      )
      .await;
      if generation.get_untracked() != generation_now {
        return;
      }
      match result {
        Ok(article) => {
          selected.set(Some(article));
          reply_target.set(Some(target_comment));
          screen.set(Screen::Comments);
        },
        Err(message) => error.set(message),
      }
    });
  };

  let handle_menu = move |(comment_id, action): (i64, MenuAction)| {
    selected_menu.set(None);
    match action {
      MenuAction::Edit => {
        let body = state
          .with(|items| match items {
            Load::Ready(items) => items
              .iter()
              .find(|item| item.id == comment_id)
              .map(|item| item.body.clone()),
            _ => None,
          })
          .unwrap_or_default();
        editing_id.set(Some(comment_id));
        editing_body.set(body);
        error.set(String::new());
      },
      MenuAction::Delete => delete_id.set(Some(comment_id)),
      _ => {},
    }
  };

  let save_edit = move |comment_id: i64| {
    let Some(credential) = token.get_untracked() else {
      screen.set(Screen::Login);
      return;
    };
    let text = editing_body.get_untracked().trim().to_owned();
    if text.is_empty() || text.chars().count() > 1000 {
      error.set("내용은 1~1000자로 입력해 주세요.".into());
      return;
    }
    pending.set(true);
    error.set(String::new());
    spawn_local(async move {
      match api::edit_comment(comment_id, &text, &credential).await {
        Ok(_) => {
          pending.set(false);
          editing_id.set(None);
          refresh.update(|value| *value = value.wrapping_add(1));
        },
        Err(message) => {
          pending.set(false);
          error.set(message);
        },
      }
    });
  };

  let toggle_reaction = move |item: ActivityComment| {
    let Some(credential) = token.get_untracked() else {
      screen.set(Screen::Login);
      return;
    };
    if !reaction_allowed(&reactions_inflight.get_untracked(), item.id) {
      return;
    }
    let run = generation.get_untracked();
    reactions_inflight.update(|ids| ids.push(item.id));
    error.set(String::new());
    spawn_local(async move {
      let result = api::toggle_reaction(item.article_id, item.id, &credential).await;
      reactions_inflight.update(|ids| ids.retain(|id| *id != item.id));
      // Ownership + session guard, matching the list fetch: a response
      // from a previous generation or a replaced account must not touch
      // the list now on screen.
      if !current_request(
        run,
        generation.get_untracked(),
        token.get_untracked().as_deref(),
        &credential,
      ) {
        return;
      }
      match result {
        Ok(reaction) => state.update(|current| {
          if let Load::Ready(items) = current {
            if let Some(row) = items.iter_mut().find(|row| row.id == item.id) {
              row.reacted = reaction.reacted;
              row.reaction_count = reaction.count;
            }
          }
        }),
        Err(message) => error.set(message),
      }
    });
  };

  let delete_comment = move || {
    let Some(comment_id) = delete_id.get_untracked() else {
      return;
    };
    let Some(credential) = token.get_untracked() else {
      screen.set(Screen::Login);
      return;
    };
    delete_id.set(None);
    pending.set(true);
    spawn_local(async move {
      match api::delete_comment(comment_id, &credential).await {
        Ok(()) => {
          pending.set(false);
          toast.set("댓글을 삭제했어요".into());
          refresh.update(|value| *value = value.wrapping_add(1));
        },
        Err(message) => {
          pending.set(false);
          error.set(message);
        },
      }
    });
  };

  let list = move || {
    match state.get() {
        Load::Loading => view! { <p class="state" role="status" aria-busy="true">"내 댓글을 불러오는 중…"</p> }.into_any(),
        Load::Failed(message) => view! { <div role="alert"><p>{message}</p><button type="button" on:click=move |_| refresh.update(|value| *value = value.wrapping_add(1))>"다시 시도"</button></div> }.into_any(),
        Load::Ready(items) if items.is_empty() => crate::records::empty_state("아직 남긴 댓글이 없어요", "이슈를 읽고 내 생각을 나눠보세요.", "이슈 둘러보기", screen, Screen::Home),
        Load::Ready(items) => view! { <ul class="activity-comments-list">
            {items.into_iter().map(|item| {
                let for_open = item.clone(); let for_body = item.clone(); let for_reply = item.clone(); let for_react = item.clone();
                let comment_id = item.id;
                if editing_id.get() == Some(comment_id) {
                    view! { <li class="activity-comment-edit"><strong>{item.issue_title}</strong><form on:submit=move |event| { event.prevent_default(); save_edit(comment_id); }>
                        <textarea maxlength=1000 prop:value=move || editing_body.get() on:input=move |event| editing_body.set(event_target_value(&event))></textarea>
                        <p role="alert" class="form-error">{move || error.get()}</p>
                        <button type="button" on:click=move |_| editing_id.set(None)>"취소"</button>
                        <button type="submit" disabled=move || pending.get()>{move || if pending.get() { "처리 중" } else { "저장" }}</button>
                    </form></li> }.into_any()
                } else {
                    view! { <li><ActivityCard props=ActivityCardData {
                        issue_title:item.issue_title, body:item.body, time:crate::components::comments::format_time(item.created_at),
                        reaction_count:item.reaction_count, reply_count:item.reply_count, reacted:item.reacted,
                    }
                        on_open_issue=Callback::new({ let row=for_open; move |()| {
                            let item=row.clone(); spawn_local(async move {
                                match api::request::<Article>("GET", &format!("/v1/articles/{}", item.article_id), None, None::<&()>).await {
                                    Ok(article) => { selected.set(Some(article)); selected_issue.set(None); screen.set(Screen::Briefing); }
                                    Err(message) => error.set(message),
                                }
                            });
                        }})
                        on_open_comment=Callback::new({ let row=for_body; let open=open_comment; move |()| open(row.clone()) })
                        on_reply=Callback::new({ let row=for_reply; let open=open_comment; move |()| open(row.clone()) })
                        on_react=Callback::new({ let row=for_react; let react=toggle_reaction; move |()| react(row.clone()) })
                        on_more=Callback::new(move |()| selected_menu.set(Some(comment_id)))/>
                        {move || (selected_menu.get() == Some(comment_id)).then(|| view! { <CommentMenu mine=true on_action=Callback::new(move |action| handle_menu((comment_id, action))) on_close=Callback::new(move |()| selected_menu.set(None))/> })}
                    </li> }.into_any()
                }
            }).collect_view()}
        </ul> }.into_any(),
    }
  };

  view! { <section class="page activity">
        <h1>"내 활동"</h1><ActivityTabs screen=screen current=Screen::ActivityComments/>
        {move || if token.get().is_none() {
            crate::records::empty_state("로그인하고 내 활동을 모아보세요", "저장한 이슈와 내 댓글, 생각 기록을 한곳에서 볼 수 있어요.", "로그인하기", screen, Screen::Login)
        } else { view! { <>
            {move || if error.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <InlineAlert message=error.get()/> }.into_any() }}
            <crate::records::ActivityScrollPane index=1 positions=positions>{list()}</crate::records::ActivityScrollPane>
            {move || if toast.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <div class="toast" role="status">{toast.get()}<button type="button" on:click=move |_| toast.set(String::new())>"닫기"</button></div> }.into_any() }}
        </> }.into_any() }}
        {move || delete_id.get().map(|_| view! { <ActionConfirm title="댓글을 삭제할까요?".into() message="삭제한 댓글은 되돌릴 수 없어요.".into() confirm_label="삭제".into() cancel_label="취소".into() tone="danger"
            on_confirm=Callback::new(move |()| delete_comment()) on_cancel=Callback::new(move |()| delete_id.set(None))/> }.into_any())}
    </section> }.into_any()
}

#[cfg(debug_assertions)]
fn comments_fixture(fixture: crate::debug::ActivityFixture, screen: RwSignal<Screen>) -> AnyView {
  let empty = fixture == crate::debug::ActivityFixture::CommentsEmpty;
  view! { <section class="page activity">
        <h1>"내 활동"</h1><ActivityTabs screen=screen current=Screen::ActivityComments/>
        {if empty { crate::records::empty_state("아직 남긴 댓글이 없어요", "이슈를 읽고 내 생각을 나눠보세요.", "이슈 둘러보기", screen, Screen::Home).into_any() }
         else { view! { <ul class="activity-comments-list"><li><ActivityCard props=ActivityCardData {
            issue_title:"주말 도심 차량 통행 제한 검토".into(), body:"주말 통행 제한으로 대기질이 나아지면 건강에도 도움이 될 것 같아요.".into(),
            time:"10분 전".into(), reaction_count:3, reply_count:2, reacted:false,
         } on_open_issue=Callback::new(|()| {}) on_open_comment=Callback::new(|()| {}) on_react=Callback::new(|()| {}) on_reply=Callback::new(|()| {}) on_more=Callback::new(|()| {})/></li></ul> }.into_any() }}
    </section> }.into_any()
}

#[cfg(test)]
mod tests {
  use super::{current_request, reaction_allowed};

  #[test]
  fn reaction_toggles_are_guarded_per_row() {
    assert!(reaction_allowed(&[], 7));
    assert!(!reaction_allowed(&[7], 7));
    assert!(reaction_allowed(&[8], 7));
    assert!(reaction_allowed(&[7, 8], 9));
  }

  #[test]
  fn comment_requests_are_scoped_to_current_generation_and_session() {
    assert!(current_request(4, 4, Some("account-a"), "account-a"));
    assert!(!current_request(3, 4, Some("account-a"), "account-a"));
    assert!(!current_request(4, 4, Some("account-b"), "account-a"));
  }
}

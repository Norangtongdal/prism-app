//! Live Comments screen wiring and mutation flows.
use {
  super::{
    comments_render::{find_comment, find_comment_mut, update_comment_reaction},
    comments_state::{ActiveSheet, CommentsState, CommentsUiState},
  },
  crate::{
    api,
    components::comments::{MenuAction, has_reply_content, validate_body},
    types::{CommentSort, ReportReason, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
  wasm_bindgen::JsCast,
};
#[component]
pub fn Comments(
  screen: RwSignal<Screen>,
  #[prop(optional)] token: Option<RwSignal<Option<String>>>,
  #[prop(optional)] selected: Option<RwSignal<Option<crate::types::Article>>>,
  #[prop(optional)] selected_issue: Option<RwSignal<Option<i64>>>,
  #[prop(optional)] login_return_to: Option<RwSignal<Option<Screen>>>,
  #[prop(optional)] draft_dirty: Option<RwSignal<bool>>,
  #[prop(optional)] leave_to: Option<RwSignal<Option<Screen>>>,
  #[prop(optional)] thought_draft: Option<RwSignal<Option<String>>>,
  #[prop(optional)] cluster_filter: Option<RwSignal<Option<String>>>,
  #[prop(optional)] thought_buffer_open: Option<RwSignal<bool>>,
  #[prop(optional)] initial_reply_id: Option<RwSignal<Option<i64>>>,
  /// App-owned composer draft text and applied-draft notice. The hand-off and the
  /// leave guard are session state, so the text survives a Comments remount;
  /// without the props (fixtures, standalone mounts) the local signals are used.
  #[prop(optional)] composer_draft: Option<RwSignal<String>>,
  #[prop(optional)] applied_draft_notice: Option<RwSignal<String>>,
  #[prop(optional)] draft_origin: Option<RwSignal<Option<String>>>,
  #[prop(optional)] saved: Option<RwSignal<super::home::SavedState>>,
) -> impl IntoView {
  // Keeps the sticky input bar above the iOS keyboard (DEC-261119-sticky-entry-9c3d).
  super::comments_keyboard::track_keyboard_inset();
  // The login return target is only read by the debug fixture mount.
  #[cfg(not(debug_assertions))]
  let _ = login_return_to;
  let CommentsUiState {
    comments,
    issue_header,
    issue_id,
    issue_id_error,
    lookup,
    lookup_generation,
    sort,
    sort_menu_open,
    tone_filter,
    filter_sheet_open,
    block_count,
    composer_text,
    composer_error,
    composer_retryable,
    draft_notice,
    tone_suggestion,
    tone_bypass,
    suggestion_question,
    posting,
    comment_posted,
    generation,
    retry,
    login_prompt,
    active_sheet,
    reply_parent_id,
    reply_target_author,
    thread_root,
    reply_scroll_y,
    reply_text,
    reply_error,
    reply_retryable,
    editing_id,
    editing_text,
    editing_error,
    delete_completed,
    report_done,
    block_done,
    hidden_reported,
    profile_data,
    profile_author_id,
  } = CommentsUiState::new();
  let composer_text = composer_draft.unwrap_or(composer_text);
  let draft_notice = applied_draft_notice.unwrap_or(draft_notice);
  let draft_origin = draft_origin.unwrap_or_else(|| RwSignal::new(None));
  if cluster_filter
    .and_then(|filter| filter.get_untracked())
    .is_some()
  {
    sort.set(CommentSort::Diverse);
  }
  if let Some(target) = initial_reply_id {
    if let Some(comment_id) = target.get_untracked() {
      reply_parent_id.set(Some(comment_id));
      target.set(None);
    }
  }
  let tab_navigation = Callback::new(move |target: Screen| {
    if target != Screen::Comments {
      if let Some(filter) = cluster_filter {
        filter.set(None);
      }
    }
    if draft_dirty.is_some_and(|dirty| dirty.get_untracked()) {
      if let Some(destination) = leave_to {
        destination.set(Some(target));
      } else {
        screen.set(target);
      }
    } else {
      screen.set(target);
    }
  });
  #[cfg(debug_assertions)]
  if crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::thought_buffer_fixture)
    == Some(crate::debug::ThoughtBufferFixture::FromComment)
  {
    return super::comments_fixtures::fixture_view(
      crate::debug::CommentsFixture::Default,
      screen,
      login_return_to,
    );
  }
  #[cfg(debug_assertions)]
  let fixture = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::comments_fixture);
  #[cfg(debug_assertions)]
  if let Some(fixture) = fixture.filter(|fixture| {
    *fixture != crate::debug::CommentsFixture::Guest || token.and_then(|state| state.get_untracked()).is_none()
  }) {
    return super::comments_fixtures::fixture_view(fixture, screen, login_return_to);
  }
  let get_token = move || super::comments_state::current_token(token);
  let get_article_id = move || super::comments_state::selected_article_id(selected);
  // One shared lookup path backs both the initial load and the explicit retry
  // surfaced by the save control when the issue lookup fails.
  let load_issue = super::comments_state::issue_lookup(super::comments_state::IssueLookupContext {
    selected_issue,
    selected,
    token,
    issue_header,
    issue_id,
    issue_id_error,
    lookup,
    generation: lookup_generation,
  });
  let reauth_failed = RwSignal::new(false);
  let save_control = super::issue_tabs::IssueSaveControl {
    saved: saved.unwrap_or_else(|| RwSignal::new(super::home::SavedState::default())),
    issue_id,
    token: token.unwrap_or_else(|| RwSignal::new(None)),
    screen,
    on_login: Callback::new(move |()| super::comments_state::restore_session(token, reauth_failed)),
    error: issue_id_error,
    debug_saved: None,
    lookup,
    on_retry_lookup: load_issue,
  };
  let require_token = move || super::comments_state::require_token(token, login_prompt);
  let load_comments = super::comments_state::load_comments(super::comments_state::LoadContext {
    selected,
    token,
    comments,
    sort,
    tone_filter,
    block_count,
    generation,
    question: suggestion_question,
    lookup: load_issue,
  });
  // Demo: refresh the comment list every ten seconds while the tab is open,
  // skipping while the user is typing in the composer.
  {
    let alive = RwSignal::new(true);
    on_cleanup(move || alive.set(false));
    if let Some(window) = web_sys::window() {
      let load = load_comments;
      let window_for_timer = window.clone();
      let timer = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        if !alive.get_untracked() || screen.get_untracked() != Screen::Comments { return; }
        let typing = window_for_timer
          .document()
          .and_then(|document| document.active_element())
          .is_some_and(|element| element.tag_name() == "TEXTAREA");
        if !typing { load.run(()); }
      });
      let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
        wasm_bindgen::JsCast::unchecked_ref(timer.as_ref()), 10_000);
      timer.forget();
    }
  }
  Effect::new(move |_| {
    let _ = selected.and_then(|state| state.get());
    let _ = selected_issue.and_then(|state| state.get());
    let _ = token.and_then(|state| state.get());
    let _ = retry.get();
    let _ = sort.get();
    let _ = tone_filter.get();
    load_comments.run(());
  });
  Effect::new(move |_| {
    if let Some(dirty) = draft_dirty {
      dirty.set(
        !composer_text.get().trim().is_empty()
          || has_reply_content(&reply_text.get())
          || !editing_text.get().trim().is_empty(),
      );
    }
  });
  let submit_comment = move || {
    let Some(article_id) = get_article_id() else {
      return;
    };
    let Some(tok) = require_token() else {
      return;
    };
    let body = match validate_body(&composer_text.get_untracked()) {
      Ok(b) => b,
      Err(msg) => {
        composer_error.set(msg.into());
        return;
      },
    };
    let run = generation.get_untracked();
    let skip_tone_check = tone_bypass.get_untracked();
    tone_bypass.set(false);
    posting.set(true);
    composer_error.set(String::new());
    composer_retryable.set(false);
    spawn_local(async move {
      if !skip_tone_check {
        if let Ok(check) = api::comment_tone_check(&body, &tok).await {
          if check.get("flagged").and_then(serde_json::Value::as_bool) == Some(true) {
            if let Ok(rewrite) = api::comment_toned_rewrite(&body, &tok).await {
              if let Some(suggestion) = rewrite.get("toned").and_then(serde_json::Value::as_str) {
                if suggestion != body {
                  tone_suggestion.set(Some((body.clone(), suggestion.to_owned())));
                  posting.set(false);
                  return;
                }
              }
            }
          }
        }
      }
      let origin = draft_origin.get_untracked();
      let from_draft = origin.is_some();
      let draft_edited = origin.as_ref().is_some_and(|draft| draft.trim() != body.trim());
      let result = api::post_comment(article_id, &body, None, from_draft, draft_edited, &tok).await;
      posting.set(false);
      if generation.get_untracked() != run {
        return;
      }
      match result {
        // Both router branches (unlinked 200 list / linked 201
        // single) mean success; the list is re-fetched below, which
        // stays the single source of truth for both shapes.
        Ok(api::CommentPostOutcome::Refreshed | api::CommentPostOutcome::Created) => {
          crate::events::log(Screen::Comments, "send", body.chars().count().to_string());
          composer_text.set(String::new());
          draft_origin.set(None);
          draft_notice.set(String::new());
          sort.set(CommentSort::Newest);
          comment_posted.set(true);
          if let Some(element) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("composer-textarea"))
            .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok())
          {
            let _ = element.blur();
          }
          load_comments.run(());
        },
        Err(_msg) => {
          composer_error.set("게시하지 못했어요. 작성한 내용은 그대로 있어요".into());
          composer_retryable.set(true);
        },
      }
    });
  };
  let submit_reply = move || {
    let Some(parent) = reply_parent_id.get_untracked() else {
      return;
    };
    let Some(article_id) = get_article_id() else {
      return;
    };
    let Some(tok) = require_token() else {
      return;
    };
    if !has_reply_content(&reply_text.get_untracked()) {
      reply_error.set("내용을 입력해 주세요.".into());
      return;
    }
    let body = match validate_body(&reply_text.get_untracked()) {
      Ok(b) => b,
      Err(msg) => {
        reply_error.set(msg.into());
        return;
      },
    };
    let run = generation.get_untracked();
    posting.set(true);
    reply_error.set(String::new());
    reply_retryable.set(false);
    spawn_local(async move {
      let result = api::post_comment(article_id, &body, Some(parent), false, false, &tok).await;
      posting.set(false);
      if generation.get_untracked() != run {
        return;
      }
      match result {
        // Same dual contract as the root post; a linked article
        // nests the reply server-side, an unlinked one records it
        // as a root comment (recordRoute drops parent_id) — both
        // are surfaced by the re-fetched list.
        Ok(api::CommentPostOutcome::Refreshed | api::CommentPostOutcome::Created) => {
          reply_parent_id.set(None);
          reply_target_author.set(None);
          reply_text.set(String::new());
          reply_retryable.set(false);
          load_comments.run(());
        },
        Err(msg) => {
          reply_error.set(msg);
          reply_retryable.set(true);
        },
      }
    });
  };
  let submit_edit = move |comment_id: i64| {
    let Some(tok) = require_token() else {
      return;
    };
    let body = match validate_body(&editing_text.get_untracked()) {
      Ok(b) => b,
      Err(msg) => {
        editing_error.set(msg.into());
        return;
      },
    };
    let run = generation.get_untracked();
    posting.set(true);
    editing_error.set(String::new());
    spawn_local(async move {
      let result = api::edit_comment(comment_id, &body, &tok).await;
      posting.set(false);
      if generation.get_untracked() != run {
        return;
      }
      match result {
        Ok(_) => {
          editing_id.set(None);
          editing_text.set(String::new());
          load_comments.run(());
        },
        Err(msg) => editing_error.set(msg),
      }
    });
  };
  let confirm_delete = move |comment_id: i64| {
    let Some(tok) = require_token() else {
      return;
    };
    active_sheet.set(ActiveSheet::None);
    let run = generation.get_untracked();
    spawn_local(async move {
      let result = api::delete_comment(comment_id, &tok).await;
      if generation.get_untracked() != run {
        return;
      }
      if result.is_ok() {
        delete_completed.set(true);
        load_comments.run(());
      }
    });
  };
  let toggle_react = move |comment_id: i64| {
    let Some(article_id) = get_article_id() else {
      return;
    };
    let Some(tok) = require_token() else {
      super::comments_state::restore_session(token, reauth_failed);
      return;
    };
    let run = generation.get_untracked();
    spawn_local(async move {
      if let Ok(reaction) = api::toggle_reaction(article_id, comment_id, &tok).await {
        if generation.get_untracked() != run {
          return;
        }
        comments.update(|state| {
          if let CommentsState::Ready(items) = state {
            update_comment_reaction(items, comment_id, reaction.reacted, reaction.count);
          }
        });
      }
    });
  };
  let submit_report = move |comment_id: i64, reason: ReportReason, note: String, block_user: bool| {
    let Some(article_id) = get_article_id() else {
      return;
    };
    let Some(tok) = require_token() else {
      return;
    };
    active_sheet.set(ActiveSheet::None);
    let run = generation.get_untracked();
    spawn_local(async move {
      let result = api::report_comment(
        article_id,
        comment_id,
        &reason,
        Some(&note),
        block_user,
        &tok,
      )
      .await;
      if generation.get_untracked() != run {
        return;
      }
      if result.is_ok() {
        report_done.set(true);
        hidden_reported.update(|ids| {
          if !ids.contains(&comment_id) {
            ids.push(comment_id)
          }
        });
        if block_user {
          load_comments.run(());
        }
      }
    });
  };
  let confirm_block = move |author_id: i64| {
    let Some(tok) = require_token() else {
      return;
    };
    active_sheet.set(ActiveSheet::None);
    let run = generation.get_untracked();
    spawn_local(async move {
      let result = api::block_user(author_id, &tok).await;
      if generation.get_untracked() != run {
        return;
      }
      if result.is_ok() {
        block_done.set(true);
        load_comments.run(());
      }
    });
  };
  let load_all_replies = move |comment_id: i64| {
    let Some(article_id) = get_article_id() else {
      return;
    };
    let tok = get_token();
    spawn_local(async move {
      if let Ok(data) = api::fetch_replies(article_id, comment_id, tok.as_deref()).await {
        comments.update(|state| {
          if let CommentsState::Ready(items) = state {
            if let Some(comment) = find_comment_mut(items, comment_id) {
              comment.replies = data.items;
            }
          }
        });
      }
    });
  };
  // MVP tier 2 (5-7): open the full thread for a root comment, then load every
  // reply so the thread view shows the complete oldest-first list.
  let open_thread = move |comment_id: i64| {
    if let Some(author) = comments.with(|state| match state {
      CommentsState::Ready(items) => find_comment(items, comment_id).map(|comment| comment.author.clone()),
      _ => None,
    }) {
      reply_target_author.set(Some(author));
    }
    thread_root.set(Some(comment_id));
    reply_parent_id.set(Some(comment_id));
    load_all_replies(comment_id);
  };
  let unhide_reported = move |comment_id: i64| hidden_reported.update(|ids| ids.retain(|id| *id != comment_id));
  let block_profile = move |author_id: i64| {
    let nickname = profile_data
      .get_untracked()
      .and_then(|data| {
        data
          .get("nickname")
          .and_then(serde_json::Value::as_str)
          .map(str::to_owned)
      })
      .unwrap_or_else(|| "이 사용자".into());
    profile_data.set(None);
    active_sheet.set(ActiveSheet::BlockConfirm(nickname, author_id));
  };
  let begin_reply = move |comment_id: i64| {
    if get_token().is_none() {
      super::comments_state::restore_session(token, reauth_failed);
      return;
    }
    let target = comments.with(|state| match state {
      CommentsState::Ready(items) => find_comment(items, comment_id).map(|comment| {
        (
          comment.parent_id.unwrap_or(comment.id),
          comment.author.clone(),
        )
      }),
      _ => None,
    });
    if let Some((parent_id, nickname)) = target {
      reply_scroll_y.set(
        web_sys::window()
          .and_then(|window| window.scroll_y().ok())
          .unwrap_or(0.0),
      );
      reply_parent_id.set(Some(parent_id));
      reply_target_author.set(Some(nickname.clone()));
      load_all_replies(parent_id);
      reply_text.set(format!("@{nickname} "));
      reply_error.set(String::new());
    }
  };
  let super::comments_state::NavigationCallbacks {
    refresh_suggestions,
    open_thought,
    discard_leave,
    back_from_replies,
  } = super::comments_state::navigation_callbacks(super::comments_state::NavigationContext {
    screen,
    token,
    selected,
    draft_dirty,
    leave_to,
    thought_draft,
    composer_text,
    reply_text,
    editing_text,
    reply_parent_id,
    reply_target_author,
    reply_scroll_y,
    editing_id,
    login_prompt,
    question: suggestion_question,
    thought_buffer_open,
  });
  let open_profile = move |author_id: i64| {
    let Some(article_id) = get_article_id() else {
      return;
    };
    let Some(tok) = require_token() else {
      return;
    };
    spawn_local(async move {
      if let Ok(profile) = api::fetch_author_profile(author_id, article_id, Some(&tok)).await {
        profile_author_id.set(Some(author_id));
        profile_data.set(Some(profile));
      }
    });
  };
  let handle_menu = move |comment_id: i64, action: MenuAction| {
    active_sheet.set(ActiveSheet::None);
    match action {
      MenuAction::Edit => {
        let text = comments
          .with(|state| {
            if let CommentsState::Ready(items) = state {
              find_comment(items, comment_id).map(|c| c.body.clone())
            } else {
              None
            }
          })
          .unwrap_or_default();
        editing_id.set(Some(comment_id));
        editing_text.set(text);
        editing_error.set(String::new());
      },
      MenuAction::Delete => {
        active_sheet.set(ActiveSheet::DeleteConfirm(comment_id));
      },
      MenuAction::Reply => begin_reply(comment_id),
      MenuAction::Report => {
        active_sheet.set(ActiveSheet::Report(comment_id));
      },
      MenuAction::Block => {
        let author = comments.with(|state| {
          if let CommentsState::Ready(items) = state {
            find_comment(items, comment_id).and_then(|c| c.author_id.map(|id| (c.author.clone(), id)))
          } else {
            None
          }
        });
        if let Some((name, id)) = author {
          active_sheet.set(ActiveSheet::BlockConfirm(name, id));
        }
      },
      MenuAction::Cancel => {},
    }
  };
  super::comments_view::view(
    super::comments_view::ViewState {
      screen,
      token,
      leave_to,
      comments,
      issue_header,
      save_control,
      tab_navigation,
      cluster_filter,
      sort,
      sort_menu_open,
      tone_filter,
      filter_sheet_open,
      block_count,
      composer_text,
      composer_error,
      composer_retryable,
      draft_notice,
      posting,
      comment_posted,
      reauth_failed,
      login_prompt,
      active_sheet,
      reply_parent_id,
      reply_target_author,
      thread_root,
      reply_text,
      reply_error,
      reply_retryable,
      editing_id,
      editing_text,
      editing_error,
      delete_completed,
      report_done,
      block_done,
      hidden_reported,
      profile_data,
      profile_author_id,
      tone_suggestion,
      tone_bypass,
      suggestion_question,
    },
    super::comments_view::ViewActions {
      submit_comment: Callback::new(move |()| submit_comment()),
      submit_reply: Callback::new(move |()| submit_reply()),
      submit_edit: Callback::new(submit_edit),
      handle_menu: Callback::new(move |pair: (i64, MenuAction)| handle_menu(pair.0, pair.1)),
      submit_report: Callback::new(
        move |(id, reason, note, block): (i64, ReportReason, String, bool)| submit_report(id, reason, note, block),
      ),
      confirm_delete: Callback::new(confirm_delete),
      confirm_block: Callback::new(confirm_block),
      toggle_react: Callback::new(toggle_react),
      open_thread: Callback::new(open_thread),
      open_profile: Callback::new(open_profile),
      refresh_suggestions,
      open_thought,
      block_profile: Callback::new(block_profile),
      unhide_reported: Callback::new(unhide_reported),
      begin_reply: Callback::new(begin_reply),
      back_from_replies,
      discard_leave,
      retry: Callback::new(move |()| retry.update(|n| *n += 1)),
    },
  )
}

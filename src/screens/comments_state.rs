//! Typed transient states for the Comments screen.
use {
  crate::types::Comment,
  leptos::prelude::{IsDisposed, *},
};
/// Remote state for the comments list.
#[derive(Clone, Debug)]
pub(super) enum CommentsState {
  Loading,
  Failed(String),
  Ready(Vec<Comment>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum ActiveSheet {
  #[default]
  None,
  Menu(i64),
  Report(i64),
  DeleteConfirm(i64),
  BlockConfirm(String, i64),
}

/// All ephemeral signals owned by the Comments screen.
pub(super) struct CommentsUiState {
  pub(super) comments:            leptos::prelude::RwSignal<CommentsState>,
  pub(super) issue_header:        leptos::prelude::RwSignal<Option<crate::types::IssueHeader>>,
  pub(super) issue_id:            leptos::prelude::RwSignal<Option<i64>>,
  pub(super) issue_id_error:      leptos::prelude::RwSignal<String>,
  pub(super) lookup:              leptos::prelude::RwSignal<crate::screens::issue_tabs::IssueLookupStatus>,
  /// Owns issue-lookup requests only, so retrying the lookup cannot cancel an
  /// in-flight comments request.
  pub(super) lookup_generation:   leptos::prelude::RwSignal<u64>,
  pub(super) sort:                leptos::prelude::RwSignal<crate::types::CommentSort>,
  pub(super) sort_menu_open:      leptos::prelude::RwSignal<bool>,
  pub(super) tone_filter:         leptos::prelude::RwSignal<bool>,
  pub(super) filter_sheet_open:   leptos::prelude::RwSignal<bool>,
  pub(super) block_count:         leptos::prelude::RwSignal<u32>,
  pub(super) composer_text:       leptos::prelude::RwSignal<String>,
  pub(super) composer_error:      leptos::prelude::RwSignal<String>,
  pub(super) composer_retryable:  leptos::prelude::RwSignal<bool>,
  /// Hint above the composer after an AI draft is applied (Figma 8010:558).
  pub(super) draft_notice:        leptos::prelude::RwSignal<String>,
  pub(super) tone_suggestion:     leptos::prelude::RwSignal<Option<(String, String)>>,
  pub(super) tone_bypass:         leptos::prelude::RwSignal<bool>,
  pub(super) suggestion_question: leptos::prelude::RwSignal<String>,
  pub(super) posting:             leptos::prelude::RwSignal<bool>,
  pub(super) comment_posted:      leptos::prelude::RwSignal<bool>,
  pub(super) generation:          leptos::prelude::RwSignal<u64>,
  pub(super) retry:               leptos::prelude::RwSignal<u32>,
  pub(super) login_prompt:        leptos::prelude::RwSignal<bool>,
  pub(super) active_sheet:        leptos::prelude::RwSignal<ActiveSheet>,
  pub(super) reply_parent_id:     leptos::prelude::RwSignal<Option<i64>>,
  pub(super) reply_target_author: leptos::prelude::RwSignal<Option<String>>,
  /// Set only by the 5-7 full-thread entry; the thread view is active while it
  /// equals `reply_parent_id`, so inline 5-16 reply mode keeps the full list.
  pub(super) thread_root:         leptos::prelude::RwSignal<Option<i64>>,
  pub(super) reply_scroll_y:      leptos::prelude::RwSignal<f64>,
  pub(super) reply_text:          leptos::prelude::RwSignal<String>,
  pub(super) reply_error:         leptos::prelude::RwSignal<String>,
  pub(super) reply_retryable:     leptos::prelude::RwSignal<bool>,
  pub(super) editing_id:          leptos::prelude::RwSignal<Option<i64>>,
  pub(super) editing_text:        leptos::prelude::RwSignal<String>,
  pub(super) editing_error:       leptos::prelude::RwSignal<String>,
  pub(super) delete_completed:    leptos::prelude::RwSignal<bool>,
  pub(super) report_done:         leptos::prelude::RwSignal<bool>,
  pub(super) block_done:          leptos::prelude::RwSignal<bool>,
  pub(super) hidden_reported:     leptos::prelude::RwSignal<Vec<i64>>,
  pub(super) profile_data:        leptos::prelude::RwSignal<Option<serde_json::Value>>,
  pub(super) profile_author_id:   leptos::prelude::RwSignal<Option<i64>>,
}

impl CommentsUiState {
  pub(super) fn new() -> Self {
    use leptos::prelude::RwSignal;
    Self {
      comments:            RwSignal::new(CommentsState::Loading),
      issue_header:        RwSignal::new(None),
      issue_id:            RwSignal::new(None),
      issue_id_error:      RwSignal::new(String::new()),
      lookup:              RwSignal::new(crate::screens::issue_tabs::IssueLookupStatus::Loading),
      lookup_generation:   RwSignal::new(0),
      sort:                RwSignal::new(crate::types::CommentSort::Newest),
      sort_menu_open:      RwSignal::new(false),
      tone_filter:         RwSignal::new(true),
      filter_sheet_open:   RwSignal::new(false),
      block_count:         RwSignal::new(0),
      composer_text:       RwSignal::new(String::new()),
      composer_error:      RwSignal::new(String::new()),
      composer_retryable:  RwSignal::new(false),
      draft_notice:        RwSignal::new(String::new()),
      tone_suggestion:     RwSignal::new(None),
      tone_bypass:         RwSignal::new(false),
      // Empty until the issue's AI suggestions arrive; the composer hides empty parts.
      suggestion_question: RwSignal::new(String::new()),
      posting:             RwSignal::new(false),
      comment_posted:      RwSignal::new(false),
      generation:          RwSignal::new(0),
      retry:               RwSignal::new(0),
      login_prompt:        RwSignal::new(false),
      active_sheet:        RwSignal::new(ActiveSheet::None),
      reply_parent_id:     RwSignal::new(None),
      reply_target_author: RwSignal::new(None),
      thread_root:         RwSignal::new(None),
      reply_scroll_y:      RwSignal::new(0.0),
      reply_text:          RwSignal::new(String::new()),
      reply_error:         RwSignal::new(String::new()),
      reply_retryable:     RwSignal::new(false),
      editing_id:          RwSignal::new(None),
      editing_text:        RwSignal::new(String::new()),
      editing_error:       RwSignal::new(String::new()),
      delete_completed:    RwSignal::new(false),
      report_done:         RwSignal::new(false),
      block_done:          RwSignal::new(false),
      hidden_reported:     RwSignal::new(Vec::new()),
      profile_data:        RwSignal::new(None),
      profile_author_id:   RwSignal::new(None),
    }
  }
}

pub(super) fn current_token(token: Option<leptos::prelude::RwSignal<Option<String>>>) -> Option<String> {
  token.and_then(|state| state.get_untracked())
}

pub(super) fn selected_article_id(
  selected: Option<leptos::prelude::RwSignal<Option<crate::types::Article>>>,
) -> Option<i64> {
  selected.and_then(|state| state.get_untracked().map(|article| article.id))
}

/// A missing session is re-established in the background (D2) instead of
/// prompting for a login. A present token is left untouched.
pub(super) fn restore_session(
  token: Option<leptos::prelude::RwSignal<Option<String>>>,
  failed: leptos::prelude::RwSignal<bool>,
) {
  if let Some(token) = token.filter(|state| state.get_untracked().is_none()) {
    crate::session::reestablish_in_background(token, failed);
  }
}

pub(super) fn require_token(
  token: Option<leptos::prelude::RwSignal<Option<String>>>,
  _login_prompt: leptos::prelude::RwSignal<bool>,
) -> Option<String> {
  // The MVP has no login screen, so there is no prompt to offer: a missing
  // token simply refuses the write and the composer stays usable.
  current_token(token)
}

/// Everything the owning-issue lookup needs. Kept separate from the comments
/// request so a failed lookup can be retried on its own.
pub(super) struct IssueLookupContext {
  pub(super) selected_issue: Option<RwSignal<Option<i64>>>,
  pub(super) selected:       Option<leptos::prelude::RwSignal<Option<crate::types::Article>>>,
  pub(super) token:          Option<leptos::prelude::RwSignal<Option<String>>>,
  pub(super) issue_header:   leptos::prelude::RwSignal<Option<crate::types::IssueHeader>>,
  pub(super) issue_id:       leptos::prelude::RwSignal<Option<i64>>,
  pub(super) issue_id_error: leptos::prelude::RwSignal<String>,
  pub(super) lookup:         leptos::prelude::RwSignal<crate::screens::issue_tabs::IssueLookupStatus>,
  pub(super) generation:     leptos::prelude::RwSignal<u64>,
}

/// Resolve the selected article's owning issue and publish an explicit
/// `Loading`/`Ready`/`Failed` status. Returned as a callback so the initial
/// screen load and an explicit retry share one path and one generation guard.
pub(super) fn issue_lookup(context: IssueLookupContext) -> leptos::prelude::Callback<()> {
  use leptos::{prelude::Callback, task::spawn_local};
  Callback::new(move |()| {
    context
      .generation
      .update(|value| *value = value.wrapping_add(1));
    let run = context.generation.get_untracked();
    context.issue_header.set(None);
    context.issue_id.set(None);
    context.issue_id_error.set(String::new());
    context
      .lookup
      .set(crate::screens::issue_tabs::IssueLookupStatus::Loading);
    let Some(article_id) = selected_article_id(context.selected) else {
      context
        .lookup
        .set(crate::screens::issue_tabs::IssueLookupStatus::Failed);
      context
        .issue_id_error
        .set("이슈를 먼저 선택해 주세요.".into());
      return;
    };
    // Read the shared issue feed before the async call (context is gone inside it).
    let shared = crate::screens::issue_share::SharedIssueFeed::from_context();
    let token = current_token(context.token);
    let selected_issue = context.selected_issue.and_then(|state| state.get_untracked());
    let ticket =
      crate::screens::issue_tabs::IssueLookupTicket::new(run, article_id, crate::session::generation(), token.clone());
    spawn_local(async move {
      let result = if let Some(id) = selected_issue {
        // An address identifies the issue, not just an article that other issues may share.
        crate::api::fetch_issue(id, token.as_deref()).await.map(|issue| vec![issue])
      } else {
        crate::screens::issue_share::issues_for_article(shared, article_id, token.as_deref()).await
      };
      if context.lookup.is_disposed() || selected_issue != context.selected_issue.and_then(|state| state.get_untracked()) {
        return;
      }
      match result {
        Ok(items) => {
          if !ticket.still_owns(
            context.generation.get_untracked(),
            selected_article_id(context.selected),
            crate::session::generation(),
            current_token(context.token).as_deref(),
          ) {
            return;
          }
          let resolved_issue_id = crate::screens::home::issue_id_for_article(&items, article_id);
          let issue = items.into_iter().find(|issue| {
            issue
              .articles
              .iter()
              .any(|article| article.id == article_id)
          });
          match (resolved_issue_id, issue) {
            (Some(issue_id), Some(issue)) if selected_issue.is_none_or(|id| id == issue_id) => {
              context.issue_id.set(Some(issue_id));
              context
                .lookup
                .set(crate::screens::issue_tabs::IssueLookupStatus::Ready);
              context.issue_header.set(Some(crate::types::IssueHeader {
                title:        issue.title,
                category:     issue.category,
                updated_at:   issue.updated_at,
                source_count: issue.articles.len() as u32,
              }));
            },
            _ => {
              context.issue_header.set(None);
              context.issue_id.set(None);
              context
                .lookup
                .set(crate::screens::issue_tabs::IssueLookupStatus::Failed);
              context
                .issue_id_error
                .set("이 이슈 저장 정보를 불러오지 못했어요.".into());
            },
          }
        },
        Err(message)
          if !context.lookup.is_disposed()
            && ticket.still_owns(
              context.generation.get_untracked(),
              selected_article_id(context.selected),
              crate::session::generation(),
              current_token(context.token).as_deref(),
            ) =>
        {
          context.issue_header.set(None);
          context.issue_id.set(None);
          context
            .lookup
            .set(crate::screens::issue_tabs::IssueLookupStatus::Failed);
          context.issue_id_error.set(message);
        },
        Err(_) => {},
      }
    });
  })
}

pub(super) struct LoadContext {
  pub(super) selected:    Option<leptos::prelude::RwSignal<Option<crate::types::Article>>>,
  pub(super) token:       Option<leptos::prelude::RwSignal<Option<String>>>,
  pub(super) comments:    leptos::prelude::RwSignal<CommentsState>,
  pub(super) sort:        leptos::prelude::RwSignal<crate::types::CommentSort>,
  pub(super) tone_filter: leptos::prelude::RwSignal<bool>,
  pub(super) block_count: leptos::prelude::RwSignal<u32>,
  pub(super) generation:  leptos::prelude::RwSignal<u64>,
  pub(super) question:    leptos::prelude::RwSignal<String>,
  /// Re-runs the owning-issue lookup, which owns its own generation.
  pub(super) lookup:      leptos::prelude::Callback<()>,
}

/// Reads the question from one `/v1/ai/suggestions` payload. A missing or
/// malformed question becomes empty, so the composer hides the bar rather than
/// showing static copy. Other fields in the payload are ignored.
pub(super) fn question_from_suggestions(data: &serde_json::Value, excluding: Option<&str>) -> String {
  data
    .get("questions")
    .and_then(|value| value.as_array())
    .and_then(|items| {
      items
        .iter()
        .filter_map(serde_json::Value::as_str)
        .map(str::trim)
        .find(|question| !question.is_empty() && Some(*question) != excluding)
    })
    .unwrap_or("")
    .to_owned()
}

/// The five sentence frames a handed-off comment draft opens with — the booth's
/// 예비 문장틀 ①~⑤, ported to the comments domain. The draft body still comes from
/// the thought-draft endpoint; a random frame only varies how the opinion opens.
#[allow(dead_code)]
const COMMENT_FRAMES: [&str; 5] = [
  "이 이슈는 한쪽으로 정리하기 어려운 문제라고 봐요.",
  "저는 이 부분에서 가장 먼저 사람이 떠올랐어요.",
  "제가 보기엔 기준부터 분명히 해야 하는 문제예요.",
  "지금 단계에서 중요한 건 서두르지 않는 거라고 생각해요.",
  "숫자보다 실제로 겪는 사람 이야기가 먼저라고 느꼈어요.",
];

/// The frame at `index`; out-of-range wraps so a bad seed cannot panic.
#[allow(dead_code)]
pub(super) fn comment_frame(index: usize) -> &'static str { COMMENT_FRAMES[index % COMMENT_FRAMES.len()] }

/// The hand-off draft with frame `index` in front, clamped to the composer limit
/// so the applied text stays postable before the user edits it.
#[allow(dead_code)]
pub(super) fn framed_draft(index: usize, draft: &str) -> String {
  let body = draft.trim();
  let framed = if body.is_empty() {
    comment_frame(index).to_owned()
  } else {
    format!("{} {body}", comment_frame(index))
  };
  framed.chars().take(crate::components::comments::MAX_COMMENT_LENGTH).collect()
}

pub(super) fn load_comments(context: LoadContext) -> leptos::prelude::Callback<()> {
  use leptos::{prelude::Callback, task::spawn_local};
  Callback::new(move |()| {
    let Some(article_id) = selected_article_id(context.selected) else {
      context
        .comments
        .set(CommentsState::Failed("이슈를 먼저 선택해 주세요.".into()));
      context.lookup.run(());
      return;
    };
    let token = current_token(context.token);
    context.generation.update(|value| *value += 1);
    let run = context.generation.get_untracked();
    context.comments.set(CommentsState::Loading);
    // The issue lookup owns its own generation, so a lookup retry can never
    // cancel this comments request.
    context.lookup.run(());
    let sort = context.sort.get_untracked();
    let tone_filter = context.tone_filter.get_untracked();
    spawn_local(async move {
      match crate::api::fetch_comments(article_id, token.as_deref(), &sort, tone_filter).await {
        Ok(result) if context.generation.get_untracked() == run => {
          context.comments.set(CommentsState::Ready(result.items))
        },
        Err(error) if context.generation.get_untracked() == run => context.comments.set(CommentsState::Failed(error)),
        _ => {},
      }
    });
    if let Some(token) = current_token(context.token) {
      let block_count = context.block_count;
      spawn_local(async move {
        if let Ok(result) = crate::api::fetch_block_count(&token).await {
          if let Some(count) = result.get("count").and_then(serde_json::Value::as_u64) {
            block_count.set(count as u32);
          }
        }
        if let Ok(data) = crate::api::comment_suggestions(article_id, &token).await {
          // Each part is replaced wholesale, so a previous issue's copy never
          // survives a reload.
          context.question.set(question_from_suggestions(&data, None));
        }
      });
    }
  })
}

#[derive(Clone, Copy)]
pub(super) struct NavigationContext {
  pub screen:              leptos::prelude::RwSignal<crate::types::Screen>,
  pub token:               Option<leptos::prelude::RwSignal<Option<String>>>,
  pub selected:            Option<leptos::prelude::RwSignal<Option<crate::types::Article>>>,
  pub draft_dirty:         Option<leptos::prelude::RwSignal<bool>>,
  pub leave_to:            Option<leptos::prelude::RwSignal<Option<crate::types::Screen>>>,
  pub thought_draft:       Option<leptos::prelude::RwSignal<Option<String>>>,
  pub thought_buffer_open: Option<leptos::prelude::RwSignal<bool>>,
  pub composer_text:       leptos::prelude::RwSignal<String>,
  pub reply_text:          leptos::prelude::RwSignal<String>,
  pub editing_text:        leptos::prelude::RwSignal<String>,
  pub reply_parent_id:     leptos::prelude::RwSignal<Option<i64>>,
  pub reply_target_author: leptos::prelude::RwSignal<Option<String>>,
  pub reply_scroll_y:      leptos::prelude::RwSignal<f64>,
  pub editing_id:          leptos::prelude::RwSignal<Option<i64>>,
  #[allow(dead_code)] // Retained 로그인 필요 plumbing; unreachable in the MVP (D2).
  pub login_prompt:        leptos::prelude::RwSignal<bool>,
  pub question:            leptos::prelude::RwSignal<String>,
}

pub(super) struct NavigationCallbacks {
  pub refresh_suggestions: leptos::prelude::Callback<()>,
  pub open_thought:        leptos::prelude::Callback<()>,
  pub discard_leave:       leptos::prelude::Callback<()>,
  pub back_from_replies:   leptos::prelude::Callback<()>,
}

pub(super) fn navigation_callbacks(context: NavigationContext) -> NavigationCallbacks {
  use leptos::{prelude::Callback, task::spawn_local};
  let refresh_suggestions = Callback::new(move |()| {
    let (Some(article), Some(token)) = (
      selected_article_id(context.selected),
      current_token(context.token),
    ) else {
      return;
    };
    spawn_local(async move {
      if let Ok(data) = crate::api::comment_suggestions(article, &token).await {
        // The suggestions endpoint can return its cached list. Pick a different
        // candidate from that list; if none exists, hide the stale question.
        let current_question = context.question.get_untracked();
        context
          .question
          .set(question_from_suggestions(&data, Some(&current_question)));
      }
    });
  });
  let open_thought = Callback::new(move |()| {
    // The thought buffer is a local record and never needs a session token.
    if let Some(open) = context.thought_buffer_open {
      open.set(true);
    } else {
      if let Some(draft) = context.thought_draft {
        draft.set(Some(context.composer_text.get_untracked()));
      }
      context.screen.set(crate::types::Screen::Thoughts);
    }
  });
  let discard_leave = Callback::new(move |()| {
    context.composer_text.set(String::new());
    context.reply_text.set(String::new());
    context.editing_text.set(String::new());
    context.reply_parent_id.set(None);
    context.reply_target_author.set(None);
    context.editing_id.set(None);
    if let Some(dirty) = context.draft_dirty {
      dirty.set(false);
    }
    if let Some(destination) = context.leave_to {
      if let Some(target) = destination.get_untracked() {
        destination.set(None);
        if target != crate::types::Screen::Comments {
          context.screen.set(target);
        } else if let Some(window) = web_sys::window() {
          window.scroll_to_with_x_and_y(0.0, context.reply_scroll_y.get_untracked());
        }
      }
    }
  });
  let back_from_replies = Callback::new(move |()| {
    if crate::components::comments::has_reply_content(&context.reply_text.get_untracked()) {
      if let Some(destination) = context.leave_to {
        destination.set(Some(crate::types::Screen::Comments));
      }
    } else {
      context.reply_parent_id.set(None);
      if let Some(window) = web_sys::window() {
        window.scroll_to_with_x_and_y(0.0, context.reply_scroll_y.get_untracked());
      }
    }
  });
  NavigationCallbacks {
    refresh_suggestions,
    open_thought,
    discard_leave,
    back_from_replies,
  }
}

#[cfg(test)]
mod tests {
  use {super::{comment_frame, framed_draft, question_from_suggestions}, serde_json::json};

  #[test]
  fn question_reads_the_first_api_question_and_ignores_other_fields() {
    let question = question_from_suggestions(
      &json!({
        "ok": true,
        "questions": ["누가 가장 먼저 영향을 받을까요?"],
        "phrases": ["왜냐하면"],
        "m07": [{"label": "생각 말하기", "text": "저는 생각해요."}],
        "fallback": false
      }),
      None,
    );
    assert_eq!(question, "누가 가장 먼저 영향을 받을까요?");
  }

  #[test]
  fn missing_or_malformed_question_stays_empty() {
    assert_eq!(question_from_suggestions(&json!({}), None), "");
    assert_eq!(
      question_from_suggestions(&json!({"questions": []}), None),
      ""
    );
    assert_eq!(
      question_from_suggestions(&json!({"questions": "질문"}), None),
      ""
    );
  }

  #[test]
  fn refreshed_question_skips_the_current_question_and_hides_when_no_alternative_exists() {
    let suggestions = json!({"questions": ["현재 질문인가요?", "다른 관점은 무엇일까요?"]});
    assert_eq!(
      question_from_suggestions(&suggestions, Some("현재 질문인가요?")),
      "다른 관점은 무엇일까요?"
    );
    assert_eq!(
      question_from_suggestions(
        &json!({"questions": ["현재 질문인가요?"]}),
        Some("현재 질문인가요?")
      ),
      ""
    );
  }

  #[test]
  fn the_five_sentence_frames_are_distinct_and_wrap_out_of_range() {
    let frames: Vec<&str> = (0..5).map(comment_frame).collect();
    let unique: std::collections::HashSet<&&str> = frames.iter().collect();
    assert_eq!(unique.len(), 5);
    assert_eq!(comment_frame(5), frames[0]);
    assert_eq!(comment_frame(9), frames[4]);
  }

  #[test]
  fn framed_draft_keeps_the_generated_body_after_the_frame() {
    assert_eq!(framed_draft(0, "  "), comment_frame(0));
    let framed = framed_draft(2, "  고른 답으로 쓴 초안이에요.  ");
    assert!(framed.starts_with(comment_frame(2)));
    assert!(framed.ends_with("고른 답으로 쓴 초안이에요."));
    assert!(!framed.contains("  "));
  }
}

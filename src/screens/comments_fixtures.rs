//! Debug-only Comments frame fixtures; never used in release builds.
use {
  crate::{
    components::comments::{
      CommentCard, CommentCardData, CommentsEmptyState, CommentsErrorState, CommentsLoadingState, Composer, ReplyCard,
      ReplyCardData, format_time,
    },
    types::{Comment, Screen},
  },
  leptos::prelude::*,
};

// ── Debug fixture views ──────────────────────────────────────────

#[cfg(debug_assertions)]
pub(super) fn fixture_view(
  fixture: crate::debug::CommentsFixture,
  screen: RwSignal<Screen>,
  login_return_to: Option<RwSignal<Option<Screen>>>,
) -> AnyView {
  if fixture == crate::debug::CommentsFixture::RepliesUnavailable {
    return unavailable_replies();
  }
  let draft = match fixture {
    crate::debug::CommentsFixture::ComposePosting => Some(DraftFixture {
      text: "제출하려는 의견 초안이에요",
      error: "",
      posting: true,
      notice: None,
    }),
    crate::debug::CommentsFixture::ComposeFailed => Some(DraftFixture {
      text: "주말에만 시행하면 괜찮을 것 같아요. 왜냐하면 버스 배차가 함께 늘어나기 때문이에요.",
      error: "게시하지 못했어요. 작성한 내용은 그대로 있어요",
      posting: false,
      notice: None,
    }),
    crate::debug::CommentsFixture::ComposeM01Draft => Some(DraftFixture {
      text: "저는 이동 편의가 중요하다고 생각해요. 대중교통이 먼저 늘어나면 찬성할 수 있을 것 같아요.",
      error: "",
      posting: false,
      notice: Some("생각 정리로 초안을 만들었어요. 자유롭게 고쳐 주세요"),
    }),
    _ => None,
  };
  if let Some(draft) = draft {
    return render_fixture_list(
      fixture,
      FixtureListState {
        items: super::comments_fixture_data::composer_backdrop(),
        screen,
        empty_shown: false,
        loading_shown: false,
        error_shown: false,
        login_return_to,
        reply_page: false,
        reply_list: false,
        question_bar: false,
        draft: Some(draft),
      },
    );
  }
  let fixtures = super::comments_fixture_data::fixture_comment_list(&fixture);
  let empty_shown = fixture == crate::debug::CommentsFixture::Empty;
  let loading_shown = fixture == crate::debug::CommentsFixture::Loading;
  let composer_frame = matches!(
    fixture,
    crate::debug::CommentsFixture::ComposeEmpty
      | crate::debug::CommentsFixture::ComposeTyping
      | crate::debug::CommentsFixture::ComposePhraseApplied
      | crate::debug::CommentsFixture::ComposeToneSuggestion
      | crate::debug::CommentsFixture::ComposeSuggestionApplied
      | crate::debug::CommentsFixture::ComposePosting
      | crate::debug::CommentsFixture::ComposeFailed
      | crate::debug::CommentsFixture::ComposeM01Draft
      | crate::debug::CommentsFixture::ComposeLeave
      | crate::debug::CommentsFixture::M07Phrases
      | crate::debug::CommentsFixture::ReplyEmpty
      | crate::debug::CommentsFixture::ReplyPhraseApplied
  );
  // Figma 8010:698 (typed draft) and 8010:5584 (empty + AI question bar) show the
  // comment list under the composer, so they render through the list path.
  let composer_over_list = matches!(
    fixture,
    crate::debug::CommentsFixture::ComposeEmpty | crate::debug::CommentsFixture::ComposeTyping
  );
  if !composer_frame || composer_over_list {
    let reply_page = matches!(
      fixture,
      crate::debug::CommentsFixture::RepliesDefault | crate::debug::CommentsFixture::RepliesOriginalDeleted
    );
    let list_draft = match fixture {
      crate::debug::CommentsFixture::ComposeTyping => Some(DraftFixture {
        text: "주말에만 시행하면 괜찮을 것 같아요. 왜냐하면 버스 배차가 함께 늘어나기 때문이에요.",
        error: "",
        posting: false,
        notice: None,
      }),
      crate::debug::CommentsFixture::ComposeEmpty => Some(DraftFixture { text: "", error: "", posting: false, notice: None }),
      _ => None,
    };
    return render_fixture_list(
      fixture,
      FixtureListState {
        items: fixtures,
        screen,
        empty_shown,
        loading_shown,
        error_shown: fixture == crate::debug::CommentsFixture::Error,
        login_return_to,
        reply_page,
        reply_list: fixture == crate::debug::CommentsFixture::ReplyModeList,
        question_bar: fixture == crate::debug::CommentsFixture::ComposeEmpty,
        draft: list_draft,
      },
    );
  }
  let is_reply = matches!(
    fixture,
    crate::debug::CommentsFixture::ReplyEmpty | crate::debug::CommentsFixture::ReplyPhraseApplied
  );
  let text = RwSignal::new(match fixture {
    crate::debug::CommentsFixture::ComposeTyping => {
      "주말 도심 통행 제한은 대중교통 확충과 함께 검토해야 한다고 생각해요.".into()
    },
    crate::debug::CommentsFixture::ComposePhraseApplied => {
      "주말 도심 통행 제한은 대중교통 확충과 함께 검토해야 해요. 다만 ".into()
    },
    crate::debug::CommentsFixture::ComposeToneSuggestion => {
      "찬성하는 사람들은 현장 상황을 하나도 모르는 것 같아요.".into()
    },
    crate::debug::CommentsFixture::ComposeSuggestionApplied => {
      "찬성하시는 분들이 현장 상황도 함께 고려해 주셨으면 해요.".into()
    },
    crate::debug::CommentsFixture::ComposePosting | crate::debug::CommentsFixture::ComposeFailed => {
      "제출하려는 의견 초안이에요".into()
    },
    crate::debug::CommentsFixture::ComposeM01Draft => {
      "저는 이동 편의가 중요하다고 생각해요. 대중교통이 먼저 늘어나면 찬성할 수 있을 것 같아요.".into()
    },
    crate::debug::CommentsFixture::ComposeLeave | crate::debug::CommentsFixture::M07Phrases => {
      "주말 도심 통행 제한은 ".into()
    },
    crate::debug::CommentsFixture::ReplyEmpty => "@도심출근러 ".into(),
    crate::debug::CommentsFixture::ReplyPhraseApplied => "@도심출근러 다만 주변 도로 혼잡도 함께 살펴야 해요.".into(),
    _ => String::new(),
  });
  let error = RwSignal::new(if fixture == crate::debug::CommentsFixture::ComposeFailed {
    "게시하지 못했어요. 작성한 내용은 그대로 있어요".into()
  } else {
    String::new()
  });
  let posting = RwSignal::new(fixture == crate::debug::CommentsFixture::ComposePosting);
  let question = RwSignal::new("통행 제한, 누구에게 어떤 변화가 생길까요?".to_owned());
  let phrases = RwSignal::new(vec!["왜냐하면".into(), "다만".into(), "만약".into()]);
  view! { <section class="comments-section" aria-label="댓글 fixture">
        <header class="comments-issue-header"><p class="eyebrow">"사회 · 환경"</p><h1>"주말 도심 차량 통행 제한 검토"</h1></header>
        <Composer is_reply=is_reply reply_target=if is_reply { Some("도심출근러".into()) } else { None }
            text=text error=error posting=posting on_submit=Callback::new(move |()| {}) on_cancel=None
            notice=matches!(fixture, crate::debug::CommentsFixture::ComposeM01Draft)
                .then(|| RwSignal::new("생각 정리로 초안을 만들었어요. 자유롭게 고쳐 주세요".to_owned()))
            question=Some(question) suggestions=Some(phrases) on_more=Some(Callback::new(move |()| {}))
            on_suggestion=Some(Callback::new(move |phrase: String| {
                // Local test double: exercise the real insertion path (no API
                // traffic) so the auto-grow Effect is regression-tested.
                crate::components::comments::insert_at_caret(text, &format!("{phrase} "), "composer-textarea");
            }))/>
        {super::comments_fixture_states::overlay(fixture)}
    </section> }.into_any()
}

/// Composer state rendered above the real comment list (Figma 8010:558/698/734).
#[cfg(debug_assertions)]
#[derive(Clone, Copy)]
struct DraftFixture {
  text:    &'static str,
  error:   &'static str,
  posting: bool,
  notice:  Option<&'static str>,
}

#[cfg(debug_assertions)]
struct FixtureListState {
  items:           Vec<Comment>,
  screen:          RwSignal<Screen>,
  empty_shown:     bool,
  loading_shown:   bool,
  error_shown:     bool,
  login_return_to: Option<RwSignal<Option<Screen>>>,
  reply_page:      bool,
  /// 5-16 reply mode with the list visible: the target root is highlighted.
  reply_list:      bool,
  /// The AI 생각 질문 bar above the composer (Figma 8010:5584).
  question_bar:    bool,
  draft:           Option<DraftFixture>,
}

#[cfg(debug_assertions)]
fn render_fixture_list(fixture: crate::debug::CommentsFixture, state: FixtureListState) -> AnyView {
  let FixtureListState {
    items,
    screen,
    empty_shown,
    loading_shown,
    error_shown,
    login_return_to,
    reply_page,
    reply_list,
    question_bar,
    draft,
  } = state;
  let guest = fixture == crate::debug::CommentsFixture::Guest;
  let login_prompt = RwSignal::new(false);
  let save_control = crate::screens::issue_tabs::IssueSaveControl {
    saved: RwSignal::new(super::home::SavedState::default()),
    issue_id: RwSignal::new(Some(90)),
    token: RwSignal::new(None),
    screen,
    on_login: Callback::new(move |()| login_prompt.set(true)),
    error: RwSignal::new(String::new()),
    debug_saved: (!guest).then(|| RwSignal::new(false)),
    lookup: RwSignal::new(crate::screens::issue_tabs::IssueLookupStatus::Ready),
    on_retry_lookup: Callback::new(|()| {}),
  };
  // Figma 8010:5361 shows the thread composer empty with its placeholder; the
  // @nickname prefill belongs to the 5-16 reply-mode frame (8010:5404).
  let input = RwSignal::new(if reply_page {
    String::new()
  } else if reply_list {
    "@도심출근러 ".to_owned()
  } else {
    draft.map(|d| d.text.to_owned()).unwrap_or_default()
  });
  let input_error = RwSignal::new(draft.map(|d| d.error.to_owned()).unwrap_or_default());
  let posting = RwSignal::new(draft.is_some_and(|d| d.posting));
  let notice = draft.and_then(|d| d.notice).map(|text| RwSignal::new(text.to_owned()));
  let has_states = empty_shown || loading_shown || error_shown;

  view! {
        <section class="comments-section" aria-label="댓글 (데모)">
            {(!reply_page).then(|| view! { <>
            <crate::screens::issue_tabs::IssueTabs active=Screen::Comments
                on_navigate=Callback::new(move |target| screen.set(target))
                on_back=Callback::new(move |()| screen.set(Screen::Home)) save=Some(save_control)/>
            <header class="comments-issue-header"><p class="eyebrow">"사회 · 환경"</p><h1>"주말 도심 차량 통행 제한 검토"</h1></header>
            </> })}
            // MVP E: 정렬·톤 필터 진입점은 뺐으므로 fixture도 동일하게 렌더하지 않는다.
            {if reply_page { view! { <header class="comments-replies-header"><button type="button" aria-label="댓글 목록으로">"‹"</button><h2>"답글"</h2></header> }.into_any() } else { view! { <span></span> }.into_any() }}

            {if has_states {
                if empty_shown {
                    view! { <CommentsEmptyState/> }.into_any()
                } else if loading_shown {
                    view! { <CommentsLoadingState/> }.into_any()
                } else {
                    view! { <CommentsErrorState on_retry=Callback::new(move |()| {})/> }.into_any()
                }
            } else if items.is_empty() {
                view! { <CommentsEmptyState/> }.into_any()
            } else {
                let items = items.clone();
                view! {
                    <div class="comments-list">
                        {items.into_iter().map(|comment| {
                            view! {
                                <div class=if reply_list && comment.id == 1 { "comment-thread is-reply-target" } else { "comment-thread" }>
                                    <CommentCard
                                        props=CommentCardData {
                                            id: comment.id,
                                            author: comment.author.clone(),
                                            author_id: comment.author_id,
                                            time: format_time(comment.created_at),
                                            edited_at: comment.edited_at,
                                            body: comment.body.clone(),
                                            reaction_count: comment.reaction_count,
                                            reply_count: comment.reply_count,
                                            reacted: comment.reacted,
                                            mine: comment.mine, editing: fixture == crate::debug::CommentsFixture::EditActive,
                                            toned: comment.toned,
                                            deleted: comment.deleted, tone_flagged: comment.tone_flagged, toned_body: comment.toned_body.clone(),
                                            cluster: comment.cluster.clone(),
                                        }
                                        on_react=Callback::new(move |()| if guest { login_prompt.set(true) })
                                        on_reply=Callback::new(move |()| if guest { login_prompt.set(true) })
                                        on_more=Callback::new(move |()| if guest { login_prompt.set(true) })
                                    />
                                    {(!comment.replies.is_empty()).then(|| {
                                        let replies = comment.replies.clone();
                                        view! {
                                            <div class="reply-list">
                                                {replies.into_iter().map(|reply| {
                                                    view! {
                                                        <ReplyCard
                                                            props=ReplyCardData {
                                                                id: reply.id,
                                                                author: reply.author.clone(),
                                                                author_id: reply.author_id,
                                                                target: comment.author.clone(),
                                                                time: format_time(reply.created_at),
                                                                body: reply.body.clone(),
                                                                reaction_count: reply.reaction_count,
                                                                reply_count: reply.reply_count,
                                                                reacted: reply.reacted,
                                                                mine: reply.mine,
                                                                deleted: reply.deleted,
                                                            }
                                                            on_react=Callback::new(move |()| {})
                                                            on_reply=Callback::new(move |()| {})
                                                            on_more=Callback::new(move |()| {})
                                                        />
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }
                                    })}
                                </div>
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            }}
            {(reply_page || reply_list).then(|| view! { <Composer is_reply=true reply_target=Some("도심출근러".into())
                text=input error=input_error posting=posting on_submit=Callback::new(move |()| {}) on_cancel=None
                question=Some(RwSignal::new("주변 도로 혼잡 우려, 어떻게 생각하세요?".to_owned())) /> })}
            {(has_states || draft.is_some()).then(|| view! { <Composer text=input error=input_error posting=posting notice=notice
                question=question_bar.then(|| RwSignal::new("통행 제한, 누구에게 어떤 변화가 생길까요?".to_owned()))
                on_submit=Callback::new(move |()| {}) on_cancel=None /> })}
            {guest.then(|| view! { <Composer text=input error=input_error posting=posting
                on_submit=Callback::new(move |()| login_prompt.set(true)) on_cancel=None
                on_focus=Some(Callback::new(move |()| login_prompt.set(true))) /> })}
            {move || if guest && login_prompt.get() { view! {
                <div class="confirm-overlay" role="presentation">
                    <section class="confirm-dialog" role="alertdialog" aria-label="로그인이 필요해요">
                        <h2>"로그인이 필요해요"</h2>
                        <p>"의견을 남기거나 반응하려면 로그인해 주세요."</p>
                        <button type="button" on:click=move |_| { login_prompt.set(false); if let Some(target) = login_return_to { target.set(Some(Screen::Comments)); } screen.set(Screen::Login); }>"로그인하기"</button>
                        <button type="button" on:click=move |_| login_prompt.set(false)>"계속 둘러보기"</button>
                    </section>
                </div>
            }.into_any() } else { view! { <span></span> }.into_any() }}
            {if draft.is_none() { super::comments_fixture_states::overlay(fixture) } else { None }}
        </section>
    }.into_any()
}

#[cfg(debug_assertions)]
fn unavailable_replies() -> AnyView {
  view! { <section class="comments-section comments-unavailable" role="status">
      <header class="comments-replies-header"><button type="button" aria-label="댓글 목록으로">"‹"</button><h2>"답글"</h2></header>
      <crate::screens::states::EmptyState title="볼 수 없는 댓글이에요"
          message="삭제되었거나 신고·차단으로 숨겨진 댓글이에요" action_label="댓글 목록으로" on_action=Callback::new(|()| {})/>
  </section> }
  .into_any()
}


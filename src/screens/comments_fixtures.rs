//! Debug-only Comments frame fixtures; never used in release builds.
use {
  crate::{
    api,
    components::comments::{
      CommentCard, CommentCardData, CommentsEmptyState, CommentsErrorState, CommentsLoadingState, Composer, ReplyCard,
      ReplyCardData, format_time,
    },
    types::{Article, Comment, CommentSort, Issue, Items, Screen},
  },
  leptos::{prelude::*, task::spawn_local},
};

// ── Debug fixture views ──────────────────────────────────────────

#[cfg(debug_assertions)]
pub(super) fn fixture_view(
  fixture: crate::debug::CommentsFixture,
  screen: RwSignal<Screen>,
  token: Option<RwSignal<Option<String>>>,
  selected: Option<RwSignal<Option<Article>>>,
  login_return_to: Option<RwSignal<Option<Screen>>>,
) -> AnyView {
  if fixture == crate::debug::CommentsFixture::Error {
    return error_fixture(selected, token);
  }
  if fixture == crate::debug::CommentsFixture::RepliesUnavailable {
    return unavailable_replies();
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
  if !composer_frame {
    let reply_page = matches!(
      fixture,
      crate::debug::CommentsFixture::RepliesDefault | crate::debug::CommentsFixture::RepliesOriginalDeleted
    );
    return render_fixture_list(
      fixture,
      FixtureListState {
        items: fixtures,
        screen,
        empty_shown,
        loading_shown,
        error_shown: false,
        login_return_to,
        reply_page,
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
            question=Some(question) suggestions=Some(phrases) on_more=Some(Callback::new(move |()| {}))
            on_suggestion=Some(Callback::new(move |phrase: String| {
                // Local test double: exercise the real insertion path (no API
                // traffic) so the auto-grow Effect is regression-tested.
                crate::components::comments::insert_at_caret(text, &format!("{phrase} "), "composer-textarea");
            }))/>
        {super::comments_fixture_states::overlay(fixture)}
    </section> }.into_any()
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
  let input = RwSignal::new(if reply_page {
    "@도심출근러 ".to_owned()
  } else {
    String::new()
  });
  let input_error = RwSignal::new(String::new());
  let posting = RwSignal::new(false);
  let has_states = empty_shown || loading_shown || error_shown;

  view! {
        <section class="comments-section" aria-label="댓글 (데모)">
            <crate::screens::issue_tabs::IssueTabs active=Screen::Comments
                on_navigate=Callback::new(move |target| screen.set(target))
                on_back=Callback::new(move |()| screen.set(Screen::Home)) save=Some(save_control)/>
            <header class="comments-issue-header"><p class="eyebrow">"사회 · 환경"</p><h1>"주말 도심 차량 통행 제한 검토"</h1></header>
            {if reply_page { view! { <header class="comments-replies-header"><button type="button" aria-label="댓글 목록으로">"‹"</button><h2>"답글"</h2></header> }.into_any() } else {
                view! { <div class="comments-controls-row" role="group" aria-label="댓글 정렬 및 필터">
                    <div class="comments-sort-bar"><button type="button" class="sort-chip" aria-label="정렬: 최신순">"최신순 ⌄"</button></div>
                    <div class="comments-filter-row"><span class="comments-filter-pill">"AI 톤 필터 켜짐"</span></div>
                </div> }.into_any()
            }}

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
                                <div class="comment-thread">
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
            {reply_page.then(|| view! { <Composer is_reply=true reply_target=Some("도심출근러".into())
                text=input error=input_error posting=posting on_submit=Callback::new(move |()| {}) on_cancel=None
                question=Some(RwSignal::new("주변 도로 혼잡 우려, 어떻게 생각하세요?".to_owned())) /> })}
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
            {super::comments_fixture_states::overlay(fixture)}
        </section>
    }.into_any()
}

#[cfg(debug_assertions)]
fn unavailable_replies() -> AnyView {
  view! { <section class="comments-section comments-unavailable" role="status">
      <h1>"볼 수 없는 댓글이에요"</h1>
      <p>"삭제되었거나 신고·차단으로 숨겨진 댓글이에요"</p>
      <button type="button">"댓글 목록으로"</button>
  </section> }
  .into_any()
}

#[cfg(debug_assertions)]
fn error_fixture(selected: Option<RwSignal<Option<Article>>>, token: Option<RwSignal<Option<String>>>) -> AnyView {
  let result_count = RwSignal::new(None::<usize>);
  let error = RwSignal::new(String::new());
  let retry = move || {
    let selected_article = selected
      .and_then(|state| state.get_untracked())
      .map(|article| article.id);
    let token = token.and_then(|state| state.get_untracked());
    spawn_local(async move {
      let article_id = match selected_article {
        Some(id) => Some(id),
        None => api::request::<Items<Issue>>("GET", "/v1/issues", token.as_deref(), None::<&()>)
          .await
          .ok()
          .and_then(|feed| {
            feed
              .items
              .first()
              .and_then(|issue| issue.articles.first().map(|article| article.id))
          }),
      };
      let Some(article_id) = article_id else {
        error.set("이슈를 찾을 수 없어 의견을 다시 불러오지 못했어요.".into());
        return;
      };
      match api::fetch_comments(article_id, token.as_deref(), &CommentSort::Newest, true).await {
        Ok(items) => {
          error.set(String::new());
          result_count.set(Some(items.items.len()));
        },
        Err(message) => error.set(message),
      }
    });
  };
  view! { <section class="comments-section" aria-label="댓글 오류 fixture">
        <div class="comments-error-fixture">
            <CommentsErrorState on_retry=Callback::new(move |()| retry())/>
            <p>{move || error.get()}</p>
            {move || result_count.get().map(|count| view! { <p role="status">{format!("댓글을 다시 불러왔어요 · {count}개")}</p> })}
        </div>
    </section> }.into_any()
}

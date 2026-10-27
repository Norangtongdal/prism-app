//! Debug-only Comments frame fixtures; never used in release builds.
use crate::{api, components::comments::{CommentCard, CommentCardData, ReplyCard, ReplyCardData, Composer, format_time}, types::{Article, Comment, CommentSort, Screen}};
use leptos::{prelude::*, task::spawn_local};

// ── Debug fixture views ──────────────────────────────────────────

#[cfg(debug_assertions)]
pub(super) fn fixture_view(fixture: crate::debug::CommentsFixture, screen: RwSignal<Screen>, token: Option<RwSignal<Option<String>>>, selected: Option<RwSignal<Option<Article>>>) -> AnyView {
    // ComposerState was moved; not needed here

    let _ = screen;
    if fixture == crate::debug::CommentsFixture::Error { return error_fixture(selected, token); }
    let fixtures = super::comments_fixture_data::fixture_comment_list(&fixture);
    let empty_shown = matches!(fixture, crate::debug::CommentsFixture::Empty);
    let loading_shown = matches!(fixture, crate::debug::CommentsFixture::Loading);
    let error_shown = matches!(fixture, crate::debug::CommentsFixture::Error);
    if !matches!(fixture, crate::debug::CommentsFixture::ComposeEmpty | crate::debug::CommentsFixture::ComposeTyping | crate::debug::CommentsFixture::ComposePosting | crate::debug::CommentsFixture::ComposeFailed) {
        return render_fixture_list(fixture, fixtures, screen, empty_shown, loading_shown, error_shown);
    }

    let text = RwSignal::new(match fixture {
        crate::debug::CommentsFixture::ComposeTyping => "생각해볼 점이 많네요".into(),
        crate::debug::CommentsFixture::ComposePosting => "생각해볼 점이 많네요".into(),
        crate::debug::CommentsFixture::ComposeFailed => "생각해볼 점이 많네요".into(),
        _ => String::new(),
    });
    let error = RwSignal::new(match fixture {
        crate::debug::CommentsFixture::ComposeFailed => "댓글 등록에 실패했어요".into(),
        _ => String::new(),
    });
    let posting = RwSignal::new(matches!(fixture, crate::debug::CommentsFixture::ComposePosting));

    view! {
        <section class="comments-section" aria-label="댓글 (데모)">
            <Composer text=text error=error posting=posting
                on_submit=Callback::new(move |()| {}) on_cancel=None/>
            {super::comments_fixture_states::overlay(fixture)}
        </section>
    }.into_any()
}

#[cfg(debug_assertions)]
fn render_fixture_list(
    fixture: crate::debug::CommentsFixture,
    items: Vec<Comment>,
    screen: RwSignal<Screen>,
    empty_shown: bool,
    loading_shown: bool,
    error_shown: bool,
) -> AnyView {
    let sort = RwSignal::new(CommentSort::Newest);
    let guest = fixture == crate::debug::CommentsFixture::Guest;
    let login_prompt = RwSignal::new(false);
    let input = RwSignal::new(String::new());
    let input_error = RwSignal::new(String::new());
    let posting = RwSignal::new(false);
    let _ = screen;

    let sort_options = [
        (CommentSort::Newest, "최신순"),
        (CommentSort::Reactions, "반응순"),
        (CommentSort::Diverse, "다양한 의견 보기"),
    ];

    let has_states = empty_shown || loading_shown || error_shown;

    view! {
        <section class="comments-section" aria-label="댓글 (데모)">
            <div class="comments-sort-bar" role="group" aria-label="정렬">
                {sort_options.into_iter().map(|(val, label)| {
                    let is_active = move || sort.get() == val;
                    view! {
                        <button type="button"
                            class:active=is_active
                            class="sort-chip"
                            on:click=move |_| {}>{label}
                        </button>
                    }
                }).collect_view()}
            </div>

            {if has_states {
                if empty_shown {
                    view! {
                        <div class="comments-empty" role="status">
                            <img src="public/brand/character-surprised.png" alt=""/>
                            <p>"아직 남겨진 의견이 없어요"</p>
                            <span>"첫 의견을 남겨 대화를 시작해 보세요"</span>
                        </div>
                    }.into_any()
                } else if loading_shown {
                    view! {
                        <div class="comments-loading" role="status" aria-busy="true">
                            {(0..3).map(|_| view! { <article class="comment-skeleton"><span/><span/><span/></article> }).collect_view()}
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="comments-error" role="alert">
                            <p>"의견을 불러오지 못했어요"</p>
                            <p>"연결 상태를 확인하고 다시 시도해 주세요"</p>
                            <button class="prism-button" on:click=move |_| {}>"다시 시도"</button>
                        </div>
                    }.into_any()
                }
            } else if items.is_empty() {
                view! {
                    <div class="comments-empty" role="status">
                        <p>"아직 댓글이 없어요"</p>
                        <span>"이 이슈에 대한 첫 의견을 남겨 보세요."</span>
                    </div>
                }.into_any()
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
                                            body: comment.body.clone(),
                                            reaction_count: comment.reaction_count,
                                            reply_count: comment.reply_count,
                                            reacted: comment.reacted,
                                            mine: comment.mine,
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
            {guest.then(|| view! { <Composer text=input error=input_error posting=posting
                on_submit=Callback::new(move |()| login_prompt.set(true)) on_cancel=None
                on_focus=Some(Callback::new(move |()| login_prompt.set(true))) /> })}
            {move || if guest && login_prompt.get() { view! {
                <div class="confirm-overlay" role="presentation">
                    <section class="confirm-dialog" role="alertdialog" aria-label="로그인이 필요해요">
                        <h2>"로그인이 필요해요"</h2>
                        <p>"의견을 남기거나 반응하려면 로그인해 주세요."</p>
                        <button type="button" on:click=move |_| { login_prompt.set(false); screen.set(Screen::Login); }>"로그인하기"</button>
                        <button type="button" on:click=move |_| login_prompt.set(false)>"계속 둘러보기"</button>
                    </section>
                </div>
            }.into_any() } else { view! { <span></span> }.into_any() }}
            {super::comments_fixture_states::overlay(fixture)}
        </section>
    }.into_any()
}

#[cfg(debug_assertions)]
fn error_fixture(selected: Option<RwSignal<Option<Article>>>, token: Option<RwSignal<Option<String>>>) -> AnyView {
    let result_count = RwSignal::new(None::<usize>);
    let error = RwSignal::new(String::new());
    let retry = move |_| {
        let Some(article) = selected.and_then(|state| state.get_untracked()) else { error.set("이슈를 먼저 선택해 주세요.".into()); return; };
        let token = token.and_then(|state| state.get_untracked());
        spawn_local(async move {
            match api::fetch_comments(article.id, token.as_deref(), &CommentSort::Newest, true).await {
                Ok(items) => result_count.set(Some(items.items.len())),
                Err(message) => error.set(message),
            }
        });
    };
    view! { <section class="comments-section" aria-label="댓글 오류 fixture">
        <div class="comments-error" role="alert">
            <p>"의견을 불러오지 못했어요"</p>
            <p>"연결 상태를 확인하고 다시 시도해 주세요"</p>
            <button class="prism-button" on:click=retry>"다시 시도"</button>
            <p>{move || error.get()}</p>
            {move || result_count.get().map(|count| view! { <p role="status">{format!("댓글을 다시 불러왔어요 · {count}개")}</p> })}
        </div>
    </section> }.into_any()
}

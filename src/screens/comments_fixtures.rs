//! Debug-only Comments frame fixtures; never used in release builds.
use crate::{components::comments::{CommentCard, CommentCardData, ReplyCard, ReplyCardData, Composer, format_time}, types::{Comment, CommentSort, Screen}};
use leptos::prelude::*;

// ── Debug fixture views ──────────────────────────────────────────

#[cfg(debug_assertions)]
pub(super) fn fixture_view(fixture: crate::debug::CommentsFixture, screen: RwSignal<Screen>) -> AnyView {
    // ComposerState was moved; not needed here

    let _ = screen;
    let fixtures = fixture_comment_list(&fixture);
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
        </section>
    }.into_any()
}

#[cfg(debug_assertions)]
fn fixture_comment_list(fixture: &crate::debug::CommentsFixture) -> Vec<Comment> {
    match fixture {
        crate::debug::CommentsFixture::Default
        | crate::debug::CommentsFixture::HiddenExpanded
        | crate::debug::CommentsFixture::Guest => vec![
            Comment {
                id: 1, article_id: 1, parent_id: None,
                author: "김독자".into(), author_id: Some(101),
                body: "이 이슈에 대해 좀 더 깊이 알아보고 싶네요.".into(),
                created_at: 1761523200, reaction_count: 5, reply_count: 2,
                reacted: false, mine: false, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                cluster: Some("찬성".into()), replies: vec![
                    Comment {
                        id: 11, article_id: 1, parent_id: Some(1),
                        author: "박시민".into(), author_id: Some(102),
                        body: "저도 같은 생각이에요.".into(),
                        created_at: 1761523800, reaction_count: 2, reply_count: 0,
                        reacted: true, mine: false, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                        cluster: None, replies: vec![],
                    },
                    Comment {
                        id: 12, article_id: 1, parent_id: Some(1),
                        author: "이환경".into(), author_id: Some(103),
                        body: "관련 자료를 찾아보는 걸 추천합니다.".into(),
                        created_at: 1761524400, reaction_count: 1, reply_count: 0,
                        reacted: false, mine: true, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                        cluster: None, replies: vec![],
                    },
                ],
            },
            Comment {
                id: 2, article_id: 1, parent_id: None,
                author: "최비판".into(), author_id: Some(104),
                body: "다른 접근 방식도 고려해볼 필요가 있어요.".into(),
                created_at: 1761525000, reaction_count: 3, reply_count: 1,
                reacted: false, mine: false, toned: true, deleted: false, tone_flagged: false, toned_body: None,
                cluster: Some("반대".into()), replies: vec![
                    Comment {
                        id: 21, article_id: 1, parent_id: Some(2),
                        author: "박시민".into(), author_id: Some(102),
                        body: "예를 들어 어떤 건가요?".into(),
                        created_at: 1761525600, reaction_count: 0, reply_count: 0,
                        reacted: false, mine: false, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                        cluster: None, replies: vec![],
                    },
                ],
            },
        ],
        crate::debug::CommentsFixture::RepliesDefault => vec![
            Comment {
                id: 1, article_id: 1, parent_id: None,
                author: "김독자".into(), author_id: Some(101),
                body: "이 이슈에 대해 좀 더 깊이 알아보고 싶네요.".into(),
                created_at: 1761523200, reaction_count: 5, reply_count: 2,
                reacted: false, mine: false, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                cluster: None, replies: vec![
                    Comment {
                        id: 11, article_id: 1, parent_id: Some(1),
                        author: "박시민".into(), author_id: Some(102),
                        body: "저도 같은 생각이에요.".into(),
                        created_at: 1761523800, reaction_count: 2, reply_count: 0,
                        reacted: true, mine: false, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                        cluster: None, replies: vec![],
                    },
                ],
            },
        ],
        crate::debug::CommentsFixture::MenuMine => vec![
            Comment {
                id: 1, article_id: 1, parent_id: None,
                author: "내이름".into(), author_id: Some(999),
                body: "제 댓글입니다.".into(),
                created_at: 1761523200, reaction_count: 1, reply_count: 0,
                reacted: false, mine: true, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                cluster: None, replies: vec![],
            },
        ],
        crate::debug::CommentsFixture::MenuOthers => vec![
            Comment {
                id: 1, article_id: 1, parent_id: None,
                author: "김독자".into(), author_id: Some(101),
                body: "다른 사용자의 댓글입니다.".into(),
                created_at: 1761523200, reaction_count: 2, reply_count: 0,
                reacted: false, mine: false, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                cluster: None, replies: vec![],
            },
        ],
        crate::debug::CommentsFixture::DeletedPlaceholder => vec![
            Comment {
                id: 1, article_id: 1, parent_id: None,
                author: String::new(), author_id: None,
                body: String::new(),
                created_at: 0, reaction_count: 0, reply_count: 0,
                reacted: false, mine: false, toned: false, deleted: true, tone_flagged: false, toned_body: None,
                cluster: None, replies: vec![],
            },
        ],
        crate::debug::CommentsFixture::Profile => vec![
            Comment {
                id: 1, article_id: 1, parent_id: None,
                author: "김독자".into(), author_id: Some(101),
                body: "프로필을 확인해 볼 수 있는 댓글입니다.".into(),
                created_at: 1761523200, reaction_count: 3, reply_count: 0,
                reacted: false, mine: false, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                cluster: None, replies: vec![],
            },
        ],
        crate::debug::CommentsFixture::UrlPosted
        | crate::debug::CommentsFixture::ComposePosted => vec![
            Comment {
                id: 1, article_id: 1, parent_id: None,
                author: "내이름".into(), author_id: Some(999),
                body: "방금 등록한 댓글입니다.".into(),
                created_at: 1761523200, reaction_count: 0, reply_count: 0,
                reacted: false, mine: true, toned: false, deleted: false, tone_flagged: false, toned_body: None,
                cluster: None, replies: vec![],
            },
        ],
        _ => vec![],
    }
}

#[cfg(debug_assertions)]
fn render_fixture_list(
    _fixture: crate::debug::CommentsFixture,
    items: Vec<Comment>,
    screen: RwSignal<Screen>,
    empty_shown: bool,
    loading_shown: bool,
    error_shown: bool,
) -> AnyView {
    let sort = RwSignal::new(CommentSort::Newest);
    let _ = screen;

    let sort_options = [
        (CommentSort::Newest, "최신순"),
        (CommentSort::Reactions, "공감순"),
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
                            <p>"아직 댓글이 없어요"</p>
                            <span>"이 이슈에 대한 첫 의견을 남겨 보세요."</span>
                        </div>
                    }.into_any()
                } else if loading_shown {
                    view! {
                        <div class="comments-loading" role="status" aria-busy="true">
                            <p>"댓글을 불러오는 중…"</p>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="comments-error" role="alert">
                            <p>"댓글을 불러오지 못했어요"</p>
                            <button class="prism-button">"다시 시도"</button>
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
                                        on_react=Callback::new(move |()| {})
                                        on_reply=Callback::new(move |()| {})
                                        on_more=Callback::new(move |()| {})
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
        </section>
    }.into_any()
}

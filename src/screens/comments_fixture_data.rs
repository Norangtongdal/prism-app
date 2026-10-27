//! Debug-only seed comment records for the Comments fixture routes.
use crate::types::Comment;

#[cfg(debug_assertions)]
pub(super) fn fixture_comment_list(fixture: &crate::debug::CommentsFixture) -> Vec<Comment> {
    match fixture {
        crate::debug::CommentsFixture::HiddenExpanded => {
            let mut items = fixture_comment_list(&crate::debug::CommentsFixture::Default);
            if let Some(hidden) = items.get_mut(1) {
                hidden.body.clear();
                hidden.tone_flagged = true;
                hidden.toned_body = Some("이런 정책은 현장 상인 의견을 먼저 충분히 들어봤으면 해요. 일방적으로 정해지는 것 같아 아쉬워요.".into());
            }
            items
        },
        crate::debug::CommentsFixture::Default | crate::debug::CommentsFixture::Guest => sample_comments(),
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
fn sample_comments() -> Vec<Comment> {
    let now = (js_sys::Date::now() / 1000.0) as i64;
    let make = |id, author: &str, body: &str, age_seconds, reactions, replies, mine| Comment {
        id, article_id: 1, parent_id: None, author: author.into(), author_id: Some(id + 100),
        body: body.into(), created_at: now - age_seconds, reaction_count: reactions, reply_count: replies,
        reacted: false, mine, toned: false, deleted: false, tone_flagged: false, toned_body: None,
        cluster: None, replies: vec![],
    };
    let mut first = make(1, "도심출근러", "대기질 개선은 꼭 필요하다고 생각해요. 다만 주변 도로로 차량이 몰리는 건 아닌지, 비슷한 제도를 먼저 운영한 도시 사례가 궁금해요.", 7200, 2, 3, false);
    first.replies = vec![
        Comment { id: 11, article_id: 1, parent_id: Some(1), author: "둘기".into(), author_id: Some(211),
            body: "@도심출근러 저도 다른 도시 사례가 궁금해요. 시행 전후를 비교한 자료가 있으면 좋겠어요.".into(),
            created_at: now - 3600, reaction_count: 0, reply_count: 0, reacted: false, mine: false, toned: false,
            tone_flagged: false, toned_body: None, deleted: false, cluster: None, replies: vec![] },
        Comment { id: 12, article_id: 1, parent_id: Some(1), author: "산책하는시민".into(), author_id: Some(212),
            body: "@둘기 시범 운영 기간에 버스 배차도 같이 늘린다면 찬성이에요.".into(),
            created_at: now - 2400, reaction_count: 0, reply_count: 0, reacted: false, mine: false, toned: false,
            tone_flagged: false, toned_body: None, deleted: false, cluster: None, replies: vec![] },
    ];
    let mut hidden = make(2, "골목가게", "", 10_800, 0, 0, false);
    hidden.tone_flagged = true;
    hidden.toned = true;
    hidden.toned_body = Some("이런 정책은 현장 상인 의견을 먼저 충분히 들어봤으면 해요. 일방적으로 정해지는 것 같아 아쉬워요.".into());
    let bus = make(3, "버스타는사람", "버스 배차가 늘어난다면 찬성이에요. 주말에 도심 가는 게 오히려 편해질 수도 있을 것 같아요.", 18_000, 1, 0, false);
    let own = make(4, "나연", "주말만 시행한다면 출퇴근 영향은 크지 않을 것 같아요. 다만 예외 차량 기준은 미리 공개됐으면 좋겠어요.", 86_400, 2, 0, true);
    vec![first, hidden, bus, own]
}

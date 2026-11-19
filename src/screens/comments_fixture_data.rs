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
        hidden.toned_body = Some(
          "이런 정책은 현장 상인 의견을 먼저 충분히 들어봤으면 해요. 일방적으로 정해지는 것 같아 아쉬워요.".into(),
        );
      }
      items
    },
    crate::debug::CommentsFixture::Default => sample_comments(),
    crate::debug::CommentsFixture::Guest => {
      let mut items = sample_comments();
      if let Some(own) = items.get_mut(3) {
        own.mine = false;
        own.reacted = false;
      }
      items
    },
    // Figma 8010:5404: the list stays visible in reply mode; the target root is highlighted.
    crate::debug::CommentsFixture::ReplyModeList => sample_comments(),
    crate::debug::CommentsFixture::RepliesDefault => {
      let mut root = sample_comments().remove(0);
      root.replies.push(third_reply());
      vec![root]
    },
    crate::debug::CommentsFixture::RepliesOriginalDeleted => {
      let mut root = sample_comments().remove(0);
      root.body.clear();
      root.deleted = true;
      root.replies.push(third_reply());
      vec![root]
    },
    crate::debug::CommentsFixture::MenuMine => vec![Comment {
      id:             1,
      article_id:     1,
      parent_id:      None,
      author:         "내이름".into(),
      author_id:      Some(999),
      body:           "제 댓글입니다.".into(),
      created_at:     1761523200,
      edited_at:      None,
      reaction_count: 1,
      reply_count:    0,
      reacted:        false,
      mine:           true,
      toned:          false,
      deleted:        false,
      tone_flagged:   false,
      toned_body:     None,
      cluster:        None,
      replies:        vec![],
    }],
    crate::debug::CommentsFixture::MenuOthers => vec![Comment {
      id:             1,
      article_id:     1,
      parent_id:      None,
      author:         "김독자".into(),
      author_id:      Some(101),
      body:           "다른 사용자의 댓글입니다.".into(),
      created_at:     1761523200,
      edited_at:      None,
      reaction_count: 2,
      reply_count:    0,
      reacted:        false,
      mine:           false,
      toned:          false,
      deleted:        false,
      tone_flagged:   false,
      toned_body:     None,
      cluster:        None,
      replies:        vec![],
    }],
    crate::debug::CommentsFixture::EditActive => {
      let mut own = sample_comments().remove(3);
      own.body = "주말에만 시행하면 괜찮을 것 같아요. 왜냐하면 버스 배차가 함께 늘어나기 때문이에요.".into();
      own.reply_count = 1;
      let mut reply = third_reply();
      reply.id = 41;
      reply.parent_id = Some(own.id);
      own.replies = vec![reply];
      vec![own]
    },
    crate::debug::CommentsFixture::EditDone => {
      let mut own = sample_comments().remove(3);
      own.body = "주말에만 시행하면 괜찮을 것 같아요. 다만 버스 배차가 함께 늘어나야 해요.".into();
      own.edited_at = Some((js_sys::Date::now() / 1000.0) as i64 - 30);
      own.reply_count = 1;
      let mut reply = third_reply();
      reply.id = 41;
      reply.parent_id = Some(own.id);
      own.replies = vec![reply];
      vec![own]
    },
    crate::debug::CommentsFixture::DeleteConfirm => {
      let mut own = sample_comments().remove(3);
      own.reply_count = 1;
      let mut reply = third_reply();
      reply.id = 41;
      reply.parent_id = Some(own.id);
      own.replies = vec![reply];
      vec![own]
    },
    crate::debug::CommentsFixture::DeleteDone => sample_comments(),
    crate::debug::CommentsFixture::ReportReasons | crate::debug::CommentsFixture::BlockConfirm => {
      vec![sample_comments().remove(0)]
    },
    crate::debug::CommentsFixture::ReportDone | crate::debug::CommentsFixture::BlockDone => {
      let mut visible = sample_comments();
      visible.remove(0);
      visible
    },
    crate::debug::CommentsFixture::DeletedPlaceholder => vec![Comment {
      id:             1,
      article_id:     1,
      parent_id:      None,
      author:         String::new(),
      author_id:      None,
      body:           String::new(),
      created_at:     0,
      edited_at:      None,
      reaction_count: 0,
      reply_count:    0,
      reacted:        false,
      mine:           false,
      toned:          false,
      deleted:        true,
      tone_flagged:   false,
      toned_body:     None,
      cluster:        None,
      replies:        vec![],
    }],
    crate::debug::CommentsFixture::Profile => vec![Comment {
      id:             1,
      article_id:     1,
      parent_id:      None,
      author:         "김독자".into(),
      author_id:      Some(101),
      body:           "프로필을 확인해 볼 수 있는 댓글입니다.".into(),
      created_at:     1761523200,
      edited_at:      None,
      reaction_count: 3,
      reply_count:    0,
      reacted:        false,
      mine:           false,
      toned:          false,
      deleted:        false,
      tone_flagged:   false,
      toned_body:     None,
      cluster:        None,
      replies:        vec![],
    }],
    crate::debug::CommentsFixture::ComposePosted => {
      let mut mine = fixture_comment_list(&crate::debug::CommentsFixture::UrlPosted).remove(0);
      mine.id = 900;
      mine.author = "나연".into();
      mine.body = "주말에만 시행하면 괜찮을 것 같아요. 왜냐하면 버스 배차가 함께 늘어나기 때문이에요.".into();
      let mut items = sample_comments();
      items.insert(0, mine);
      items
    },
    crate::debug::CommentsFixture::UrlPosted => vec![Comment {
      id:             1,
      article_id:     1,
      parent_id:      None,
      author:         "내이름".into(),
      author_id:      Some(999),
      body:
        "주말에만 시행하면 괜찮을 것 같아요. 다른 도시 사례도 같이 보면 좋겠어요 news.sample.kr/policy/weekend".into(),
      created_at:     1761523200,
      edited_at:      None,
      reaction_count: 0,
      reply_count:    0,
      reacted:        false,
      mine:           true,
      toned:          false,
      deleted:        false,
      tone_flagged:   false,
      toned_body:     None,
      cluster:        None,
      replies:        vec![],
    }],
    _ => vec![],
  }
}

#[cfg(debug_assertions)]
fn third_reply() -> Comment {
  let now = (js_sys::Date::now() / 1000.0) as i64;
  Comment {
    id:             13,
    article_id:     1,
    parent_id:      Some(1),
    author:         "토론참여자".into(),
    author_id:      Some(213),
    body:           "다른 도시 사례를 비교하면 적용 기준을 정하는 데 도움이 될 것 같아요.".into(),
    created_at:     now - 1800,
    edited_at:      None,
    reaction_count: 0,
    reply_count:    0,
    reacted:        false,
    mine:           false,
    toned:          false,
    deleted:        false,
    tone_flagged:   false,
    toned_body:     None,
    cluster:        None,
    replies:        vec![],
  }
}

#[cfg(debug_assertions)]
/// The thread shown behind the composer in draft/posting/failed frames (Figma 8010:558, 698, 734).
#[cfg(debug_assertions)]
pub(super) fn composer_backdrop() -> Vec<Comment> {
  sample_comments()
}

#[cfg(debug_assertions)]
fn sample_comments() -> Vec<Comment> {
  let now = (js_sys::Date::now() / 1000.0) as i64;
  let make = |id, author: &str, body: &str, age_seconds, reactions, replies, mine| Comment {
    id,
    article_id: 1,
    parent_id: None,
    author: author.into(),
    author_id: Some(id + 100),
    body: body.into(),
    created_at: now - age_seconds,
    edited_at: None,
    reaction_count: reactions,
    reply_count: replies,
    reacted: false,
    mine,
    toned: false,
    deleted: false,
    tone_flagged: false,
    toned_body: None,
    cluster: None,
    replies: vec![],
  };
  let mut first = make(
    1,
    "도심출근러",
    "대기질 개선은 꼭 필요하다고 생각해요. 다만 주변 도로로 차량이 몰리는 건 아닌지, 비슷한 제도를 먼저 운영한 도시 사례가 궁금해요.",
    7200,
    2,
    3,
    false,
  );
  first.replies = vec![
    Comment {
      id:             11,
      article_id:     1,
      parent_id:      Some(1),
      author:         "둘기".into(),
      author_id:      Some(211),
      body:           "@도심출근러 저도 다른 도시 사례가 궁금해요. 시행 전후를 비교한 자료가 있으면 좋겠어요.".into(),
      created_at:     now - 3600,
      edited_at:      None,
      reaction_count: 0,
      reply_count:    0,
      reacted:        false,
      mine:           false,
      toned:          false,
      tone_flagged:   false,
      toned_body:     None,
      deleted:        false,
      cluster:        None,
      replies:        vec![],
    },
    Comment {
      id:             12,
      article_id:     1,
      parent_id:      Some(1),
      author:         "산책하는시민".into(),
      author_id:      Some(212),
      body:           "@둘기 시범 운영 기간에 버스 배차도 같이 늘린다면 찬성이에요.".into(),
      created_at:     now - 2400,
      edited_at:      None,
      reaction_count: 0,
      reply_count:    0,
      reacted:        false,
      mine:           false,
      toned:          false,
      tone_flagged:   false,
      toned_body:     None,
      deleted:        false,
      cluster:        None,
      replies:        vec![],
    },
  ];
  let mut hidden = make(2, "골목가게", "", 10_800, 0, 0, false);
  hidden.tone_flagged = true;
  hidden.toned = true;
  hidden.toned_body =
    Some("이런 정책은 현장 상인 의견을 먼저 충분히 들어봤으면 해요. 일방적으로 정해지는 것 같아 아쉬워요.".into());
  let bus = make(
    3,
    "버스타는사람",
    "버스 배차가 늘어난다면 찬성이에요. 주말에 도심 가는 게 오히려 편해질 수도 있을 것 같아요.",
    18_000,
    1,
    0,
    false,
  );
  let own = make(
    4,
    "나연",
    "주말만 시행한다면 출퇴근 영향은 크지 않을 것 같아요. 다만 예외 차량 기준은 미리 공개됐으면 좋겠어요.",
    86_400,
    2,
    0,
    true,
  );
  vec![first, hidden, bus, own]
}

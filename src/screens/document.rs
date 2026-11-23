//! Static in-app policy documents (MVP G, Figma `8010:1088` 약관 문서).
//!
//! Every document shares one frame: a title, a pending-review notice, the
//! effective date, and headed clauses. The clause text is an explicitly marked
//! placeholder — it must not be presented as a finalized 운영·법무 document.
use {
  crate::types::{DocKind, Screen},
  leptos::prelude::*,
};

struct Clause {
  heading: &'static str,
  body:    &'static [&'static str],
}

/// Effective date shown under the title. The review qualifier stays until
/// 운영·법무 sign-off, so no reader mistakes the draft for a final policy.
const EFFECTIVE_DATE: &str = "시행일: 2026년 11월 23일 (운영·법무 검토 중)";
/// Figma 8010:1088 shows the terms with their own date and no review notice.
const TERMS_EFFECTIVE_DATE: &str = "시행일 2026년 10월 20일";
const PENDING_NOTICE: &str =
  "이 문서는 베타 기간 임시 문안입니다. 운영·법무 검토 후 확정되며, 확정 전까지는 참고용으로만 제공됩니다.";

/// The terms frame has no review notice; the other documents keep theirs.
fn pending_notice(kind: DocKind) -> Option<&'static str> {
  match kind {
    DocKind::Terms => None,
    DocKind::Privacy | DocKind::Licenses => Some(PENDING_NOTICE),
  }
}

fn effective_date(kind: DocKind) -> &'static str {
  match kind {
    DocKind::Terms => TERMS_EFFECTIVE_DATE,
    DocKind::Privacy | DocKind::Licenses => EFFECTIVE_DATE,
  }
}

fn clauses(kind: DocKind) -> &'static [Clause] {
  match kind {
    DocKind::Terms => &[
      Clause {
        heading: "제1조 (목적)",
        body: &["이 약관은 Prism(이하 \"서비스\")의 이용 조건과 절차, 이용자와 서비스의 권리·의무를 정하는 것을 목적으로 해요."],
      },
      Clause {
        heading: "제2조 (정의)",
        body: &["\"이슈\"는 같은 사건이나 주제를 다룬 여러 보도를 묶은 콘텐츠를 말해요. \"댓글\"은 이용자가 이슈에 공개적으로 남기는 의견을 말해요."],
      },
      Clause {
        heading: "제3조 (약관의 효력)",
        body: &["이 약관은 서비스 화면에 게시하거나 그 밖의 방법으로 알림으로써 효력이 생겨요."],
      },
    ],
    DocKind::Privacy => &[
      Clause {
        heading: "1. 수집하는 정보",
        body: &[
          "기기 식별자와 이용자가 입력한 닉네임을 수집합니다. 로그인 없이 이용하며 이메일·비밀번호는 수집하지 않습니다.",
          "서비스 이용 과정에서 작성한 댓글과 생각 기록이 저장됩니다.",
        ],
      },
      Clause {
        heading: "2. 이용 목적",
        body: &["기기별 계정을 구분하고, 작성한 댓글·기록을 유지하며, 의견 지도와 같은 기능을 제공하기 위해 이용합니다."],
      },
      Clause {
        heading: "3. 보관 기간",
        body: &["수집한 정보는 서비스 제공에 필요한 기간 동안 보관하며, 이용자가 삭제를 요청하면 지체 없이 파기합니다."],
      },
      Clause {
        heading: "4. 제3자 제공",
        body: &["법령에 근거한 경우를 제외하고 이용자의 정보를 제3자에게 제공하지 않습니다."],
      },
      Clause {
        heading: "5. 베타 테스터 댓글 수집·활용",
        body: &[
          "베타 기간에 작성된 댓글은 서비스 품질 개선과 의견 지도 생성에 활용될 수 있습니다.",
          "활용 범위는 통계·분석 목적이며, 개별 이용자를 식별하는 형태로 공개하지 않습니다.",
        ],
      },
    ],
    DocKind::Licenses => &[
      Clause {
        heading: "오픈소스 소프트웨어",
        body: &[
          "이 앱은 Rust, Leptos, Tauri, wasm-bindgen, gloo-net 및 web-sys를 사용합니다. 각 소프트웨어는 MIT 또는 Apache-2.0 라이선스로 배포됩니다.",
          "전체 라이선스 전문은 각 프로젝트의 배포 저장소에서 확인할 수 있습니다.",
        ],
      },
      Clause {
        heading: "폰트와 이미지",
        body: &["앱에 사용된 폰트와 브랜드 이미지는 Prism이 정당한 권리를 보유하거나 라이선스를 취득한 자료입니다."],
      },
    ],
  }
}

#[component]
pub fn Document(screen: RwSignal<Screen>, kind: DocKind) -> impl IntoView {
  let clauses = clauses(kind);
  view! {
      <section class="page document-screen" aria-labelledby="document-title">
          <header class="document-topbar">
              // A document opened from the consent step returns there (spec 1-7 · QA A-15);
              // one opened from Settings returns to Settings.
              <button type="button" class="auth-back" aria-label="뒤로 가기"
                  on:click=move |_| screen.set(if crate::session::consent_recorded() { Screen::Settings } else { Screen::Terms })>
                  <img src="public/brand/icons/arrow-left.svg" alt=""/>
              </button>
              <h1 id="document-title">{kind.title()}</h1>
          </header>
          {pending_notice(kind).map(|notice| view! { <p class="document-pending" role="note">{notice}</p> })}
          <p class="document-date">{effective_date(kind)}</p>
          <article class="document-body">
              {clauses.iter().map(|clause| view! {
                  <section>
                      <h2>{clause.heading}</h2>
                      {clause.body.iter().map(|paragraph| view! { <p>{*paragraph}</p> }).collect_view()}
                  </section>
              }).collect_view()}
          </article>
      </section>
  }
}

#[cfg(test)]
mod tests {
  use super::{clauses, pending_notice, EFFECTIVE_DATE, PENDING_NOTICE};
  use crate::types::DocKind;

  #[test]
  fn every_document_has_clauses_and_a_pending_review_notice() {
    for kind in [DocKind::Terms, DocKind::Privacy, DocKind::Licenses] {
      let list = clauses(kind);
      assert!(!list.is_empty(), "{} has no clauses", kind.title());
      assert!(list.iter().all(|clause| !clause.heading.is_empty() && !clause.body.is_empty()));
    }
    assert!(PENDING_NOTICE.contains("검토"));
    assert!(EFFECTIVE_DATE.contains("시행일"));
    assert!(pending_notice(DocKind::Terms).is_none());
    assert!(pending_notice(DocKind::Privacy).is_some());
  }

  #[test]
  fn privacy_document_covers_beta_comment_collection() {
    assert!(clauses(DocKind::Privacy)
      .iter()
      .any(|clause| clause.heading.contains("베타 테스터 댓글")));
  }
}

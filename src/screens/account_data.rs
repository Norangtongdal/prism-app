//! Static labels for the account and research-only agreement views.

/// Onboarding consent items (MVP D5): marketing consent is dropped and the beta
/// tester comment collection/use agreement is added. Every listed item is
/// required because comments are the core of the beta.
pub const MOCK_TERMS: [(&str, bool, bool); 4] = [
  ("[필수] 서비스 이용약관 동의", true, true),
  ("[필수] 개인정보 수집·이용 동의", true, true),
  ("[필수] 만 14세 이상이에요", true, false),
  ("[필수] 댓글 공개·AI 분석 이용 동의", true, true),
];

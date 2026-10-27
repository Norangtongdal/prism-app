//! Static labels for the account and research-only agreement views.

pub const SSO_BUTTONS: [(&str, &str); 3] = [
    ("kakao", "카카오로 계속하기"),
    ("google", "Google로 계속하기"),
    ("apple", "Apple로 계속하기"),
];
pub const MOCK_TERMS: [(&str, bool, bool); 4] = [
    ("[필수] 서비스 이용약관 동의", true, true),
    ("[필수] 개인정보 수집·이용 동의", true, true),
    ("[필수] 만 14세 이상이에요", true, false),
    ("[선택] 마케팅 정보 수신 동의", false, true),
];

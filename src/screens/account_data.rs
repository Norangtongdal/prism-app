//! Static labels for the account and research-only agreement views.

pub const SSO_PROVIDERS: [&str; 3] = ["카카오", "구글", "애플"];
pub const MOCK_TERMS: [(&str, bool); 4] = [
    ("[필수] 서비스 이용약관 동의", true),
    ("[필수] 개인정보 수집·이용 동의", true),
    ("[필수] 만 14세 이상이에요", true),
    ("[선택] 마케팅 정보 수신 동의", false),
];

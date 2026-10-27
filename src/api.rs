//! Browser HTTP adapter. Tokens are never logged or placed in URLs.
use {
    gloo_net::http::Request,
    serde::{Serialize, de::DeserializeOwned},
};

#[derive(serde::Deserialize)]
struct ErrorBody {
    error: Option<String>,
}

pub fn error_message(status: u16, code: Option<&str>) -> &'static str {
    match code {
        Some("invalid_input") => "입력한 내용을 확인해 주세요.",
        Some("invalid_filter") => "검색어나 분야 필터를 확인해 주세요.",
        Some("invalid_credentials") => "이메일 또는 비밀번호를 다시 확인해 주세요.",
        Some("login_required") => "로그인 정보가 만료되었습니다. 다시 로그인해 주세요.",
        Some("account_unavailable") => "이미 사용 중인 이메일입니다.",
        Some("rate_limited") => "시도 횟수가 너무 많습니다. 잠시 뒤에 다시 시도해 주세요.",
        Some("not_found") => "요청한 기사나 콘텐츠를 찾을 수 없습니다.",
        Some("origin_denied") => "허용되지 않은 앱 연결입니다.",
        _ if status >= 500 => "서버에 문제가 발생했습니다. 잠시 뒤 다시 시도해 주세요.",
        _ => "요청을 처리하지 못했습니다. 다시 시도해 주세요.",
    }
}

fn endpoint(path: &str) -> Result<String, String> {
    let base = option_env!("PRISM_API_URL").unwrap_or("https://prism.bdev.io");
    if !base.starts_with("https://") && base != "http://127.0.0.1:8787" {
        return Err("HTTPS API 주소가 필요합니다.".into());
    }
    Ok(format!("{base}{path}"))
}

pub async fn request<T: DeserializeOwned>(
    method: &str,
    path: &str,
    token: Option<&str>,
    payload: Option<&impl Serialize>,
) -> Result<T, String> {
    let session_generation = token.map(|_| crate::session::generation());
    let url = endpoint(path)?;
    let mut builder = match method {
        "GET" => Request::get(&url),
        "POST" => Request::post(&url),
        "PUT" => Request::put(&url),
        "DELETE" => Request::delete(&url),
        _ => return Err("지원하지 않는 요청입니다.".into()),
    };
    if let Some(token) = token {
        builder = builder.header("Authorization", &format!("Bearer {token}"));
    }
    let req = if let Some(body) = payload {
        builder
            .json(body)
            .map_err(|_| "요청을 만들지 못했습니다.")?
    } else {
        builder.build().map_err(|_| "요청을 만들지 못했습니다.")?
    };
    let response = req
        .send()
        .await
        .map_err(|_| "네트워크에 연결할 수 없습니다. 다시 시도해 주세요.")?;
    if !response.ok() {
        let status = response.status();
        let code = response
            .json::<ErrorBody>()
            .await
            .ok()
            .and_then(|body| body.error);
        if status == 401 && token.is_some() {
            if let (Some(generation), Some(token)) = (session_generation, token) {
                crate::session::notify_expired(generation, token);
            }
        }
        return Err(error_message(status, code.as_deref()).into());
    }
    response
        .json::<T>()
        .await
        .map_err(|_| "서버 응답을 읽을 수 없습니다.".into())
}

#[cfg(test)]
mod tests {
    use super::error_message;

    #[test]
    fn api_codes_have_distinct_korean_messages() {
        let codes = [
            "invalid_input",
            "invalid_filter",
            "invalid_credentials",
            "login_required",
            "account_unavailable",
            "rate_limited",
            "not_found",
            "origin_denied",
        ];
        let messages: std::collections::HashSet<_> = codes
            .iter()
            .map(|code| error_message(400, Some(code)))
            .collect();
        assert_eq!(messages.len(), codes.len());
        assert_eq!(
            error_message(401, Some("invalid_credentials")),
            "이메일 또는 비밀번호를 다시 확인해 주세요."
        );
        assert_eq!(
            error_message(503, None),
            "서버에 문제가 발생했습니다. 잠시 뒤 다시 시도해 주세요."
        );
        assert_eq!(
            error_message(418, None),
            "요청을 처리하지 못했습니다. 다시 시도해 주세요."
        );
    }
}

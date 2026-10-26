//! Browser HTTP adapter. Tokens remain in memory and are never logged or placed in URLs.
use gloo_net::http::Request;
use serde::{de::DeserializeOwned, Serialize};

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
        return Err(match response.status() {
            400 => "입력 값을 확인해 주세요.",
            401 => "로그인이 필요하거나 인증 정보가 올바르지 않습니다.",
            409 => "이미 사용 중인 이메일입니다.",
            429 => "시도 횟수가 너무 많습니다. 잠시 뒤에 다시 시도해 주세요.",
            _ => "요청에 실패했습니다. 다시 시도해 주세요.",
        }
        .into());
    }
    response
        .json::<T>()
        .await
        .map_err(|_| "서버 응답을 읽을 수 없습니다.".into())
}

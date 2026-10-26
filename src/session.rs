//! Webview adapter for the native Tauri Keychain commands; session tokens never
//! use web storage.

use {
    js_sys::{Function, Object, Promise, Reflect},
    serde::de::DeserializeOwned,
    std::cell::{Cell, RefCell},
    wasm_bindgen::{JsCast, JsValue},
    wasm_bindgen_futures::JsFuture,
};

thread_local! {
    static SESSION_GENERATION: Cell<u32> = const { Cell::new(0) };
    static EXPIRY_HANDLER: RefCell<Option<ExpiryHandler>> = const { RefCell::new(None) };
}

type ExpiryHandler = Box<dyn Fn(u32, String)>;

pub fn generation() -> u32 { SESSION_GENERATION.with(Cell::get) }

pub fn advance_generation() -> u32 {
    SESSION_GENERATION.with(|generation| {
        let next = generation.get().wrapping_add(1);
        generation.set(next);
        next
    })
}

pub fn register_expiry_handler(handler: impl Fn(u32, String) + 'static) {
    EXPIRY_HANDLER.with(|slot| *slot.borrow_mut() = Some(Box::new(handler)));
}

pub fn notify_expired(request_generation: u32, token: &str) {
    EXPIRY_HANDLER.with(|slot| {
        if let Some(handler) = slot.borrow().as_ref() {
            handler(request_generation, token.to_owned());
        }
    });
}

fn invoke(command: &str, args: &JsValue) -> Result<Promise, String> {
    let window = web_sys::window().ok_or_else(|| "앱 창에 연결할 수 없습니다.".to_string())?;
    let tauri = Reflect::get(window.as_ref(), &"__TAURI__".into())
        .map_err(|_| "기기 키체인 연결을 사용할 수 없습니다.".to_string())?;
    if tauri.is_undefined() || tauri.is_null() {
        return Err("기기 키체인 연결을 사용할 수 없습니다.".into());
    }
    let core =
        Reflect::get(&tauri, &"core".into()).map_err(|_| "기기 키체인 연결을 사용할 수 없습니다.".to_string())?;
    let function = Reflect::get(&core, &"invoke".into())
        .map_err(|_| "기기 키체인 연결을 사용할 수 없습니다.".to_string())?
        .dyn_into::<Function>()
        .map_err(|_| "기기 키체인 연결을 사용할 수 없습니다.".to_string())?;
    let promise = function
        .call2(&core, &JsValue::from_str(command), args)
        .map_err(|_| "기기 키체인 요청에 실패했습니다.".to_string())?;
    promise
        .dyn_into::<Promise>()
        .map_err(|_| "기기 키체인 응답을 읽을 수 없습니다.".to_string())
}

async fn call<T: DeserializeOwned>(command: &str, args: &JsValue) -> Result<T, String> {
    let result = JsFuture::from(invoke(command, args)?)
        .await
        .map_err(|_| "기기 키체인 요청을 완료하지 못했습니다.".to_string())?;
    serde_wasm_bindgen::from_value(result).map_err(|_| "기기 키체인 응답을 해석하지 못했습니다.".to_string())
}

fn native_shell_available() -> bool {
    web_sys::window()
        .and_then(|window| Reflect::get(window.as_ref(), &"__TAURI__".into()).ok())
        .is_some_and(|value| !value.is_null() && !value.is_undefined())
}

pub async fn load() -> Result<Option<String>, String> {
    if !native_shell_available() {
        return Ok(None);
    }
    call("session_token_load", &Object::new().into()).await
}

pub async fn store(token: &str) -> Result<bool, String> {
    if !native_shell_available() {
        return Ok(false);
    }
    let args = Object::new();
    Reflect::set(&args, &"token".into(), &JsValue::from_str(token))
        .map_err(|_| "기기 키체인 요청을 만들지 못했습니다.".to_string())?;
    call::<()>("session_token_store", &args.into()).await?;
    Ok(true)
}

pub async fn delete(expected_token: Option<&str>) -> Result<(), String> {
    if !native_shell_available() {
        return Ok(());
    }
    let Some(expected_token) = expected_token else {
        return Ok(());
    };
    let args = Object::new();
    Reflect::set(
        &args,
        &"expectedToken".into(),
        &JsValue::from_str(expected_token),
    )
    .map_err(|_| "기기 키체인 요청을 만들지 못했습니다.".to_string())?;
    call("session_token_delete", &args.into()).await
}

#[cfg(test)]
mod tests {
    use super::{advance_generation, generation};

    #[test]
    fn session_generation_advances_on_replacement() {
        let old = generation();
        let current = advance_generation();
        assert_ne!(old, current);
    }
}

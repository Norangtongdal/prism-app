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
  let core = Reflect::get(&tauri, &"core".into()).map_err(|_| "기기 키체인 연결을 사용할 수 없습니다.".to_string())?;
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

// ── Anonymous device identity (MVP A1) ─────────────────────────────

/// Stored display nickname. It is not a secret, so it lives in local storage
/// where the greeting can read it synchronously.
pub const NICKNAME_KEY: &str = "prism-nickname";
const DEVICE_KEY: &str = "prism-device-id";

fn local_storage() -> Option<web_sys::Storage> {
  web_sys::window()?.local_storage().ok().flatten()
}

pub fn stored_nickname() -> Option<String> {
  local_storage()?
    .get_item(NICKNAME_KEY)
    .ok()
    .flatten()
    .filter(|value| !value.trim().is_empty())
}

pub fn store_nickname(value: &str) -> bool {
  local_storage()
    .and_then(|storage| storage.set_item(NICKNAME_KEY, value).ok())
    .is_some()
}

/// One-time consent marker (MVP D5). Consent has no server record; the device
/// remembers that the required agreements were accepted.
pub const CONSENT_KEY: &str = "prism-consented";

pub fn consent_recorded() -> bool {
  local_storage()
    .and_then(|storage| storage.get_item(CONSENT_KEY).ok().flatten())
    .as_deref()
    == Some("yes")
}

pub fn store_consent() -> bool {
  local_storage()
    .and_then(|storage| storage.set_item(CONSENT_KEY, "yes").ok())
    .is_some()
}

/// 32 random bytes as unpadded base64url (43 characters of `[A-Za-z0-9_-]`),
/// which satisfies the API device-key pattern. `None` when the webview exposes
/// no crypto source; the caller then falls back to its offline state.
pub fn generate_device_id() -> Option<String> {
  let crypto = web_sys::window()?.crypto().ok()?;
  let mut bytes = [0_u8; 32];
  crypto.get_random_values_with_u8_array(&mut bytes).ok()?;
  Some(encode_base64url(&bytes))
}

/// Unpadded base64url over the given bytes. Kept separate from the crypto call
/// so the alphabet and length contract can be unit-tested off-browser.
fn encode_base64url(bytes: &[u8]) -> String {
  const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
  let mut id = String::with_capacity(bytes.len().div_ceil(3) * 4);
  let mut buffer = 0_u32;
  let mut bits = 0_u32;
  for byte in bytes {
    buffer = (buffer << 8) | u32::from(*byte);
    bits += 8;
    while bits >= 6 {
      bits -= 6;
      id.push(ALPHABET[((buffer >> bits) & 0x3f) as usize] as char);
    }
  }
  if bits > 0 {
    id.push(ALPHABET[((buffer << (6 - bits)) & 0x3f) as usize] as char);
  }
  id
}

/// Reads the device id from the native keychain when available, so an app
/// reinstall keeps its anonymous account, then falls back to local storage.
pub async fn load_device_id() -> Result<Option<String>, String> {
  if native_shell_available() {
    if let Some(id) = call::<Option<String>>("device_id_load", &Object::new().into()).await? {
      return Ok(Some(id));
    }
  }
  Ok(local_storage()
    .and_then(|storage| storage.get_item(DEVICE_KEY).ok().flatten())
    .filter(|value| !value.trim().is_empty()))
}

pub async fn store_device_id(id: &str) -> Result<(), String> {
  if let Some(storage) = local_storage() {
    let _ = storage.set_item(DEVICE_KEY, id);
  }
  if native_shell_available() {
    let args = Object::new();
    Reflect::set(&args, &"deviceId".into(), &JsValue::from_str(id))
      .map_err(|_| "기기 키체인 요청을 만들지 못했습니다.".to_string())?;
    call::<()>("device_id_store", &args.into()).await?;
  }
  Ok(())
}

/// Re-establishes this device's anonymous session (D2: no login screen). The
/// same device id returns the same account, so only a fresh token is needed.
pub async fn reestablish_anonymous(token: leptos::prelude::RwSignal<Option<String>>) -> Result<(), String> {
  use leptos::prelude::Set;
  let device = load_device_id()
    .await?
    .ok_or_else(|| "기기 정보를 찾을 수 없어요".to_owned())?;
  let nickname = stored_nickname().ok_or_else(|| "닉네임 정보를 찾을 수 없어요".to_owned())?;
  let fresh = crate::api::anonymous_login(&device, &nickname).await?;
  store(&fresh).await?;
  advance_generation();
  token.set(Some(fresh));
  Ok(())
}

/// Starts a background re-authentication. A failure raises `failed` so the
/// screen shows a notice; it never opens a login prompt.
pub fn reestablish_in_background(
  token: leptos::prelude::RwSignal<Option<String>>,
  failed: leptos::prelude::RwSignal<bool>,
) {
  use leptos::prelude::Set;
  leptos::task::spawn_local(async move {
    if let Err(message) = reestablish_anonymous(token).await {
      leptos::logging::warn!("anonymous session re-establish failed: {message}");
      failed.set(true);
    }
  });
}

/// Local-only reset for 설정 → 처음부터 다시 하기: clears the device nickname,
/// anonymous device key, consent marker, onboarding marker and coach tips.
/// Server comments and saved issues stay untouched.
pub fn clear_local_identity() {
  let Some(storage) = local_storage() else { return };
  for key in [NICKNAME_KEY, DEVICE_KEY, CONSENT_KEY, "prism-onboarded"] {
    let _ = storage.remove_item(key);
  }
  if let Ok(length) = storage.length() {
    let mut tips = Vec::new();
    for index in 0..length {
      if let Ok(Some(key)) = storage.key(index) {
        if key.starts_with("prism-tip-") { tips.push(key); }
      }
    }
    for key in tips { let _ = storage.remove_item(&key); }
  }
}

#[cfg(test)]
mod tests {
  use super::{advance_generation, encode_base64url, generation};

  #[test]
  fn session_generation_advances_on_replacement() {
    let old = generation();
    let current = advance_generation();
    assert_ne!(old, current);
  }

  #[test]
  fn device_id_encoding_is_unpadded_base64url_of_the_api_length() {
    let id = encode_base64url(&[0_u8; 32]);
    assert_eq!(id.len(), 43);
    assert!(id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    assert_eq!(encode_base64url(&[]), "");
    assert_eq!(encode_base64url(&[0xff, 0xff, 0xff]), "____");
  }
}


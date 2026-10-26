// Tauri shell: expose only narrow session-keychain operations to the webview.
#[cfg(any(target_os = "macos", target_os = "ios"))]
use std::sync::Mutex;

#[cfg(any(target_os = "macos", target_os = "ios"))]
static SESSION_KEYCHAIN_LOCK: Mutex<()> = Mutex::new(());

#[cfg(any(target_os = "macos", target_os = "ios"))]
const SESSION_SERVICE: &str = "com.norangtongdal.prism";
#[cfg(any(target_os = "macos", target_os = "ios"))]
const SESSION_ACCOUNT: &str = "session-token";

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn session_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SESSION_SERVICE, SESSION_ACCOUNT).map_err(|_| "기기 키체인을 사용할 수 없습니다.".to_string())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[tauri::command]
fn session_token_store(token: String) -> Result<(), String> {
    if token.is_empty() || token.len() > 512 {
        return Err("세션 정보가 올바르지 않습니다.".into());
    }
    let _guard = SESSION_KEYCHAIN_LOCK
        .lock()
        .map_err(|_| "기기 키체인 상태를 확인할 수 없습니다.".to_string())?;
    session_entry()?
        .set_password(&token)
        .map_err(|_| "기기 키체인에 세션을 저장하지 못했습니다.".to_string())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[tauri::command]
fn session_token_load() -> Result<Option<String>, String> {
    let _guard = SESSION_KEYCHAIN_LOCK
        .lock()
        .map_err(|_| "기기 키체인 상태를 확인할 수 없습니다.".to_string())?;
    match session_entry()?.get_password() {
        Ok(token) => Ok(Some(token)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err("기기 키체인에서 세션을 읽지 못했습니다.".into()),
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[tauri::command]
fn session_token_delete(expected_token: String) -> Result<(), String> {
    if expected_token.is_empty() || expected_token.len() > 512 {
        return Err("세션 정보가 올바르지 않습니다.".into());
    }
    let _guard = SESSION_KEYCHAIN_LOCK
        .lock()
        .map_err(|_| "기기 키체인 상태를 확인할 수 없습니다.".to_string())?;
    let entry = session_entry()?;
    match entry.get_password() {
        Ok(stored) if stored != expected_token => Ok(()),
        Ok(_) => entry
            .delete_credential()
            .map_err(|_| "기기 키체인에서 세션을 삭제하지 못했습니다.".to_string()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("기기 키체인에서 세션을 확인하지 못했습니다.".into()),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_opener::init());
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    let builder = builder.invoke_handler(tauri::generate_handler![
        session_token_store,
        session_token_load,
        session_token_delete
    ]);
    builder
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

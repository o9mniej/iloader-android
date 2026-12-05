use futures::FutureExt;
use isideload::{
    anisette::{remote_v3::RemoteV3AnisetteProvider, AnisetteClientInfo},
    auth::apple_account::{AppleAccount, TwoFactorCallbackParams, TwoFactorCallbackResponse},
    dev::developer_session::DeveloperSession,
    sideload::{
        builder::{ExtensionsBehavior, ExtensionsBehaviorSelection, MaxCertsBehavior},
        sideloader::Sideloader,
        SideloaderBuilder,
    },
    util::callbacks::{ExtensionsBehaviorCallbackBox, MaxCertsCallbackBox},
};
use std::{sync::Mutex, time::Duration};
use rootcause::prelude::*;
use tauri::{AppHandle, Emitter, Listener, State, WebviewWindow};
use tauri_plugin_store::StoreExt;

use crate::sideloading_storage;

pub type AndroidSideloader =
    Sideloader<MaxCertsCallbackBox, ExtensionsBehaviorCallbackBox>;

pub struct SideloaderMutex(pub Mutex<Option<AndroidSideloader>>);

#[tauri::command]
pub fn logged_in_as(state: State<'_, SideloaderMutex>) -> Option<String> {
    state.0.lock().ok()?.as_ref().map(|account| account.get_email().to_string())
}

#[tauri::command]
pub fn invalidate_account(state: State<'_, SideloaderMutex>) {
    if let Ok(mut guard) = state.0.lock() {
        *guard = None;
    }
}

#[tauri::command]
pub fn keyring_available() -> bool {
    // Android Keystore integration is a separate milestone. Never claim that
    // credentials can be stored securely when that integration is absent.
    false
}

#[tauri::command]
pub fn force_disable_keyring(_force: bool) {}

#[tauri::command]
pub fn reset_anisette_state() -> Result<bool, String> {
    Ok(false)
}

#[tauri::command]
pub fn delete_account(handle: AppHandle, email: String) -> Result<(), String> {
    let store = handle.store("data.json").map_err(|e| e.to_string())?;
    let mut ids = store.get("ids").and_then(|v| v.as_array().cloned()).unwrap_or_default();
    ids.retain(|v| v.as_str() != Some(email.as_str()));
    store.set("ids", serde_json::Value::Array(ids));
    Ok(())
}

#[tauri::command]
pub async fn login_stored(_email: String, _anisette_server: String) -> Result<(), String> {
    Err("Saved Apple ID passwords are not enabled until Android Keystore support is implemented. Please sign in again.".into())
}

#[tauri::command]
pub async fn login_new(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, SideloaderMutex>,
    email: String,
    password: String,
    anisette_server: String,
    save_credentials: bool,
) -> Result<(), String> {
    if save_credentials {
        return Err("Secure saved-password storage is not available in this Android build yet. Uncheck Save credentials and try again.".into());
    }

    let email = email.trim().to_lowercase();
    if email.is_empty() || password.is_empty() {
        return Err("Apple ID and password are required.".into());
    }

    // Follow upstream iLoader's authentication sequence. Android substitutes
    // app-private filesystem storage for desktop keyring storage only.
    window.emit("login-stage", "Preparing Anisette").map_err(|e| e.to_string())?;
    let anisette_url = if !anisette_server.starts_with("http") {
        format!("https://{}", anisette_server)
    } else {
        anisette_server
    };

    let tfa_window = window.clone();
    let tfa_callback = move |params: TwoFactorCallbackParams| {
        let window = tfa_window.clone();
        async move {
            // Register before emitting so a fast frontend response is not lost.
            let (tx, rx) = std::sync::mpsc::channel::<String>();
            let listener = window.listen("2fa-recieved", move |event| {
                let code = event.payload().trim_matches('"').to_string();
                let _ = tx.send(code);
            });
            window.emit("2fa-required", params)
                .map_err(|error| std::io::Error::other(format!("Failed to emit 2FA request: {error}")))?;
            let result = rx.recv_timeout(Duration::from_secs(120));
            window.unlisten(listener);
            let code = result.context("Timed out waiting for Apple two-factor code")?;
            Ok(TwoFactorCallbackResponse::SubmitCode(code))
        }.boxed()
    };

    let storage = sideloading_storage(&app)?;
    window.emit("login-stage", "Authenticating with Apple").map_err(|e| e.to_string())?;
    let mut account = AppleAccount::builder(&email)
        .anisette_provider(
            RemoteV3AnisetteProvider::default_provider().map_err(|e| e.to_string())?
                .set_serial_number("0".to_string())
                .set_storage(storage)
                .set_client_info_override(Some(AnisetteClientInfo {
                    client_info:
                        "<MacBookPro17,1> <Mac OS X;27.2.1;26B131> <com.apple.AuthKit/1 (com.apple.akd/1.0)>"
                            .to_string(),
                    user_agent: "akd/1.0 CFNetwork/3896.200.61 Darwin/27.2.0".to_string(),
                }))
                .set_url(&anisette_url),
        )
        .login(&password, Box::new(tfa_callback))
        .await
        .map_err(|e| format!("Apple authentication failed: {e}"))?;

    window.emit("login-stage", "Creating developer session").map_err(|e| e.to_string())?;
    let dev_session = DeveloperSession::from_account(&mut account)
        .await
        .map_err(|e| format!("Apple login succeeded, but developer session creation failed: {e}"))?;

    let max_certs_callback: MaxCertsCallbackBox =
        Box::new(|_certs| Box::pin(async { Ok(None) }));

    let sideloader = SideloaderBuilder::new(dev_session, email)
        .machine_name("droidloader".into())
        .storage(sideloading_storage(&app)?)
        .extensions_behavior(ExtensionsBehaviorSelection::Fixed(ExtensionsBehavior::ReuseMain))
        .max_certs_behavior(MaxCertsBehavior::Prompt(max_certs_callback))
        .build();

    *state.0.lock().map_err(|_| "Account state lock poisoned".to_string())? = Some(sideloader);
    Ok(())
}

use crate::state::{AccountDto, AppState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

#[tauri::command]
pub async fn get_accounts(state: State<'_, AppState>) -> Result<Vec<AccountDto>, String> {
    let auth = state.auth_client.lock().await;
    let cm = state.config_mgr.lock().await;
    let active_id = cm.config.active_account_id.as_deref();

    let mut list: Vec<AccountDto> = auth
        .accounts
        .values()
        .map(|acc| AccountDto {
            id: acc.id.clone(),
            username: acc.username.clone(),
            account_type: acc.account_type.clone(),
            avatar_url: acc.avatar_url.clone(),
            last_login: acc.last_login,
            is_active: active_id == Some(&acc.id),
        })
        .collect();

    list.sort_by_key(|a| std::cmp::Reverse(a.last_login));
    Ok(list)
}

#[tauri::command]
pub async fn select_active_account(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut cm = state.config_mgr.lock().await;
    cm.config.active_account_id = Some(id);
    cm.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn add_offline_account(
    username: String,
    state: State<'_, AppState>,
) -> Result<AccountDto, String> {
    let mut auth = state.auth_client.lock().await;
    let acc = auth
        .create_offline_account(&username)
        .map_err(|e| e.to_string())?;

    let mut cm = state.config_mgr.lock().await;
    cm.config.active_account_id = Some(acc.id.clone());
    let _ = cm.save();

    Ok(AccountDto {
        id: acc.id.clone(),
        username: acc.username.clone(),
        account_type: acc.account_type.clone(),
        avatar_url: acc.avatar_url.clone(),
        last_login: acc.last_login,
        is_active: true,
    })
}

#[tauri::command]
pub async fn logout_account(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut auth = state.auth_client.lock().await;
    auth.logout(&id).map_err(|e| e.to_string())?;

    let mut cm = state.config_mgr.lock().await;
    if cm.config.active_account_id.as_deref() == Some(&id) {
        cm.config.active_account_id = None;
        let _ = cm.save();
    }
    Ok(())
}

#[tauri::command]
pub async fn start_microsoft_login(state: State<'_, AppState>) -> Result<String, String> {
    let mut auth = state.auth_client.lock().await;
    let url = auth.generate_login_url();
    let _ = open::that(&url);
    Ok(url)
}

#[tauri::command]
pub async fn complete_microsoft_login(
    code: String,
    state: State<'_, AppState>,
) -> Result<AccountDto, String> {
    let (client, client_id, verifier) = {
        let auth = state.auth_client.lock().await;
        auth.prepare_code_exchange().map_err(|e| e.to_string())?
    };

    let (acc, refresh_token) =
        dv_launcher::accounts::MicrosoftAuthClient::exchange_code_stateless(
            &client,
            &client_id,
            &code,
            &verifier,
        )
        .await
        .map_err(|e| e.to_string())?;

    let acc = {
        let mut auth = state.auth_client.lock().await;
        auth.finish_microsoft_login(acc, refresh_token.as_deref())
            .map_err(|e| e.to_string())?
    };

    let mut cm = state.config_mgr.lock().await;
    cm.config.active_account_id = Some(acc.id.clone());
    let _ = cm.save();

    Ok(AccountDto {
        id: acc.id.clone(),
        username: acc.username.clone(),
        account_type: acc.account_type.clone(),
        avatar_url: acc.avatar_url.clone(),
        last_login: acc.last_login,
        is_active: true,
    })
}

/// Opens an interactive browser window for Microsoft OAuth login and automatically captures the redirect token.
#[tauri::command]
pub async fn login_microsoft_browser(
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if let Some(existing) = app_handle.get_webview_window("ms-auth") {
        let _ = existing.close();
    }

    let url_str = {
        let mut auth = state.auth_client.lock().await;
        auth.generate_login_url()
    };

    let parsed_url: tauri::Url = url_str
        .parse()
        .map_err(|e| format!("Invalid Microsoft login URL: {}", e))?;

    let app_for_nav = app_handle.clone();
    let app_for_close = app_handle.clone();
    let handled = Arc::new(AtomicBool::new(false));
    let handled_for_close = handled.clone();

    let window = WebviewWindowBuilder::new(&app_handle, "ms-auth", WebviewUrl::External(parsed_url))
        .title("Sign in with Microsoft — Digital Vigital")
        .inner_size(520.0, 680.0)
        .center()
        .resizable(true)
        .on_navigation(move |nav_url| {
            let is_oauth_redirect = nav_url.scheme() == "https"
                && nav_url.host_str() == Some("login.live.com")
                && nav_url.path() == "/oauth20_desktop.srf";

            if is_oauth_redirect {
                let mut auth_code: Option<String> = None;
                let mut auth_error: Option<String> = None;
                let mut auth_error_desc: Option<String> = None;

                for (k, v) in nav_url.query_pairs() {
                    if k == "code" && !v.is_empty() {
                        auth_code = Some(v.into_owned());
                    } else if k == "error_description" && !v.trim().is_empty() {
                        auth_error_desc = Some(v.into_owned());
                    } else if k == "error" && !v.trim().is_empty() {
                        auth_error = Some(v.into_owned());
                    }
                }

                let final_error = auth_error_desc.or(auth_error);

                if let Some(code) = auth_code {
                    if !handled.swap(true, Ordering::SeqCst) {
                        let app_bg = app_for_nav.clone();
                        tauri::async_runtime::spawn(async move {
                            if let Some(win) = app_bg.get_webview_window("ms-auth") {
                                let _ = win.close();
                            }
                            let _ = app_bg.emit(
                                "ms-login-status",
                                "Exchanging Microsoft & Xbox Live tokens...",
                            );

                            let state_ref = app_bg.state::<AppState>();
                            let prep_res = {
                                let auth = state_ref.auth_client.lock().await;
                                auth.prepare_code_exchange().map_err(|e| e.to_string())
                            };
                            let res = match prep_res {
                                Ok((client, client_id, verifier)) => {
                                    match dv_launcher::accounts::MicrosoftAuthClient::exchange_code_stateless(
                                        &client,
                                        &client_id,
                                        &code,
                                        &verifier,
                                    )
                                    .await
                                    {
                                        Ok((acc, refresh_token)) => {
                                            let mut auth = state_ref.auth_client.lock().await;
                                            auth.finish_microsoft_login(acc, refresh_token.as_deref())
                                                .map_err(|e| e.to_string())
                                        }
                                        Err(e) => Err(e.to_string()),
                                    }
                                }
                                Err(e) => Err(e),
                            };

                            match res {
                                Ok(acc) => {
                                    {
                                        let mut cm = state_ref.config_mgr.lock().await;
                                        cm.config.active_account_id = Some(acc.id.clone());
                                        let _ = cm.save();
                                    }
                                    let dto = AccountDto {
                                        id: acc.id,
                                        username: acc.username,
                                        account_type: acc.account_type,
                                        avatar_url: acc.avatar_url,
                                        last_login: acc.last_login,
                                        is_active: true,
                                    };
                                    let _ = app_bg.emit("ms-login-success", dto);
                                }
                                Err(e) => {
                                    let _ = app_bg.emit("ms-login-error", e.to_string());
                                }
                            }
                        });
                    }
                    return false;
                }

                if let Some(err) = final_error {
                    if !handled.swap(true, Ordering::SeqCst) {
                        let app_bg = app_for_nav.clone();
                        tauri::async_runtime::spawn(async move {
                            if let Some(win) = app_bg.get_webview_window("ms-auth") {
                                let _ = win.close();
                            }
                            let _ = app_bg.emit("ms-login-error", err);
                        });
                    }
                    return false;
                }
            }
            true
        })
        .build()
        .map_err(|e| format!("Failed to open Microsoft login window: {}", e))?;

    window.on_window_event(move |event| {
        if let tauri::WindowEvent::Destroyed = event {
            if !handled_for_close.swap(true, Ordering::SeqCst) {
                let _ = app_for_close.emit("ms-login-cancelled", ());
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub async fn cancel_microsoft_login(app_handle: AppHandle) -> Result<(), String> {
    if let Some(win) = app_handle.get_webview_window("ms-auth") {
        let _ = win.close();
    }
    Ok(())
}

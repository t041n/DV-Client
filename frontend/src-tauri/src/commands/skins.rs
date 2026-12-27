use crate::state::PlayerSkinPayload;

#[tauri::command]
pub async fn pick_skin_file() -> Result<Option<String>, String> {
    let file = tokio::task::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Select Minecraft Skin PNG (64x64)")
            .add_filter("Skin PNG", &["png"])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(file.map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
pub async fn pick_cape_file() -> Result<Option<String>, String> {
    let file = tokio::task::spawn_blocking(|| {
        rfd::FileDialog::new()
            .set_title("Select Minecraft Cape PNG (64x32)")
            .add_filter("Cape PNG", &["png"])
            .pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(file.map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
pub async fn get_player_skin(
    username: Option<String>,
    uuid: Option<String>,
) -> Result<PlayerSkinPayload, String> {
    tokio::task::spawn_blocking(move || {
        let skin_path =
            dv_launcher::skins::get_active_skin_path(username.as_deref(), uuid.as_deref());
        let skin_bytes =
            std::fs::read(&skin_path).map_err(|e| format!("Failed to read skin file: {}", e))?;
        let skin_data_url = format!(
            "data:image/png;base64,{}",
            dv_launcher::skins::fast_base64_encode(&skin_bytes)
        );

        let cape_data_url = if let Some(cape_path) =
            dv_launcher::skins::get_active_cape_path(username.as_deref(), uuid.as_deref())
        {
            std::fs::read(&cape_path).ok().map(|cape_bytes| {
                format!(
                    "data:image/png;base64,{}",
                    dv_launcher::skins::fast_base64_encode(&cape_bytes)
                )
            })
        } else {
            None
        };

        Ok(PlayerSkinPayload {
            skin_data_url,
            cape_data_url,
        })
    })
    .await
    .map_err(|e| format!("Skin read task failed: {}", e))?
}

#[tauri::command]
pub async fn reset_skin(
    username: String,
    uuid: Option<String>,
    state: tauri::State<'_, crate::state::AppState>,
) -> Result<PlayerSkinPayload, String> {
    dv_launcher::skins::reset_player_skin(&username, uuid.as_deref());
    let instances_dir = {
        let cm = state.config_mgr.lock().await;
        cm.config.instances_dir()
    };
    dv_launcher::skins::sync_universal_skin_to_instances(&instances_dir, &username, uuid.as_deref());
    get_player_skin(Some(username), uuid).await
}

#[tauri::command]
pub async fn reset_cape(
    username: String,
    uuid: Option<String>,
    state: tauri::State<'_, crate::state::AppState>,
) -> Result<PlayerSkinPayload, String> {
    dv_launcher::skins::reset_player_cape(&username, uuid.as_deref());
    let instances_dir = {
        let cm = state.config_mgr.lock().await;
        cm.config.instances_dir()
    };
    dv_launcher::skins::sync_universal_skin_to_instances(&instances_dir, &username, uuid.as_deref());
    get_player_skin(Some(username), uuid).await
}

#[tauri::command]
pub async fn apply_skin(
    username: String,
    uuid: Option<String>,
    file_path: String,
    state: tauri::State<'_, crate::state::AppState>,
) -> Result<PlayerSkinPayload, String> {
    dv_launcher::skins::save_custom_skin(&username, uuid.as_deref(), &file_path).map_err(|e| e.to_string())?;
    let instances_dir = {
        let cm = state.config_mgr.lock().await;
        cm.config.instances_dir()
    };
    dv_launcher::skins::sync_universal_skin_to_instances(&instances_dir, &username, uuid.as_deref());
    get_player_skin(Some(username), uuid).await
}

#[tauri::command]
pub async fn apply_cape(
    username: String,
    uuid: Option<String>,
    file_path: String,
    state: tauri::State<'_, crate::state::AppState>,
) -> Result<PlayerSkinPayload, String> {
    dv_launcher::skins::save_custom_cape(&username, uuid.as_deref(), &file_path).map_err(|e| e.to_string())?;
    let instances_dir = {
        let cm = state.config_mgr.lock().await;
        cm.config.instances_dir()
    };
    dv_launcher::skins::sync_universal_skin_to_instances(&instances_dir, &username, uuid.as_deref());
    get_player_skin(Some(username), uuid).await
}

#[tauri::command]
pub async fn force_sync_skin_to_instances(
    username: String,
    uuid: Option<String>,
    state: tauri::State<'_, crate::state::AppState>,
) -> Result<String, String> {
    let instances_dir = {
        let cm = state.config_mgr.lock().await;
        cm.config.instances_dir()
    };
    dv_launcher::skins::sync_universal_skin_to_instances(&instances_dir, &username, uuid.as_deref());
    Ok("Universal skin synchronized to all instances & options.txt!".to_string())
}

#[tauri::command]
pub async fn apply_skin_base64(
    username: String,
    uuid: Option<String>,
    base64_data: String,
    state: tauri::State<'_, crate::state::AppState>,
) -> Result<PlayerSkinPayload, String> {
    let u_clone = username.clone();
    let uuid_clone = uuid.clone();
    tokio::task::spawn_blocking(move || {
        let clean_b64 = if let Some(idx) = base64_data.find(',') {
            &base64_data[idx + 1..]
        } else {
            &base64_data
        };

        let bytes = dv_launcher::skins::decode_base64(clean_b64)?;
        let temp_path = std::env::temp_dir().join(format!("dv_skin_{}.png", u_clone));
        std::fs::write(&temp_path, &bytes).map_err(|e| e.to_string())?;
        let res = dv_launcher::skins::save_custom_skin(&u_clone, uuid_clone.as_deref(), &temp_path);
        let _ = std::fs::remove_file(&temp_path);
        res.map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Skin write task failed: {}", e))??;

    let instances_dir = {
        let cm = state.config_mgr.lock().await;
        cm.config.instances_dir()
    };
    dv_launcher::skins::sync_universal_skin_to_instances(&instances_dir, &username, uuid.as_deref());

    get_player_skin(Some(username), uuid).await
}

#[tauri::command]
pub async fn apply_cape_base64(
    username: String,
    uuid: Option<String>,
    base64_data: String,
    state: tauri::State<'_, crate::state::AppState>,
) -> Result<PlayerSkinPayload, String> {
    let u_clone = username.clone();
    let uuid_clone = uuid.clone();
    tokio::task::spawn_blocking(move || {
        let clean_b64 = if let Some(idx) = base64_data.find(',') {
            &base64_data[idx + 1..]
        } else {
            &base64_data
        };

        let bytes = dv_launcher::skins::decode_base64(clean_b64)?;
        let temp_path = std::env::temp_dir().join(format!("dv_cape_{}.png", u_clone));
        std::fs::write(&temp_path, &bytes).map_err(|e| e.to_string())?;
        let res = dv_launcher::skins::save_custom_cape(&u_clone, uuid_clone.as_deref(), &temp_path);
        let _ = std::fs::remove_file(&temp_path);
        res.map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("Cape write task failed: {}", e))??;

    let instances_dir = {
        let cm = state.config_mgr.lock().await;
        cm.config.instances_dir()
    };
    dv_launcher::skins::sync_universal_skin_to_instances(&instances_dir, &username, uuid.as_deref());

    get_player_skin(Some(username), uuid).await
}

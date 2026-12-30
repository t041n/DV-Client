use crate::state::AppState;
use dv_launcher::gpu_detector::GpuDetector;
use dv_launcher::instances::sync_instance_mods;
use dv_launcher::java_detector::JavaDetector;
use dv_launcher::java_installer::JavaInstaller;
use dv_launcher::loaders::{ModLoaderClient, ModLoaderLaunchInfo};
use dv_launcher::minecraft::{
    DownloadProgress, InstallationPipeline, LaunchArgumentBuilder, LaunchContext,
};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager, State};
use tracing::info;

#[tauri::command]
pub async fn launch_game(
    instance_id: Option<String>,
    direct_connect_server: Option<String>,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if state.supervisor.is_active() {
        return Err("A Minecraft game instance is already running.".to_string());
    }

    if state
        .is_launching
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err("Launch process is already underway.".to_string());
    }

    let config_clone = {
        let cm = state.config_mgr.lock().await;
        cm.config.clone()
    };

    let target_id = instance_id.or_else(|| config_clone.active_instance_id.clone());
    let inst = {
        let mgr = state.instance_mgr.lock().await;
        match target_id {
            Some(ref id) => mgr.instances.get(id).cloned(),
            None => None,
        }
    };

    let inst = match inst {
        Some(i) => i,
        None => {
            state.is_launching.store(false, Ordering::SeqCst);
            return Err(
                "No profile selected. Please select or create an instance first.".to_string(),
            );
        }
    };

    let account = {
        let auth = state.auth_client.lock().await;
        auth.get_active_account(config_clone.active_account_id.as_deref())
            .or_else(|| auth.accounts.values().next().cloned())
    };

    let account = match account {
        Some(a) => a,
        None => {
            state.is_launching.store(false, Ordering::SeqCst);
            return Err(
                "No player account selected. Please choose a username (online or offline) before playing."
                    .to_string(),
            );
        }
    };

    let req_ver = JavaDetector::required_java_major_version(&inst.minecraft_version);
    let runtimes_dir = config_clone.runtimes_dir();
    let custom_path = inst
        .custom_java_path
        .clone()
        .or_else(|| config_clone.default_java_path.clone());

    let req_name = match req_ver {
        8 => "Java 8",
        16 | 17 => "Java 17",
        _ => "Java 21",
    };

    // Fast-path Java resolution: check custom path -> managed runtimes_dir -> full system scan
    let mc_ver_for_java = inst.minecraft_version.clone();
    let runtimes_dir_for_java = runtimes_dir.clone();
    let fast_java_res = tokio::task::spawn_blocking(move || {
        if let Some(ref p) = custom_path {
            if p.exists() {
                if let Some(info) = JavaDetector::inspect_executable(p) {
                    if info.major_version >= req_ver {
                        return Some(p.clone());
                    }
                }
            }
        }

        // Check launcher-managed runtimes directory first (avoids full system scan)
        let managed = JavaDetector::scan_extra_roots_only(std::slice::from_ref(&runtimes_dir_for_java));
        if let Some(j) = JavaDetector::find_best_java(&managed, &mc_ver_for_java) {
            return Some(j.path.clone());
        }

        // Fallback: full system scan
        let system_javas = JavaDetector::scan_system_with_extra(&[runtimes_dir_for_java]);
        JavaDetector::find_best_java(&system_javas, &mc_ver_for_java).map(|j| j.path.clone())
    })
    .await
    .map_err(|e| {
        state.is_launching.store(false, Ordering::SeqCst);
        format!("Java detection task failed: {}", e)
    })?;

    let java_path = if let Some(p) = fast_java_res {
        p
    } else {
        // Automatic Seamless Java Installation: If missing, auto-download & configure runtime
        let handle = app_handle.clone();
        let _ = handle.emit(
            "launch-status",
            &format!(
                "Auto-installing {} for Minecraft {}...",
                req_name, inst.minecraft_version
            ),
        );
        let progress_handle = app_handle.clone();
        let installed = JavaInstaller::install_java_version(req_ver, &runtimes_dir, move |pct, status| {
            let _ = progress_handle.emit(
                "download-progress",
                serde_json::json!({
                    "current": (pct * 100.0) as u32,
                    "total": 100,
                    "percent": (pct * 100.0).clamp(0.0, 100.0),
                    "status": format!("[{}] {}", req_name, status),
                }),
            );
        })
        .await
        .map_err(|e| {
            state.is_launching.store(false, Ordering::SeqCst);
            format!(
                "Failed to auto-install {} for Minecraft {}: {}",
                req_name, inst.minecraft_version, e
            )
        })?;

        let _ = app_handle.emit(
            "launch-status",
            &format!("{} ready. Preparing game...", req_name),
        );
        installed
    };

    // Final verification of Java executable (hits in-memory cache immediately)
    let java_check_path = java_path.clone();
    if let Ok(Some(inspected)) =
        tokio::task::spawn_blocking(move || JavaDetector::inspect_executable(&java_check_path))
            .await
    {
        if inspected.major_version < req_ver {
            state.is_launching.store(false, Ordering::SeqCst);
            return Err(format!(
                "Incompatible Java version: Selected runtime '{}' is Java {}, but Minecraft {} strictly requires Java {} (or newer).",
                java_path.display(),
                inspected.major_version,
                inst.minecraft_version,
                req_ver
            ));
        }
    }

    let inst_dir = inst.instance_dir(config_clone.instances_dir());
    let game_dir = inst.game_dir(config_clone.instances_dir());
    let _ = std::fs::create_dir_all(&game_dir);

    let handle_for_prog = app_handle.clone();
    let _ = handle_for_prog.emit("launch-status", "Preparing game files, mods, and assets...");

    // On Windows, prefer javaw.exe (GUI subsystem) over java.exe (Console subsystem)
    let java_executable = if cfg!(target_os = "windows") {
        if let Some(parent) = java_path.parent() {
            let javaw = parent.join("javaw.exe");
            if javaw.exists() {
                javaw
            } else {
                java_path
            }
        } else {
            java_path
        }
    } else {
        java_path
    };

    let gpu_id = config_clone
        .selected_gpu
        .clone()
        .unwrap_or_else(|| "auto".to_string());

    // Run independent launch tasks concurrently:
    // 1. Mod defaults + mod sync + in-game skin pack
    // 2. Game version asset verification/download & native extraction
    // 3. Mod loader resolution & library downloads
    // 4. Auth token validation/refresh
    // 5. Windows DirectX GPU preference registration
    let mods_fut = {
        let inst_dir_c = inst_dir.clone();
        let game_dir_c = game_dir.clone();
        let mc_ver = inst.minecraft_version.clone();
        let is_fabric = inst.mod_loader.to_lowercase().contains("fabric");
        let uname = account.username.clone();
        let uid = account.id.clone();
        async move {
            if is_fabric {
                dv_launcher::instances::ensure_fabric_defaults(&inst_dir_c, &game_dir_c, &mc_ver)
                    .await;
            }
            let _ = tokio::task::spawn_blocking(move || {
                sync_instance_mods(&inst_dir_c, &game_dir_c);
                let _ = dv_launcher::skins::ensure_in_game_skin_pack(
                    &game_dir_c,
                    &uname,
                    Some(&uid),
                    Some(&mc_ver),
                );
            })
            .await;
        }
    };

    let pipeline = InstallationPipeline::new(&config_clone);
    let pipeline_fut = pipeline.install_version(
        &inst.minecraft_version,
        &inst_dir,
        &config_clone,
        Some(move |prog: DownloadProgress| {
            let _ = handle_for_prog.emit(
                "download-progress",
                serde_json::json!({
                    "current": prog.completed_items,
                    "total": prog.total_items,
                    "percent": prog.percent,
                    "status": prog.current_item,
                    "bytes_downloaded": prog.bytes_downloaded,
                    "total_bytes": prog.total_bytes,
                }),
            );
        }),
        Some(|status: &str| {
            info!("[Tauri Pipeline] {}", status);
        }),
    );

    let loader_client = ModLoaderClient::new();
    let shared_libs = config_clone.shared_libraries_dir();
    let loader_fut = loader_client.resolve_and_download_loader(
        &inst.mod_loader,
        &inst.minecraft_version,
        inst.loader_version.as_deref(),
        &shared_libs,
    );

    let auth_fut = async {
        let mut a = state.auth_client.lock().await;
        match a.get_or_refresh_token(&account.id).await {
            Ok(tok) => Ok(tok),
            Err(e) => {
                if account.account_type == "microsoft" {
                    Err(format!(
                        "Microsoft session expired or could not be refreshed ({}). Please sign in again in the Accounts menu.",
                        e
                    ))
                } else {
                    Ok(account
                        .access_token
                        .clone()
                        .unwrap_or_else(|| "0".to_string()))
                }
            }
        }
    };

    let gpu_fut = {
        let java_exe_c = java_executable.clone();
        let gpu_id_c = gpu_id.clone();
        tokio::task::spawn_blocking(move || {
            GpuDetector::configure_windows_gpu_preference(&java_exe_c, &gpu_id_c);
        })
    };

    let (_, pkg_res, loader_res, access_token_res, _) =
        tokio::join!(mods_fut, pipeline_fut, loader_fut, auth_fut, gpu_fut);

    let access_token = match access_token_res {
        Ok(tok) => tok,
        Err(e) => {
            state.is_launching.store(false, Ordering::SeqCst);
            let _ = app_handle.emit("launch-status", &e);
            return Err(e);
        }
    };

    let version_pkg = match pkg_res {
        Ok(pkg) => pkg,
        Err(e) => {
            state.is_launching.store(false, Ordering::SeqCst);
            let _ = app_handle.emit("launch-status", format!("Installation error: {}", e));
            return Err(format!("Download failed: {}", e));
        }
    };

    let loader_info = loader_res.unwrap_or_else(|_| ModLoaderLaunchInfo::default());

    let mut combined_jvm_args = inst.custom_jvm_args.clone();
    if !config_clone.custom_jvm_args.trim().is_empty() {
        for arg in config_clone.custom_jvm_args.split_whitespace() {
            combined_jvm_args.push(arg.to_string());
        }
    }
    combined_jvm_args.extend(loader_info.extra_jvm_args);

    let client_jar = config_clone
        .shared_versions_dir()
        .join(&inst.minecraft_version)
        .join(format!("{}.jar", inst.minecraft_version));

    let launch_ctx = LaunchContext {
        version_package: version_pkg,
        instance_dir: inst_dir.clone(),
        game_dir: game_dir.clone(),
        assets_dir: config_clone.shared_assets_dir(),
        libraries_dir: config_clone.shared_libraries_dir(),
        client_jar_path: client_jar,
        java_executable,
        player_name: account.username.clone(),
        player_uuid: account.id.clone(),
        access_token,
        user_type: if account.account_type == "microsoft" {
            "msa".to_string()
        } else {
            "offline".to_string()
        },
        xuid: "".to_string(),
        min_memory_mb: {
            let max_r = if config_clone.default_max_memory_mb > 0 {
                config_clone.default_max_memory_mb
            } else if inst.max_memory_mb > 0 {
                inst.max_memory_mb
            } else {
                4096
            };
            std::cmp::min(
                if config_clone.default_min_memory_mb > 0 {
                    config_clone.default_min_memory_mb
                } else {
                    1024
                },
                max_r.saturating_div(2).max(1024),
            )
        },
        max_memory_mb: if config_clone.default_max_memory_mb > 0 {
            config_clone.default_max_memory_mb
        } else if inst.max_memory_mb > 0 {
            inst.max_memory_mb
        } else {
            4096
        },
        window_width: inst.window_width,
        window_height: inst.window_height,
        custom_jvm_args: Some(combined_jvm_args),
        performance_preset: Some(config_clone.performance_preset.clone()),
        mod_loader: inst.mod_loader.clone(),
        extra_classpath: loader_info.extra_libraries,
        main_class_override: loader_info.main_class,
        extra_game_args: {
            let mut args = loader_info.extra_game_args;
            if let Some(ref server_addr) = direct_connect_server.filter(|s| !s.trim().is_empty()) {
                let trimmed = server_addr.trim();
                let (host, port) = if let Some((h, p)) = trimmed.split_once(':') {
                    (h, p.parse::<u16>().unwrap_or(25565))
                } else {
                    (trimmed, 25565)
                };
                args.push("--server".to_string());
                args.push(host.to_string());
                if port != 25565 {
                    args.push("--port".to_string());
                    args.push(port.to_string());
                }
            }
            args
        },
    };

    let command_args = LaunchArgumentBuilder::build_command_args(&launch_ctx);
    let gpu_env = GpuDetector::get_env_vars_for_gpu(&gpu_id);

    let _ = app_handle.emit("launch-status", "Launching Minecraft JVM...");

    if config_clone.privacy.enable_discord_rpc {
        state.discord_rpc.set_playing_with_options(
            &inst.minecraft_version,
            config_clone.privacy.discord_show_version,
            config_clone.privacy.discord_show_elapsed_time,
            None,
            Some(&inst.mod_loader),
        );
    }

    let sup = state.supervisor.clone();
    let app_handle_bg = app_handle.clone();
    let bg_game_dir = game_dir.clone();
    let on_launch = config_clone.on_launch_action.clone();
    let is_launching = state.is_launching.clone();

    // Spawn supervisor execution in background task
    tokio::spawn(async move {
        let launch_res = sup.launch_with_env(command_args, bg_game_dir, gpu_env).await;
        is_launching.store(false, Ordering::SeqCst);

        match launch_res {
            Ok(0) => {
                let _ = app_handle_bg.emit("game-state-change", "finished");
                let _ = app_handle_bg.emit("launch-status", "Game process exited normally.");
            }
            Ok(code) => {
                let analysis = sup.get_last_crash_analysis().await;
                let is_real_crash = analysis.as_ref().map(|a| a.is_fatal).unwrap_or(false);

                if is_real_crash {
                    let _ = app_handle_bg.emit("game-state-change", "crashed");
                    if let Some(ref a) = analysis {
                        let _ = app_handle_bg.emit("game-crashed", serde_json::to_value(a).unwrap_or_default());
                        let _ = app_handle_bg.emit("launch-status", format!("Crash: {}", a.headline));
                    } else {
                        let _ = app_handle_bg.emit("launch-status", format!("Process crashed with code {}", code));
                    }
                } else {
                    let _ = app_handle_bg.emit("game-state-change", "finished");
                    if let Some(ref a) = analysis {
                        let _ = app_handle_bg.emit("game-hint", serde_json::to_value(a).unwrap_or_default());
                    }
                    let _ = app_handle_bg.emit("launch-status", "Session finished.");
                }

                // If window was hidden on launch, restore it
                if on_launch == "hide" {
                    if let Some(win) = app_handle_bg.get_webview_window("main") {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                }
            }
            Err(e) => {
                let _ = app_handle_bg.emit("game-state-change", "crashed");
                let _ = app_handle_bg.emit("launch-status", format!("Launch failed: {}", e));
            }
        }
    });

    // Startup health check: wait briefly to detect immediate early crashes
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;

    // Check if the process crashed immediately during startup
    if !state.supervisor.is_active() {
        state.is_launching.store(false, Ordering::SeqCst);
        if let Some(analysis) = state.supervisor.get_last_crash_analysis().await {
            if analysis.is_fatal {
                let _ = app_handle.emit("game-state-change", "crashed");
                let _ = app_handle.emit("game-crashed", serde_json::to_value(&analysis).unwrap_or_default());
                return Err(format!(
                    "[{}]: {}. Suggested Fix: {}",
                    analysis.category, analysis.headline, analysis.recommended_action
                ));
            } else {
                let _ = app_handle.emit("game-state-change", "finished");
                return Ok(());
            }
        } else {
            let _ = app_handle.emit("game-state-change", "finished");
            return Ok(());
        }
    }

    state.is_launching.store(false, Ordering::SeqCst);
    let _ = app_handle.emit("launch-status", "Minecraft is currently running");
    let _ = app_handle.emit("game-state-change", "running");

    if config_clone.privacy.enable_discord_rpc {
        let child_pid = state.supervisor.get_child_pid();
        state.discord_rpc.set_playing_with_options(
            &inst.minecraft_version,
            config_clone.privacy.discord_show_version,
            config_clone.privacy.discord_show_elapsed_time,
            child_pid,
            Some(&inst.mod_loader),
        );

        // Spawn live in-game presence polling task for dv_presence.json
        let rpc = state.discord_rpc.clone();
        let sup = state.supervisor.clone();
        let presence_file = game_dir.join("dv_presence.json");
        let show_elapsed = config_clone.privacy.discord_show_elapsed_time;

        tokio::spawn(async move {
            let mut last_modified = None;
            while sup.is_active() {
                tokio::time::sleep(tokio::time::Duration::from_millis(1500)).await;
                if let Ok(meta) = std::fs::metadata(&presence_file) {
                    if let Ok(mtime) = meta.modified() {
                        if last_modified != Some(mtime) {
                            last_modified = Some(mtime);
                            if let Ok(content) = std::fs::read_to_string(&presence_file) {
                                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                                    let state_str = val.get("state").and_then(|s| s.as_str()).unwrap_or("Playing Minecraft");
                                    let details_str = val.get("details").and_then(|s| s.as_str()).unwrap_or("DV Turbo Client");
                                    let sub_state = val.get("sub_state").and_then(|s| s.as_str()).unwrap_or("");

                                    let final_state = if !sub_state.is_empty() {
                                        format!("{} • {}", state_str, sub_state)
                                    } else {
                                        state_str.to_string()
                                    };

                                    rpc.set_custom_activity(
                                        final_state,
                                        details_str,
                                        show_elapsed,
                                        sup.get_child_pid(),
                                    );
                                }
                            }
                        }
                    }
                }
            }
            // Cleanup on game exit
            let _ = std::fs::remove_file(&presence_file);
        });
    }

    // Update last_played on instance
    {
        let mgr = state.instance_mgr.lock().await;
        if let Some(mut inst_mut) = mgr.instances.get(&inst.id).cloned() {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            inst_mut.last_played = Some(now);
            let _ = mgr.save_instance(&inst_mut);
        }
    }

    // Window on-launch action
    if config_clone.on_launch_action == "hide" {
        if let Some(win) = app_handle.get_webview_window("main") {
            let _ = win.hide();
        }
    } else if config_clone.on_launch_action == "close" {
        app_handle.exit(0);
    }

    Ok(())
}

#[tauri::command]
pub async fn stop_game(state: State<'_, AppState>) -> Result<(), String> {
    state.supervisor.terminate().await;
    Ok(())
}

#[tauri::command]
pub async fn update_launcher_activity(
    tab: String,
    details: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let cfg = state.config_mgr.lock().await;
    if !cfg.config.privacy.enable_discord_rpc {
        return Ok(());
    }
    if !state.supervisor.is_active() {
        state.discord_rpc.set_in_launcher_view(&tab, details.as_deref());
    }
    Ok(())
}

#[tauri::command]
pub async fn get_last_crash_analysis(
    state: State<'_, AppState>,
) -> Result<Option<dv_launcher::minecraft::CrashAnalysis>, String> {
    Ok(state.supervisor.get_last_crash_analysis().await)
}

#[tauri::command]
pub async fn get_game_status(state: State<'_, AppState>) -> Result<String, String> {
    if state.supervisor.is_active() {
        Ok("running".to_string())
    } else if state.is_launching.load(Ordering::SeqCst) {
        Ok("launching".to_string())
    } else {
        Ok("idle".to_string())
    }
}

#[tauri::command]
pub async fn get_latest_logs(
    instance_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let (inst, cfg) = {
        let mgr = state.instance_mgr.lock().await;
        let cm = state.config_mgr.lock().await;
        let target_id = instance_id.or_else(|| cm.config.active_instance_id.clone());
        let target = match target_id {
            Some(ref id) => mgr.instances.get(id).cloned(),
            None => None,
        };
        (target, cm.config.clone())
    };

    if let Some(inst) = inst {
        let log_file = inst
            .game_dir(cfg.instances_dir())
            .join("logs")
            .join("latest.log");
        if log_file.exists() {
            if let Ok(metadata) = std::fs::metadata(&log_file) {
                let file_len = metadata.len();
                const MAX_LOG_BYTES: u64 = 1024 * 1024; // 1 MB cap to prevent IPC buffer blowout
                if file_len > MAX_LOG_BYTES {
                    use std::io::{Read, Seek, SeekFrom};
                    if let Ok(mut f) = std::fs::File::open(&log_file) {
                        if f.seek(SeekFrom::End(-(MAX_LOG_BYTES as i64))).is_ok() {
                            let mut buffer = Vec::with_capacity(MAX_LOG_BYTES as usize);
                            if f.read_to_end(&mut buffer).is_ok() {
                                let text = String::from_utf8_lossy(&buffer);
                                let clean_text = match text.find('\n') {
                                    Some(pos) => &text[pos + 1..],
                                    None => &text,
                                };
                                return Ok(clean_text.to_string());
                            }
                        }
                    }
                }
            }
            if let Ok(content) = std::fs::read_to_string(&log_file) {
                return Ok(content);
            }
        }
    }
    Ok(String::new())
}

#[tauri::command]
pub async fn open_logs_folder(
    instance_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let (inst, cfg) = {
        let mgr = state.instance_mgr.lock().await;
        let cm = state.config_mgr.lock().await;
        let target_id = instance_id.or_else(|| cm.config.active_instance_id.clone());
        let target = match target_id {
            Some(ref id) => mgr.instances.get(id).cloned(),
            None => None,
        };
        (target, cm.config.clone())
    };

    let logs_dir = if let Some(inst) = inst {
        inst.game_dir(cfg.instances_dir()).join("logs")
    } else {
        cfg.base_path().join("logs")
    };

    let _ = std::fs::create_dir_all(&logs_dir);
    open::that(&logs_dir).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn export_logs(content: String) -> Result<Option<String>, String> {
    let file = tokio::task::spawn_blocking(move || {
        let now = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
        let default_name = format!("minecraft_log_{}.log", now);
        rfd::FileDialog::new()
            .set_title("Export Minecraft Log")
            .set_file_name(&default_name)
            .add_filter("Log Files (*.log, *.txt)", &["log", "txt"])
            .save_file()
            .map(|p| {
                let _ = std::fs::write(&p, content);
                p.to_string_lossy().to_string()
            })
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(file)
}

pub const DISCORD_CRASH_WEBHOOK_URL: &str =
    "https://discord.com/api/webhooks/1563426682088722504/G5FHous4s_1Hfvge2Wjf9zaqSbHvdqxm73H0BZBfRowmPbh-qBQn_WlZ1HXTCjNd0eaY";

#[tauri::command]
pub async fn report_crash(
    logs: String,
    crash_snippet: Option<String>,
    instance_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    // 1. Resolve Account Info
    let (username, account_type) = {
        let auth = state.auth_client.lock().await;
        let cm = state.config_mgr.lock().await;
        let active_id = cm.config.active_account_id.as_deref();
        if let Some(acc) = active_id.and_then(|id| auth.accounts.get(id)) {
            (acc.username.clone(), acc.account_type.clone())
        } else if let Some(first) = auth.accounts.values().next() {
            (first.username.clone(), first.account_type.clone())
        } else {
            ("Offline Player".to_string(), "offline".to_string())
        }
    };

    // 2. Resolve Instance & Profile Info
    let (inst_name, mc_ver, mod_loader, ram_str, java_str, disk_logs) = {
        let mgr = state.instance_mgr.lock().await;
        let cm = state.config_mgr.lock().await;
        let target_id = instance_id.or_else(|| cm.config.active_instance_id.clone());
        let target = match target_id {
            Some(ref id) => mgr.instances.get(id).cloned(),
            None => None,
        };

        if let Some(inst) = target {
            let loader_str = if let Some(ver) = &inst.loader_version {
                format!("{} {}", inst.mod_loader, ver)
            } else {
                inst.mod_loader.clone()
            };
            let ram = format!("{} MB - {} MB", inst.min_memory_mb, inst.max_memory_mb);
            let java = inst
                .custom_java_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "Default Managed Java".to_string());

            let mut disk_content = String::new();
            let log_file = inst
                .game_dir(cm.config.instances_dir())
                .join("logs")
                .join("latest.log");
            if log_file.exists() {
                if let Ok(c) = std::fs::read_to_string(&log_file) {
                    disk_content = c;
                }
            }

            (
                inst.name.clone(),
                inst.minecraft_version.clone(),
                loader_str,
                ram,
                java,
                disk_content,
            )
        } else {
            (
                "Default Profile".to_string(),
                "Unknown".to_string(),
                "vanilla".to_string(),
                "2048 MB - 4096 MB".to_string(),
                "Default Java".to_string(),
                String::new(),
            )
        }
    };

    // 3. Resolve GPU Info
    let gpu_name = {
        let cm = state.config_mgr.lock().await;
        let gpus = GpuDetector::detect_gpus();
        if let Some(sel) = cm.config.selected_gpu.as_deref() {
            gpus.iter()
                .find(|g| g.id == sel)
                .map(|g| g.name.clone())
                .unwrap_or_else(|| sel.to_string())
        } else {
            gpus.iter()
                .find(|g| g.is_discrete)
                .or_else(|| gpus.first())
                .map(|g| g.name.clone())
                .unwrap_or_else(|| "Standard GPU".to_string())
        }
    };

    // 4. Resolve Logs & Snippet
    let full_logs = if !logs.trim().is_empty() {
        logs
    } else if !disk_logs.trim().is_empty() {
        disk_logs
    } else {
        "No live or disk logs available at report time.".to_string()
    };

    let snippet_text = if let Some(snip) = crash_snippet.filter(|s| !s.trim().is_empty()) {
        snip
    } else {
        let lines: Vec<&str> = full_logs.lines().collect();
        let error_lines: Vec<&str> = lines
            .iter()
            .copied()
            .filter(|l| {
                l.contains("ERROR")
                    || l.contains("FATAL")
                    || l.contains("Exception")
                    || l.contains("CrashReport")
                    || l.contains("at ")
            })
            .take(30)
            .collect();

        if !error_lines.is_empty() {
            error_lines.join("\n")
        } else {
            lines
                .iter()
                .rev()
                .take(25)
                .rev()
                .copied()
                .collect::<Vec<_>>()
                .join("\n")
        }
    };

    let truncated_snippet = if snippet_text.len() > 1800 {
        format!(
            "{}...\n[Truncated - see attached crash.log for full output]",
            &snippet_text[..1800]
        )
    } else if snippet_text.trim().is_empty() {
        "No crash stack trace snippet available.".to_string()
    } else {
        snippet_text
    };

    // 5. Build Discord Embed
    let os_info = format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH);
    let launcher_ver = format!("Digital Vigital v{}", dv_launcher::branding::APP_VERSION);
    let now_iso = chrono::Utc::now().to_rfc3339();

    let embed = serde_json::json!({
        "title": "🚨 Minecraft Crash & Diagnostics Report",
        "description": format!("```text\n{}\n```", truncated_snippet),
        "color": 14753096, // 0xE11D48 (Rose 600)
        "fields": [
            {
                "name": "👤 Player / User",
                "value": format!("**{}** (`{}`)", username, account_type),
                "inline": true
            },
            {
                "name": "💻 Operating System",
                "value": os_info,
                "inline": true
            },
            {
                "name": "🎮 Launcher Version",
                "value": launcher_ver,
                "inline": true
            },
            {
                "name": "📦 Profile & Mod Loader",
                "value": format!("**{}** (MC {} • {})", inst_name, mc_ver, mod_loader),
                "inline": true
            },
            {
                "name": "🧠 Memory Allocated",
                "value": ram_str,
                "inline": true
            },
            {
                "name": "☕ Java Runtime",
                "value": if java_str.len() > 40 {
                    format!("...{}", &java_str[java_str.len() - 37..])
                } else {
                    java_str
                },
                "inline": true
            },
            {
                "name": "🖥️ Graphics / GPU",
                "value": gpu_name,
                "inline": false
            }
        ],
        "footer": {
            "text": "DV Launcher • Automated Diagnostics & Crash Dispatcher"
        },
        "timestamp": now_iso
    });

    let payload_json = serde_json::json!({
        "embeds": [embed]
    });

    // 6. Build Multipart and Send via reqwest
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let form_file = reqwest::multipart::Part::bytes(full_logs.into_bytes())
        .file_name("crash.log")
        .mime_str("text/plain")
        .map_err(|e| format!("Failed to encode crash log attachment: {}", e))?;

    let form = reqwest::multipart::Form::new()
        .text("payload_json", serde_json::to_string(&payload_json).unwrap_or_default())
        .part("files[0]", form_file);

    let resp = client
        .post(DISCORD_CRASH_WEBHOOK_URL)
        .multipart(form)
        .send()
        .await
        .map_err(|e| format!("Failed to send crash report to webhook: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("Webhook error (HTTP {}): {}", status, body));
    }

    info!(
        "Crash report successfully dispatched to diagnostics webhook for user: {}",
        username
    );
    Ok(true)
}

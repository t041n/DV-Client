use crate::state::{AppState, GpuDto, LauncherInfo};
use dv_launcher::branding;
use dv_launcher::gpu_detector::GpuDetector;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use tokio::io::AsyncWriteExt;

pub const GITHUB_RELEASES_API: &str =
    "https://api.github.com/repos/t041n/DV-Client/releases/latest";
pub const FALLBACK_VERSION_URL: &str =
    "https://raw.githubusercontent.com/t041n/DV-Client/main/version.json";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UpdateCheckResult {
    pub has_update: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_name: String,
    pub release_notes: String,
    pub published_at: Option<String>,
    pub html_url: String,
    pub download_url: Option<String>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct FallbackManifest {
    version: String,
    name: Option<String>,
    notes: Option<String>,
    published_at: Option<String>,
    html_url: Option<String>,
    download_url: Option<String>,
}

fn parse_version_tuple(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|s| s.split('-').next())
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (major, minor, patch)
}

fn is_version_newer(latest: &str, current: &str) -> bool {
    let (l_maj, l_min, l_pat) = parse_version_tuple(latest);
    let (c_maj, c_min, c_pat) = parse_version_tuple(current);
    (l_maj, l_min, l_pat) > (c_maj, c_min, c_pat)
}

#[tauri::command]
pub fn get_launcher_info() -> LauncherInfo {
    LauncherInfo {
        name: branding::APP_NAME.to_string(),
        version: branding::APP_VERSION.to_string(),
        author: "Digital Vigital".to_string(),
        repo_url: "https://github.com/t041n/DV-Client".to_string(),
    }
}

#[tauri::command]
pub async fn open_folder(path: String) -> Result<(), String> {
    if path.trim().is_empty() {
        return Ok(());
    }
    let p = std::path::Path::new(&path);
    if !p.exists() {
        let _ = std::fs::create_dir_all(p);
    }
    #[cfg(target_os = "windows")]
    {
        let mut cmd = std::process::Command::new("explorer.exe");
        cmd.arg(&path);
        if cmd.spawn().is_ok() {
            return Ok(());
        }
    }
    open::that_detached(&path)
        .or_else(|_| open::that(&path))
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn open_url(url: String) -> Result<(), String> {
    open::that(&url).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateCheckResult, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let github_res = client
        .get(GITHUB_RELEASES_API)
        .header(
            "User-Agent",
            format!("DigitalVigital-Launcher/{}", branding::APP_VERSION),
        )
        .header("Accept", "application/vnd.github.v3+json")
        .send()
        .await;

    if let Ok(resp) = github_res {
        if resp.status().is_success() {
            if let Ok(release) = resp.json::<GitHubRelease>().await {
                let current_ver = branding::APP_VERSION;
                let latest_tag = release.tag_name.clone();
                let has_update = is_version_newer(&latest_tag, current_ver);

                let download_url = {
                    #[cfg(target_os = "android")]
                    let asset = release.assets.iter().find(|a| a.name.ends_with(".apk"));

                    #[cfg(target_os = "windows")]
                    let asset = release.assets.iter().find(|a| {
                        a.name.ends_with(".exe")
                            || a.name.ends_with(".msi")
                            || a.name.ends_with(".zip")
                    });

                    #[cfg(target_os = "linux")]
                    let asset = release.assets.iter().find(|a| {
                        a.name.ends_with(".AppImage")
                            || a.name.ends_with(".deb")
                            || a.name.ends_with(".tar.gz")
                    });

                    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "android")))]
                    let asset = release.assets.iter().find(|a| {
                        a.name.ends_with(".exe")
                            || a.name.ends_with(".zip")
                            || a.name.ends_with(".tar.gz")
                    });

                    asset
                        .map(|a| a.browser_download_url.clone())
                        .or_else(|| Some(release.html_url.clone()))
                };

                let release_name = release
                    .name
                    .filter(|n| !n.trim().is_empty())
                    .unwrap_or_else(|| format!("Digital Vigital {}", latest_tag));

                return Ok(UpdateCheckResult {
                    has_update,
                    current_version: current_ver.to_string(),
                    latest_version: latest_tag,
                    release_name,
                    release_notes: release.body.unwrap_or_default(),
                    published_at: release.published_at,
                    html_url: release.html_url,
                    download_url,
                });
            }
        }
    }

    // High-reliability fallback manifest: raw repository version.json (never rate-limited)
    let fallback_res = client
        .get(FALLBACK_VERSION_URL)
        .header(
            "User-Agent",
            format!("DigitalVigital-Launcher/{}", branding::APP_VERSION),
        )
        .send()
        .await;

    if let Ok(fresp) = fallback_res {
        if fresp.status().is_success() {
            if let Ok(manifest) = fresp.json::<FallbackManifest>().await {
                let current_ver = branding::APP_VERSION;
                let has_update = is_version_newer(&manifest.version, current_ver);

                return Ok(UpdateCheckResult {
                    has_update,
                    current_version: current_ver.to_string(),
                    latest_version: format!("v{}", manifest.version.trim_start_matches('v')),
                    release_name: manifest
                        .name
                        .unwrap_or_else(|| format!("Digital Vigital v{}", manifest.version)),
                    release_notes: manifest.notes.unwrap_or_default(),
                    published_at: manifest.published_at,
                    html_url: manifest
                        .html_url
                        .unwrap_or_else(|| "https://mc.digitalvigital.fun".to_string()),
                    download_url: manifest.download_url,
                });
            }
        }
    }

    // If both network checks fail, return safe local status
    Ok(UpdateCheckResult {
        has_update: false,
        current_version: branding::APP_VERSION.to_string(),
        latest_version: branding::APP_VERSION.to_string(),
        release_name: format!("Digital Vigital v{}", branding::APP_VERSION),
        release_notes: String::new(),
        published_at: None,
        html_url: "https://mc.digitalvigital.fun".to_string(),
        download_url: None,
    })
}

#[derive(Serialize, Clone, Debug)]
pub struct UpdateProgressPayload {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: f32,
    pub status: String,
}

#[tauri::command]
pub async fn download_and_install_update(
    download_url: String,
    app_handle: AppHandle,
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("dv-launcher-updater")
        .build()
        .map_err(|e| e.to_string())?;

    let res = client
        .get(&download_url)
        .send()
        .await
        .map_err(|e| format!("Failed to initiate download: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("Server returned HTTP {}", res.status()));
    }

    let total_bytes = res.content_length().unwrap_or(0);
    let temp_dir = std::env::temp_dir();

    let fname = download_url
        .split('/')
        .next_back()
        .and_then(|f| f.split('?').next())
        .unwrap_or("dv-launcher-update.exe");

    let dest_path = temp_dir.join(fname);
    let mut file = tokio::fs::File::create(&dest_path)
        .await
        .map_err(|e| format!("Failed to create destination file: {}", e))?;

    let mut stream = res.bytes_stream();
    let mut downloaded: u64 = 0;

    let _ = app_handle.emit(
        "update-download-progress",
        UpdateProgressPayload {
            downloaded_bytes: 0,
            total_bytes,
            percent: 0.0,
            status: "Starting download...".to_string(),
        },
    );

    while let Some(chunk_result) = stream.next().await {
        let chunk = chunk_result.map_err(|e| format!("Error downloading chunk: {}", e))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("Error writing chunk: {}", e))?;
        downloaded += chunk.len() as u64;

        let pct = if total_bytes > 0 {
            (downloaded as f32 / total_bytes as f32) * 100.0
        } else {
            0.0
        };

        let _ = app_handle.emit(
            "update-download-progress",
            UpdateProgressPayload {
                downloaded_bytes: downloaded,
                total_bytes,
                percent: pct,
                status: format!("Downloading update... {:.1}%", pct),
            },
        );
    }

    file.flush().await.map_err(|e| e.to_string())?;
    // Close file handle explicitly before launching the installer on Windows
    drop(file);

    let _ = app_handle.emit(
        "update-download-progress",
        UpdateProgressPayload {
            downloaded_bytes: downloaded,
            total_bytes,
            percent: 100.0,
            status: "Download complete! Launching installer...".to_string(),
        },
    );

    #[cfg(target_os = "windows")]
    {
        if fname.ends_with(".exe") || fname.ends_with(".msi") {
            // Use ShellExecuteW (via open::that) so Windows UAC elevation prompts properly
            // for admin-manifested NSIS installers (Command::spawn fails with ERROR_ELEVATION_REQUIRED).
            open::that(&dest_path).map_err(|e| {
                format!(
                    "Downloaded update to {}, but failed to launch installer: {}",
                    dest_path.display(),
                    e
                )
            })?;
            tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
            app_handle.exit(0);
            std::process::exit(0);
        } else {
            open::that(&dest_path)
                .map_err(|e| format!("Failed to open downloaded update: {}", e))?;
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        open::that(&dest_path).map_err(|e| format!("Failed to open downloaded update: {}", e))?;
    }

    Ok(dest_path.to_string_lossy().to_string())
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct RegistryInstallInfo {
    pub installed_via_installer: bool,
    pub install_dir: Option<String>,
    pub version: Option<String>,
    pub data_dir: Option<String>,
    pub executable_path: Option<String>,
    pub os_version: Option<String>,
    pub architecture: Option<String>,
    pub install_date: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct CpuInfoDto {
    pub name: String,
    pub architecture: String,
    pub logical_cores: u32,
}

#[derive(Serialize, Clone, Debug)]
pub struct MemoryInfoDto {
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub total_mb: u64,
    pub available_mb: u64,
    pub used_percent: u32,
}

#[derive(Serialize, Clone, Debug)]
pub struct SystemInfoDto {
    pub os_name: String,
    pub os_version: String,
    pub os_build: Option<String>,
    pub architecture: String,
    pub install_dir: String,
    pub data_dir: String,
    pub executable_path: String,
    pub launcher_version: String,
    pub cpu: CpuInfoDto,
    pub memory: MemoryInfoDto,
    pub gpus: Vec<GpuDto>,
    pub registry: RegistryInstallInfo,
}

#[cfg(target_os = "windows")]
fn expand_env_vars_simple(raw: &str) -> String {
    let mut out = raw.to_string();
    if out.contains("%APPDATA%") {
        if let Ok(appdata) = std::env::var("APPDATA") {
            out = out.replace("%APPDATA%", &appdata);
        }
    }
    if out.contains("%LOCALAPPDATA%") {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            out = out.replace("%LOCALAPPDATA%", &local);
        }
    }
    out
}

#[cfg(target_os = "windows")]
pub fn read_windows_registry_install_info() -> RegistryInstallInfo {
    use winreg::enums::*;
    use winreg::RegKey;

    const SUBKEY: &str = r"Software\Digital Vigital\Launcher";
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let key = hklm
        .open_subkey_with_flags(SUBKEY, KEY_READ | KEY_WOW64_64KEY)
        .or_else(|_| hklm.open_subkey_with_flags(SUBKEY, KEY_READ | KEY_WOW64_32KEY))
        .or_else(|_| hkcu.open_subkey_with_flags(SUBKEY, KEY_READ | KEY_WOW64_64KEY))
        .or_else(|_| hkcu.open_subkey(SUBKEY));

    let Ok(key) = key else {
        return RegistryInstallInfo::default();
    };

    let data_dir = key
        .get_value::<String, _>("DataDir")
        .ok()
        .map(|s| expand_env_vars_simple(&s));

    RegistryInstallInfo {
        installed_via_installer: true,
        install_dir: key.get_value::<String, _>("InstallDir").ok(),
        version: key.get_value::<String, _>("Version").ok(),
        data_dir,
        executable_path: key.get_value::<String, _>("ExecutablePath").ok(),
        os_version: key.get_value::<String, _>("OSVersion").ok(),
        architecture: key.get_value::<String, _>("Architecture").ok(),
        install_date: key.get_value::<String, _>("InstallDate").ok(),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn read_windows_registry_install_info() -> RegistryInstallInfo {
    RegistryInstallInfo::default()
}

#[cfg(target_os = "windows")]
fn read_live_os_cpu_memory() -> (String, String, Option<String>, CpuInfoDto, MemoryInfoDto) {
    use winreg::enums::*;
    use winreg::RegKey;

    #[repr(C)]
    #[allow(non_snake_case, clippy::upper_case_acronyms)]
    struct MEMORYSTATUSEX {
        dwLength: u32,
        dwMemoryLoad: u32,
        ullTotalPhys: u64,
        ullAvailPhys: u64,
        ullTotalPageFile: u64,
        ullAvailPageFile: u64,
        ullTotalVirtual: u64,
        ullAvailVirtual: u64,
        ullAvailExtendedVirtual: u64,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(lpBuffer: *mut MEMORYSTATUSEX) -> i32;
    }

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let (os_name, os_version, os_build) = if let Ok(nt) = hklm.open_subkey_with_flags(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        KEY_READ | KEY_WOW64_64KEY,
    ) {
        let mut prod: String = nt
            .get_value("ProductName")
            .unwrap_or_else(|_| "Windows".to_string());
        let display_ver: String = nt.get_value("DisplayVersion").unwrap_or_default();
        let build_str: String = nt.get_value("CurrentBuildNumber").unwrap_or_default();
        let ubr: u32 = nt.get_value("UBR").unwrap_or(0);

        if let Ok(build_num) = build_str.trim().parse::<u32>() {
            if build_num >= 22000 && prod.contains("Windows 10") {
                prod = prod.replace("Windows 10", "Windows 11");
            }
        }

        let full_build = if !build_str.is_empty() && ubr > 0 {
            Some(format!("{}.{}", build_str, ubr))
        } else if !build_str.is_empty() {
            Some(build_str.clone())
        } else {
            None
        };
        let ver_str = if !display_ver.is_empty() {
            display_ver
        } else {
            full_build.clone().unwrap_or_default()
        };
        (prod, ver_str, full_build)
    } else {
        ("Windows".to_string(), String::new(), None)
    };

    let cpu_name = hklm
        .open_subkey_with_flags(
            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            KEY_READ | KEY_WOW64_64KEY,
        )
        .and_then(|k| k.get_value::<String, _>("ProcessorNameString"))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "x86_64 Processor".to_string());

    let logical_cores = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1);

    let cpu = CpuInfoDto {
        name: cpu_name,
        architecture: std::env::consts::ARCH.to_string(),
        logical_cores,
    };

    let mut stat = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        dwMemoryLoad: 0,
        ullTotalPhys: 0,
        ullAvailPhys: 0,
        ullTotalPageFile: 0,
        ullAvailPageFile: 0,
        ullTotalVirtual: 0,
        ullAvailVirtual: 0,
        ullAvailExtendedVirtual: 0,
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut stat) } != 0;
    let memory = if ok {
        MemoryInfoDto {
            total_bytes: stat.ullTotalPhys,
            available_bytes: stat.ullAvailPhys,
            total_mb: stat.ullTotalPhys / (1024 * 1024),
            available_mb: stat.ullAvailPhys / (1024 * 1024),
            used_percent: stat.dwMemoryLoad,
        }
    } else {
        MemoryInfoDto {
            total_bytes: 0,
            available_bytes: 0,
            total_mb: 0,
            available_mb: 0,
            used_percent: 0,
        }
    };

    (os_name, os_version, os_build, cpu, memory)
}

#[cfg(not(target_os = "windows"))]
fn read_live_os_cpu_memory() -> (String, String, Option<String>, CpuInfoDto, MemoryInfoDto) {
    let os_name = std::env::consts::OS.to_string();
    let logical_cores = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1);
    let cpu = CpuInfoDto {
        name: format!("{} CPU", std::env::consts::ARCH),
        architecture: std::env::consts::ARCH.to_string(),
        logical_cores,
    };
    let memory = MemoryInfoDto {
        total_bytes: 0,
        available_bytes: 0,
        total_mb: 0,
        available_mb: 0,
        used_percent: 0,
    };
    (os_name, String::new(), None, cpu, memory)
}

#[tauri::command]
pub fn get_install_registry_info() -> RegistryInstallInfo {
    read_windows_registry_install_info()
}

#[tauri::command]
pub async fn get_system_info(state: State<'_, AppState>) -> Result<SystemInfoDto, String> {
    let data_dir = {
        let cm = state.config_mgr.lock().await;
        cm.config.base_path().to_string_lossy().to_string()
    };

    tokio::task::spawn_blocking(move || {
        let registry = read_windows_registry_install_info();
        let (os_name, os_version, os_build, cpu, memory) = read_live_os_cpu_memory();

        let exe_path = std::env::current_exe()
            .ok()
            .map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").to_string())
            .unwrap_or_default();

        let install_dir = registry.install_dir.clone().unwrap_or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| {
                    p.parent()
                        .map(|d| d.to_string_lossy().trim_start_matches(r"\\?\").to_string())
                })
                .unwrap_or_default()
        });

        let gpus = GpuDetector::detect_gpus()
            .into_iter()
            .filter(|g| g.id != "auto")
            .map(|g| GpuDto {
                id: g.id,
                name: g.name,
                is_discrete: g.is_discrete,
            })
            .collect();

        SystemInfoDto {
            os_name,
            os_version,
            os_build,
            architecture: cpu.architecture.clone(),
            install_dir,
            data_dir,
            executable_path: registry.executable_path.clone().unwrap_or(exe_path),
            launcher_version: branding::APP_VERSION.to_string(),
            cpu,
            memory,
            gpus,
            registry,
        }
    })
    .await
    .map_err(|e| format!("System info task failed: {}", e))
}

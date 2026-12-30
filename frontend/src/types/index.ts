export type Tab = "play" | "instances" | "mods" | "skins" | "settings" | "console" | "about";

export interface LauncherInfo {
  name: string;
  version: string;
  author: string;
  repo_url: string;
}

export interface Instance {
  id: string;
  name: string;
  mc_version: string;
  mod_loader: string; // "Fabric" | "Vanilla" | "NeoForge" | "Forge"
  last_played: number | null;
  min_memory_mb: number;
  max_memory_mb: number;
  is_active: boolean;
  required_java_version?: number;
}

export interface Account {
  id: string;
  username: string;
  account_type: "microsoft" | "offline" | string;
  avatar_url: string | null;
  last_login: number;
  is_active: boolean;
}

export interface JavaInstallation {
  path: string;
  vendor: string;
  version: string;
  major_version: number;
  display_name: string;
  is_recommended: boolean;
}

export interface GpuDevice {
  id: string;
  name: string;
  is_discrete: boolean;
}

export interface LauncherSettings {
  default_min_memory_mb: number;
  default_max_memory_mb: number;
  default_window_width: number;
  default_window_height: number;
  selected_gpu: string | null;
  custom_jvm_args: string;
  performance_preset: string;
  on_launch_action: string;
  enable_discord_rpc: boolean;
  data_dir: string;
  instances_dir: string;
  custom_java_path: string | null;
}

export interface ModItem {
  file_name: string;
  name: string;
  version: string;
  description: string;
  author: string;
  file_size_bytes: number;
  file_size_display: string;
  is_enabled: boolean;
  icon_path: string | null;
  filename?: string;
  clean_name?: string;
  mod_id?: string | null;
  project_id?: string | null;
  slug?: string | null;
}

export interface CrashAnalysis {
  exit_code: number;
  category: string;
  headline: string;
  explanation: string;
  recommended_action: string;
  log_excerpt: string;
  crash_report_path: string | null;
  is_fatal?: boolean;
}

export interface DownloadProgress {
  current: number;
  total: number;
  percent: number;
  status: string;
  bytes_downloaded?: number;
  total_bytes?: number;
}

export type GameExecutionState = "idle" | "launching" | "downloading" | "running" | "crashed";

export interface MinecraftVersionSummary {
  id: string;
  version_type: string; // "release" | "snapshot" | "old_beta" | "old_alpha"
  release_time: string;
  is_latest_release: boolean;
  is_latest_snapshot: boolean;
}

export type ModProvider = "modrinth" | "curseforge";

export interface CatalogModItem {
  provider: ModProvider;
  id: string;
  slug: string;
  title: string;
  description: string;
  author: string;
  icon_url: string | null;
  downloads: number;
  categories: string[];
  website_url?: string;
  versions?: string[];
}

export interface PlayerSkinPayload {
  skin_data_url: string;
  cape_data_url: string | null;
}

export interface UpdateCheckResult {
  has_update: boolean;
  current_version: string;
  latest_version: string;
  release_name: string;
  release_notes: string;
  published_at: string | null;
  html_url: string;
  download_url: string | null;
}

export interface ServerPingResult {
  host: string;
  port: number;
  online: boolean;
  latency_ms: number;
  version_name: string;
  protocol_version: number;
  players_online: number;
  players_max: number;
  motd: string;
  favicon: string | null;
}

export interface FavoriteServer {
  id: string;
  name: string;
  host: string;
  port: number;
  is_default: boolean;
  ping?: ServerPingResult | null;
  isPinging?: boolean;
}

export interface InstalledContentItem {
  filename: string;
  name: string;
  size_bytes: number;
  modified: number | null;
  is_folder: boolean;
  content_type: string;
}

export interface WorldSave {
  folder_name: string;
  name: string;
  last_played_timestamp: number | null;
  size_bytes: number;
  icon_base64: string | null;
  isBackingUp?: boolean;
}

export interface GameScreenshot {
  filename: string;
  path: string;
  size_bytes: number;
  modified_timestamp: number | null;
  thumbnail_base64: string | null;
}

export interface UpdateProgressPayload {
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
  status: string;
}

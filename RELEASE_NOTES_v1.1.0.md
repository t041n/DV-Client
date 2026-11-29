# Digital Vigital (DV) Launcher — Release Notes v1.1.0

**Release Date:** November 29, 2026  
**Repository:** [https://github.com/t041n/DV-Client](https://github.com/t041n/DV-Client)  
**Project Owner:** **_tor.in** ([@t041n](https://github.com/t041n))  
**Target:** Windows x64 (Windows 10 / 11)  

---

## 🌟 What's New in v1.1.0

Digital Vigital v1.1.0 represents a major architectural upgrade focusing on **instant game launch speeds**, **multi-mirror automated Java management**, an **in-app 1-click auto-updater**, **fullscreen display optimization**, and a **high-fidelity 3D Discord Rich Presence** integration.

---

### ⚡ Instant Game Launch Engine (Fast-Path Bypass)
- **Eliminated Redundant Asset Verification**:
  - Previously, clicking the "Play" button re-verified and re-hashed over 3,500 individual game assets, sound files, and libraries on disk every time, causing startup latency.
  - Introduced an instant `is_previously_verified` fast-path: once an instance has been successfully verified, subsequent launches bypass the asset hashing loop entirely.
  - Game process launches in milliseconds without disk I/O bottlenecks.

---

### 🖥️ Full PC Screen Immersion
- **Launcher Fixed Maximized Mode**:
  - The launcher window automatically starts in a maximized state (`maximized: true`), eliminating the need to manually expand the window on every launch.
  - Responds cleanly to multi-monitor setups and high-DPI displays.
- **Minecraft Auto-Fullscreen**:
  - Automatically appends `--fullscreen` to the JVM Minecraft launch arguments.
  - Automatically ensures `fullscreen:true` in the target instance's `options.txt` before game boot, delivering an edge-to-edge experience immediately upon startup.

---

### ☕ Smart Multi-Mirror Java Installer
- **4-Tier Mirror Redundancy**:
  - Automatically handles Java 21, Java 17, and Java 8 requirements with zero manual user intervention.
  - Features 4 distinct mirrors for high availability:
    1. **Adoptium Temurin** (Eclipse Foundation)
    2. **Microsoft OpenJDK** (Azure CDN)
    3. **Azul Zulu JRE** (Azul Systems)
    4. **Amazon Corretto JRE** (Amazon Web Services)
  - Automatically falls back to the next mirror if a provider is blocked or experiencing outages.
- **Instant Local Pre-Check**:
  - Scans `runtimes/java-{version}` before making network requests; returns in <1ms if a valid executable already exists.
- **Atomic Staging Directory Extraction**:
  - Extracts archives into a staging directory (`java-{version}-extract-staging`), verifies `bin/java.exe`, and atomically moves it into the destination folder, completely preventing corrupt or partial runtime states.
- **Deep Recursive Discovery**:
  - Searches up to 5 directory levels deep to locate the exact runtime binary across all vendor package layouts.

---

### 🔄 In-App 1-Click Auto-Updater
- **Zero-Browser Updates**:
  - Update notifications appear directly within the launcher interface.
  - Clicking "Update" streams the newest setup installer with live progress indicators without redirecting to a web browser.
- **Zero-Rate-Limit Fallback Manifest (`version.json`)**:
  - Uses `version.json` from the repository root as an instant fallback when GitHub API unauthenticated hourly rate limits are hit.
- **Graceful Self-Update Execution**:
  - Executes the installer with detached process flags and gracefully exits the launcher after 1 second, avoiding Windows `in-use` file locking errors (`dv-launcher-app.exe`).
- **100% User Data Preservation**:
  - Updates only replace application binaries. All Minecraft instances, world saves, account tokens, cosmetics, and settings in `%APPDATA%\DigitalVigital` remain completely intact.

---

### 🎮 High-Res 3D Minecraft Discord Rich Presence
- **Clean 3D Isometric Art & Branding**:
  - Features custom 3D isometric Grass Block artwork and the classic Minecraft title logo.
  - Prominently showcases the corner **DV Client** badge for official branding.
- **Live In-Game Status Sync**:
  - Tracks player activity in real time: "In Main Menu", "Playing Singleplayer", or "Multiplayer • play.digitalvigital.fun".
- **Direct Subdomain Action Links**:
  - Added direct action buttons in Discord presence:
    - **Download DV Client**: Links directly to [`https://mc.digitalvigital.fun`](https://mc.digitalvigital.fun).
    - **Join Discord**: Links directly to [`https://discord.gg/flex-dv`](https://discord.gg/flex-dv).

---

## 📦 Downloads & Available Packages

| Package | Type | Description |
| :--- | :---: | :--- |
| [**`DigitalVigital-Setup-1.1.0.exe`**](https://github.com/t041n/DV-Client/releases/download/v1.1.0/DigitalVigital-Setup-1.1.0.exe) | **Setup Installer** | Official NSIS installer with multi-drive selection (C:, D:, E:), Desktop & Start Menu shortcuts, uninstaller, and embedded Fabric plugin. |
| [**`DigitalVigital-v1.1.0-windows-x64-portable.zip`**](https://github.com/t041n/DV-Client/releases/download/v1.1.0/DigitalVigital-v1.1.0-windows-x64-portable.zip) | **Portable ZIP** | Standalone package with `dv-launcher-app.exe`, `WebView2Loader.dll`, Fabric plugin, and assets. Extract and run without installation. |
| [**`dv-launcher-app.exe`**](https://github.com/t041n/DV-Client/releases/download/v1.1.0/dv-launcher-app.exe) | **Standalone Binary** | Direct self-contained Windows executable with core engine and in-game plugin embedded. |

---

## 🚀 Installation & Upgrade Instructions

1. **Automatic In-App Update (Recommended)**:
   - Launch your existing DV Launcher. The launcher will automatically detect v1.1.0 and prompt you to update in 1 click.
2. **Setup Installer**:
   - Download and run `DigitalVigital-Setup-1.1.0.exe`. Your existing instances and settings will be preserved automatically.
3. **Portable Version**:
   - Extract `DigitalVigital-v1.1.0-windows-x64-portable.zip` to your preferred folder and launch `dv-launcher-app.exe`.

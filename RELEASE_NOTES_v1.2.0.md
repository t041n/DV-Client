# Digital Vigital (DV) Launcher — Release Notes v1.2.0

**Release Date:** December 19, 2026  
**Repository:** [https://github.com/t041n/DV-Client](https://github.com/t041n/DV-Client)  
**Project Owner:** **_tor.in** ([@t041n](https://github.com/t041n))  
**Target:** Windows x64 (Windows 10 / 11)  

---

## 🌟 What's New in v1.2.0

Digital Vigital v1.2.0 focuses on **instantaneous profile management**, **1-click Microsoft browser authentication**, **bulletproof asset downloads**, and **dual-GPU launch stability**.

---

### ⚡ Instant Profile Creation & Deletion
- **Non-Blocking Profile Creation**:
  - Creating a Fabric profile no longer stalls the UI while querying and downloading `fabric-api` from Modrinth.
  - Default Fabric plugin & API provisioning runs asynchronously in the background, returning control in milliseconds.
- **O(1) Instant Profile Deletion**:
  - Deleting a profile with thousands of `.minecraft` files no longer freezes Windows NTFS I/O.
  - Profiles are atomically detached via directory rename (`.deleting-*`) in <1 ms and purged off-thread in the background.

---

### 🔐 1-Click Microsoft Browser Login (Auto Token Capture)
- **Interactive Browser Sign-In Window**:
  - Clicking **Sign in with Microsoft (Browser)** opens a dedicated login window that automatically intercepts the OAuth redirect (`oauth20_desktop.srf`) and captures your authorization token with zero manual copy-pasting.
- **Smart Fallback Mode**:
  - Keeps an external browser option where pasting either a raw code or the full redirect URL automatically extracts the token.

---

### 🌐 Resilient Asset & Library Downloader
- **Eliminated `error decoding response body` Failures**:
  - Replaced rigid total-transfer timeouts with per-read idle timeouts (`connect_timeout` + `read_timeout`) so larger downloads never abort mid-stream.
  - Added an automatic fresh-connection **HTTP/1.1 fallback client** on retries (`attempt >= 2`) to bypass HTTP/2 `RST_STREAM` and pooled connection drops from Mojang's CDN.

---

### 🖥️ Dual-GPU Stability & Hardened Crash Diagnostics
- **Fixed GLFW Error 65544 on Hybrid Laptops (NVIDIA Optimus / Intel iGPU)**:
  - Removed forced exclusive `--fullscreen` JVM arguments and forced `fullscreen:true` overwrites so dual-GPU laptops boot cleanly without Win32 video mode errors. Press **F11** in-game anytime for safe borderless fullscreen.
- **Safe JVM Presets & Flag Sanitization**:
  - Removed `-XX:+ZGenerational` from the ZGC preset for full Java 17 & Java 21 compatibility.
  - Added automatic stripping of accidental enclosing quotes around custom JVM flags.
- **Expanded Error Detector**:
  - Added specialized diagnostics and fix guidance for **GLFW 65543 / 65544 / 65545** display errors and **Mixin / bytecode conflicts** (`NoSuchMethodError`, `IncompatibleClassChangeError`, `MixinApplyError`).

---

## 📦 Downloads & Available Packages

| Package | Type | Description |
| :--- | :---: | :--- |
| [**`DigitalVigital-Setup-1.2.0.exe`**](https://github.com/t041n/DV-Client/releases/download/v1.2.0/DigitalVigital-Setup-1.2.0.exe) | **Setup Installer** | Official NSIS installer with multi-drive selection (C:, D:, E:), Desktop & Start Menu shortcuts, uninstaller, and embedded Fabric plugin. |
| [**`DigitalVigital-v1.2.0-windows-x64-portable.zip`**](https://github.com/t041n/DV-Client/releases/download/v1.2.0/DigitalVigital-v1.2.0-windows-x64-portable.zip) | **Portable ZIP** | Standalone package with `dv-launcher-app.exe`, `WebView2Loader.dll`, Fabric plugin, and assets. Extract and run without installation. |
| [**`dv-launcher-app.exe`**](https://github.com/t041n/DV-Client/releases/download/v1.2.0/dv-launcher-app.exe) | **Standalone Binary** | Direct self-contained Windows executable with core engine and in-game plugin embedded. |

---

## 🚀 Installation & Upgrade Instructions

1. **Automatic In-App Update (Recommended)**:
   - Launch your existing DV Launcher. The launcher will automatically detect v1.2.0 and prompt you to update in 1 click without touching your worlds, instances, or accounts.
2. **Setup Installer**:
   - Download and run `DigitalVigital-Setup-1.2.0.exe`.
3. **Portable Version**:
   - Extract `DigitalVigital-v1.2.0-windows-x64-portable.zip` to your preferred folder and launch `dv-launcher-app.exe`.

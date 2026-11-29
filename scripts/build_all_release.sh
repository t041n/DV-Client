#!/usr/bin/env bash
set -e

echo "=== Step 1: Building Tauri Application Binary (Release) ==="
cd /mnt/d/projects/dv-client/frontend/src-tauri
cargo build --release --target x86_64-pc-windows-gnu

echo "=== Step 2: Deploying Binary Artifacts ==="
cd /mnt/d/projects/dv-client
cp frontend/src-tauri/target/x86_64-pc-windows-gnu/release/dv-launcher-app.exe ./dv-launcher-app.exe
cp frontend/src-tauri/target/x86_64-pc-windows-gnu/release/dv-launcher-app.exe ./dv-launcher-testing.exe
cp frontend/src-tauri/target/x86_64-pc-windows-gnu/release/dv-launcher-app.exe ./dist/DigitalVigitalLauncher.exe

echo "=== Step 3: Compiling Windows NSIS Installer ==="
cd packaging/windows
makensis DigitalVigital.nsi

echo "=== Step 4: Creating Portable ZIP Archive ==="
cd ../..
python3 scripts/create_portable_zip.py

echo "=== Step 5: Committing and Pushing to Git ==="
git add src/discord.rs assets/minecraft.png scripts/generate_minecraft_logo.py packaging/windows/DigitalVigital.nsi scripts/create_portable_zip.py src/branding.rs scripts/build_all_release.sh
git commit -m "fix(discord): use uncached Minecraft 3D logo asset in RPC and update release builds" || true
git push origin main || true

echo "=== Build Complete! ==="

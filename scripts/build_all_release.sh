#!/usr/bin/env bash
set -e

echo "=== Step 1: Building Frontend Assets (Svelte) ==="
cd /mnt/d/projects/dv-client/frontend
bun run build

echo "=== Step 2: Building Tauri Application Binary (Release) ==="
cd src-tauri
cargo build --release --target x86_64-pc-windows-gnu

echo "=== Step 3: Deploying Binary Artifacts ==="
cd /mnt/d/projects/dv-client
cp frontend/src-tauri/target/x86_64-pc-windows-gnu/release/dv-launcher-app.exe ./dv-launcher-app.exe
cp frontend/src-tauri/target/x86_64-pc-windows-gnu/release/dv-launcher-app.exe ./dv-launcher-testing.exe
cp frontend/src-tauri/target/x86_64-pc-windows-gnu/release/dv-launcher-app.exe ./dist/DigitalVigitalLauncher.exe

echo "=== Step 4: Compiling Windows NSIS Installer ==="
cd packaging/windows
makensis DigitalVigital.nsi

echo "=== Step 5: Creating Portable ZIP Archive ==="
cd ../..
python3 scripts/create_portable_zip.py

echo "=== Step 6: Committing and Pushing to Git ==="
git add version.json src/java_installer.rs frontend/src-tauri/src/commands/system.rs scripts/build_all_release.sh
git commit -m "feat(system): robust multi-mirror Java installer and in-app auto updater" || true
git push origin main || true

echo "=== Build Complete! ==="

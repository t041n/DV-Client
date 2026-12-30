# PowerShell Script to Build Windows Installer with Custom Drive Selection
# Requires NSIS (makensis.exe) or Inno Setup (iscc.exe)

$ErrorActionPreference = "Stop"

Write-Host "=============================================" -ForegroundColor Cyan
Write-Host "Building Digital Vigital (DV) Windows Installer" -ForegroundColor Cyan
Write-Host "=============================================" -ForegroundColor Cyan

$ProjectRoot = Resolve-Path "$PSScriptRoot\..\.."
Set-Location $ProjectRoot

# 1. Compile release binary for Windows
Write-Host "[1/3] Compiling optimized release binary..." -ForegroundColor Yellow
cargo build --release
if ($LASTEXITCODE -ne 0) {
    throw "Cargo release build failed with exit code $LASTEXITCODE"
}

# 2. Check for NSIS compiler
$MakensisPath = Get-Command "makensis.exe" -ErrorAction SilentlyContinue
if (-not $MakensisPath) {
    $candidatePaths = @(
        "$env:LOCALAPPDATA\Programs\NSIS\nsis-3.10\Bin\makensis.exe",
        "$env:LOCALAPPDATA\Programs\NSIS\nsis-3.10\makensis.exe",
        "C:\Program Files (x86)\NSIS\makensis.exe",
        "C:\Program Files\NSIS\makensis.exe"
    )
    foreach ($cand in $candidatePaths) {
        if (Test-Path $cand) {
            $MakensisPath = $cand
            break
        }
    }
}

New-Item -ItemType Directory -Force -Path "$ProjectRoot\dist" | Out-Null

if ($MakensisPath) {
    Write-Host "[2/3] Compiling NSIS installer with multi-drive selector..." -ForegroundColor Green
    & $MakensisPath "$ProjectRoot\packaging\windows\DigitalVigital.nsi"
    Write-Host "[3/3] Windows Installer successfully created at dist\DigitalVigital-Setup-1.2.0.exe!" -ForegroundColor Green

    Write-Host "[Bonus] Generating portable ZIP archive..." -ForegroundColor Cyan
    Compress-Archive -Path "$ProjectRoot\dv-launcher-app.exe", "$ProjectRoot\WebView2Loader.dll", "$ProjectRoot\assets\logo.png", "$ProjectRoot\assets\logo.ico", "$ProjectRoot\README.md" -DestinationPath "$ProjectRoot\dist\DigitalVigital-v1.2.0-windows-x64-portable.zip" -Force
    Write-Host "Portable ZIP created at dist\DigitalVigital-v1.2.0-windows-x64-portable.zip!" -ForegroundColor Green
    exit 0
}

Write-Host "NOTE: To compile the Windows installer, install NSIS (https://nsis.sourceforge.io) or run GitHub Actions (.github/workflows/release.yml)." -ForegroundColor Yellow

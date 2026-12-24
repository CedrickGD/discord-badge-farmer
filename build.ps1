# Build Playtime Farmer and copy the release exe to dist\PlaytimeFarmer.exe.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File build.ps1
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    if (-not (Test-Path 'assets\icon.ico')) {
        & powershell -NoProfile -ExecutionPolicy Bypass -File 'tools\make-icon.ps1'
        if ($LASTEXITCODE -ne 0) { throw 'icon generation failed' }
    }

    $built = $false
    & cargo build --release --offline
    if ($LASTEXITCODE -eq 0) {
        $built = $true
    } else {
        Write-Host 'Offline build failed; retrying with network access for Cargo dependencies...'
        & cargo build --release
        if ($LASTEXITCODE -eq 0) { $built = $true }
    }
    if (-not $built) { throw 'cargo build failed' }

    New-Item -ItemType Directory -Force -Path 'dist' | Out-Null
    Copy-Item 'target\release\playtime-farmer.exe' 'dist\PlaytimeFarmer.exe' -Force
    $exe = Get-Item 'dist\PlaytimeFarmer.exe'
    Write-Host ("Built {0} ({1:N0} bytes)" -f $exe.FullName, $exe.Length)
} finally {
    Pop-Location
}

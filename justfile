set windows-shell := ["pwsh", "-NoLogo", "-NoProfile", "-Command"]

# Build the release binary.
build:
    cargo build --release

# Run the unit tests.
test:
    cargo test

# Format the Rust sources.
fmt:
    cargo fmt --all

# Lint the Rust sources.
clippy:
    cargo clippy --all-targets -- -D warnings

# Copy the binary and PowerShell wrapper into dist/app.
stage: build
    New-Item -ItemType Directory -Force dist/app | Out-Null
    Copy-Item target/release/wd.exe dist/app/wd.exe -Force
    Copy-Item wd.ps1 dist/app/wd.ps1 -Force

# Stage and shrink the binary with UPX (requires upx on PATH).
dist: stage
    $upx = Get-Command upx -ErrorAction SilentlyContinue; if (-not $upx) { throw "UPX is required for 'just dist'. Install it, or run 'just stage' for an uncompressed binary." }; & $upx.Source --best --lzma dist/app/wd.exe

# Build the Bach installer from dist/app.
installer: dist
    $bach = Get-Command bach -ErrorAction SilentlyContinue; if (-not $bach) { throw "Bach is required. Install it from https://usebach.app/docs/installation" }; & $bach.Source check; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; & $bach.Source build; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Install to %LOCALAPPDATA%\Programs\wd and add that folder to the user PATH.
install: stage
    $dest = Join-Path $env:LOCALAPPDATA 'Programs\wd'; New-Item -ItemType Directory -Force $dest | Out-Null; Copy-Item dist/app/wd.exe $dest -Force; Copy-Item dist/app/wd.ps1 $dest -Force; $userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($null -eq $userPath) { $userPath = '' }; $entries = $userPath.Split(';', [System.StringSplitOptions]::RemoveEmptyEntries); if ($entries -notcontains $dest) { $trimmed = $userPath.TrimEnd(';'); $newPath = if ($trimmed) { "$trimmed;$dest" } else { $dest }; [Environment]::SetEnvironmentVariable('Path', $newPath, 'User') }; if (($env:PATH.Split(';') -notcontains $dest)) { $env:PATH = "$env:PATH;$dest" }; Write-Host "Installed to $dest"; Write-Host "Open a new terminal, then run: wd help"

# Remove a copy installed by `just install` and its user PATH entry.
uninstall:
    $dest = Join-Path $env:LOCALAPPDATA 'Programs\wd'; $userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($null -eq $userPath) { $userPath = '' }; $entries = $userPath.Split(';', [System.StringSplitOptions]::RemoveEmptyEntries) | Where-Object { $_ -ne $dest }; [Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User'); $env:PATH = ($env:PATH.Split(';') | Where-Object { $_ -ne $dest }) -join ';'; if (Test-Path -LiteralPath $dest) { Remove-Item -Recurse -Force $dest }; Write-Host "Removed $dest"

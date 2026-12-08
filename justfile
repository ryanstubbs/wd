set windows-shell := ["pwsh", "-NoLogo", "-NoProfile", "-Command"]

# Default cargo target. Pass a different triple to any recipe below,
# e.g. `just build x86_64-pc-windows-gnu` or `just dist-gnu`.
default_target := "x86_64-pc-windows-msvc"

# Build the release binary.
build target=default_target:
    cargo build --release --target {{target}}

# Build the release binary for the GNU toolchain.
build-gnu: (build "x86_64-pc-windows-gnu")

# Run the unit tests.
test target=default_target:
    cargo test --target {{target}}

# Run the unit tests for the GNU toolchain.
test-gnu: (test "x86_64-pc-windows-gnu")

# Format the Rust sources.
fmt:
    cargo fmt --all

# Lint the Rust sources.
clippy:
    cargo clippy --all-targets -- -D warnings

# Copy the binary and PowerShell wrapper into dist/app.
stage target=default_target: (build target)
    New-Item -ItemType Directory -Force dist/app | Out-Null
    Copy-Item target/{{target}}/release/wd.exe dist/app/wd.exe -Force
    Copy-Item wd.ps1 dist/app/wd.ps1 -Force

# Stage and shrink the binary with UPX (requires upx on PATH).
dist target=default_target: (stage target)
    $upx = Get-Command upx -ErrorAction SilentlyContinue; if (-not $upx) { throw "UPX is required for 'just dist'. Install it, or run 'just stage' for an uncompressed binary." }; & $upx.Source --best --lzma dist/app/wd.exe

# Build the Bach installer from dist/app.
installer target=default_target: (dist target)
    $bach = Get-Command bach -ErrorAction SilentlyContinue; if (-not $bach) { throw "Bach is required. Install it from https://usebach.app/docs/installation" }; & $bach.Source check; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; & $bach.Source build; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Install to %LOCALAPPDATA%\Programs\wd and add that folder to the user PATH.
install target=default_target: (stage target)
    $dest = Join-Path $env:LOCALAPPDATA 'Programs\wd'; New-Item -ItemType Directory -Force $dest | Out-Null; Copy-Item dist/app/wd.exe $dest -Force; Copy-Item dist/app/wd.ps1 $dest -Force; $userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($null -eq $userPath) { $userPath = '' }; $entries = $userPath.Split(';', [System.StringSplitOptions]::RemoveEmptyEntries); if ($entries -notcontains $dest) { $trimmed = $userPath.TrimEnd(';'); $newPath = if ($trimmed) { "$trimmed;$dest" } else { $dest }; [Environment]::SetEnvironmentVariable('Path', $newPath, 'User') }; if (($env:PATH.Split(';') -notcontains $dest)) { $env:PATH = "$env:PATH;$dest" }; Write-Host "Installed to $dest"; Write-Host "Open a new terminal, then run: wd help"

# Remove a copy installed by `just install` and its user PATH entry.
uninstall:
    $dest = Join-Path $env:LOCALAPPDATA 'Programs\wd'; $userPath = [Environment]::GetEnvironmentVariable('Path', 'User'); if ($null -eq $userPath) { $userPath = '' }; $entries = $userPath.Split(';', [System.StringSplitOptions]::RemoveEmptyEntries) | Where-Object { $_ -ne $dest }; [Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User'); $env:PATH = ($env:PATH.Split(';') | Where-Object { $_ -ne $dest }) -join ';'; if (Test-Path -LiteralPath $dest) { Remove-Item -Recurse -Force $dest }; Write-Host "Removed $dest"

# GNU variants: just stage-gnu, dist-gnu, installer-gnu, install-gnu.
stage-gnu: (stage "x86_64-pc-windows-gnu")
dist-gnu: (dist "x86_64-pc-windows-gnu")
installer-gnu: (installer "x86_64-pc-windows-gnu")
install-gnu: (install "x86_64-pc-windows-gnu")

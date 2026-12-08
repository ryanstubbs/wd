# wd.ps1 - PowerShell entry point for the wd Rust binary.
#
# Lives next to wd.exe on PATH. PowerShell resolves `wd` to this script
# (ExternalScript wins over Application for the same name), the script asks
# wd.exe for the target path, then changes the current location itself.
# A child process cannot change its parent shell's directory, which is why
# this small wrapper exists.
#
# Deliberately no param() block: arbitrary wd arguments like --version,
# --config and --force must pass through untouched via $args.

$WdArgs = @($args)
$global:LASTEXITCODE = 0

$exe = $env:WD_EXE
if ([string]::IsNullOrEmpty($exe)) {
    $candidates = @(
        (Join-Path $PSScriptRoot 'wd.exe'),
        (Join-Path $PSScriptRoot 'target\x86_64-pc-windows-msvc\release\wd.exe'),
        (Join-Path $PSScriptRoot 'target\x86_64-pc-windows-gnu\release\wd.exe'),
        (Join-Path $PSScriptRoot 'target\release\wd.exe'),
        (Join-Path $PSScriptRoot 'target\debug\wd.exe')
    )
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            $exe = $candidate
            break
        }
    }
}

if ([string]::IsNullOrEmpty($exe)) {
    $found = Get-Command 'wd.exe' -CommandType Application -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($found) {
        $exe = $found.Source
    }
}

if ([string]::IsNullOrEmpty($exe)) {
    Write-Error "wd.exe was not found next to wd.ps1. Set `$env:WD_EXE to its full path."
    exit 127
}

$commands = @('add', 'rm', 'remove', 'list', 'show', 'path', 'clean', 'help', 'version', 'warp')
$commandFlags = @('-a', '-r', '-l', '-p', '-s', '-h')

# Find the first positional argument, skipping global flags and their values.
$first = $null
$i = 0
while ($i -lt $WdArgs.Count) {
    $arg = [string]$WdArgs[$i]

    if ($arg -eq '--config' -or $arg -eq '-c') {
        $i += 2
        continue
    }
    if ($arg.StartsWith('--config=')) {
        $i++
        continue
    }
    if ($commandFlags -contains $arg) {
        $first = $arg
        break
    }
    if ($arg.StartsWith('-')) {
        $i++
        continue
    }

    $first = $arg
    break
}

$isWarp = ($null -ne $first) -and
    ($commandFlags -notcontains $first) -and
    ($commands -notcontains $first.ToLowerInvariant())

if (-not $isWarp) {
    & $exe @WdArgs
    exit $LASTEXITCODE
}

$target = & $exe '__warp' @WdArgs
$code = $LASTEXITCODE

if ($code -ne 0) {
    exit $code
}

$location = ($target -join "`n")
if ([string]::IsNullOrWhiteSpace($location)) {
    Write-Error 'wd did not return a directory to warp to.'
    exit 1
}

Set-Location -LiteralPath $location
exit 0

# wd for Windows

![GitHub License](https://img.shields.io/github/license/ryanstubbs/wd) ![GitHub Downloads (all assets, all releases)](https://img.shields.io/github/downloads/ryanstubbs/wd/total) ![GitHub Issues](https://img.shields.io/github/issues/ryanstubbs/wd)

A small Rust port of [wd (warp directory)](https://github.com/mfaerevaag/wd) for PowerShell on Windows. Save a directory under a short name, then jump to it without typing the full path.

```powershell
cd C:\src\my-project
wd add project

cd C:\
wd project
```

Rust keeps startup in the low milliseconds, which matters for a command you run all day. The binary statically links the MSVC runtime, so it has no extra runtime dependency.

## Commands

| Command                 | What it does                                                    |
| ----------------------- | --------------------------------------------------------------- |
| `wd <point>`            | Warp to a saved directory                                       |
| `wd <point> <subpath>`  | Warp into a subdirectory of a saved directory                   |
| `wd add [name]`         | Save the current directory (defaults to its folder name)        |
| `wd add <name> --force` | Overwrite an existing warp point                                |
| `wd rm [name]`          | Remove a warp point (defaults to the current folder name)       |
| `wd list`               | List all warp points                                            |
| `wd show [name]`        | Show a warp point, or find the points for the current directory |
| `wd path <name>`        | Print the full path of a warp point                             |
| `wd clean [--force]`    | Remove points whose directories no longer exist                 |
| `wd help`               | Show usage                                                      |
| `wd --version`          | Print the version                                               |

Global options: `-c` / `--config <file>`, `-q` / `--quiet`, `-f` / `--force`.

Not ported: `addcd`, `ls`, `open`, `browse`, the `wd ..` directory-stack syntax, and the recursive "add any directory with a default/custom name" features.

## How warping works

A child process cannot change its parent shell's directory. The port therefore has two pieces:

- `wd.exe` - the Rust binary that reads and writes warp points.
- `wd.ps1` - a thin PowerShell wrapper installed next to it on `PATH`.

PowerShell resolves `wd` to the `.ps1` (scripts take precedence over
applications with the same name). The wrapper asks `wd.exe` for the target path and calls `Set-Location` itself. No profile edit or `wd` function is required; putting the folder on `PATH` is enough.

`WD_EXE` can point the wrapper at a specific `wd.exe` during development.

## Build

Prerequisites: [Rust](https://www.rust-lang.org/), [just](https://just.systems), [UPX](https://upx.github.io/), [Bach](https://usebach.app/docs).

All dependencies except for [Bach](https://usebach.app/docs) are pinned in the `mise.toml` file and can be installed using [mise](https://mise.jdx.dev/) using the command `mise install`.

```powershell
just build      # cargo build --release (MSVC target)
just test       # unit tests
just fmt        # cargo fmt
just clippy     # cargo clippy -D warnings
just stage      # dist/app: wd.exe + wd.ps1
just dist       # stage, then shrink wd.exe with UPX --best --lzma
just installer  # dist: build the Bach Setup.exe
```

The default target is `x86_64-pc-windows-msvc` (set in `.cargo/config.toml`). For the GNU toolchain, pass the triple to any recipe or use the `-gnu` aliases — for example `just build-gnu`, `just test-gnu`, `just stage-gnu`, `just dist-gnu`, `just installer-gnu`, `just install-gnu`. Output lands in `target/<triple>/release/wd.exe`.

## Install

### Windows installer (Bach)

Installation uses Bach to create a Windows installer. To get started, you can install the Bach CLI via a package manager or installer script/binary across most platforms using the instructions at [https://usebach.app/docs/installation](https://usebach.app/docs/installation).

#### Build the installer

```powershell
just installer
```

This writes `dist\wd-Setup-0.1.0.exe`. It installs per user, with no admin prompt, to `%LOCALAPPDATA%\Programs\wd`, adds that folder to the user `PATH`, and registers an uninstaller under **Settings › Apps**. Open a new terminal
afterwards.

Bach's own installer runtime is roughly 9 MB, so it dominates the final size; UPX shrinks the app payload rather than the installer. The setup file is unsigned, so Windows SmartScreen may warn on first run. Sign it with `signtool`
if you distribute it.

The payload is UPX-compressed. Some antivirus tools are suspicious of packed executables; if that happens, build without UPX (`just stage`) and point Bach at the uncompressed `dist/app` folder.

### Quick local install

```powershell
just install
```

Copies the binary and wrapper to `%LOCALAPPDATA%\Programs\wd` and adds the folder to the user `PATH`. `just uninstall` reverses it.

### Manual

Copy both `wd.exe` and `wd.ps1` into any folder on `PATH`. Keep them together, or set `WD_EXE` to the full path of `wd.exe`.

## PowerShell execution policy

The wrapper is a `.ps1` script, so scripts must be allowed. Windows' default `RemoteSigned` policy is fine. If scripts are disabled:

```powershell
Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
```

## Configuration

Warp points live in `%USERPROFILE%\.warprc` by default. Override it with the `WD_CONFIG` environment variable or `--config`:

```powershell
wd --config C:\temp\warprc list
```

The file is plain text, one `name:path` per line. A leading `~` means the home directory. Windows drive-letter colons are safe because only the first colon on each line is treated as the separator.

```text
project:~\src\my-project
tools:C:\Program Files\Some Tool
```

`WD_CONFIG` and `--config` are useful for testing without touching your real warp points.

## Behaviour notes

- Commands are matched case-insensitively.
- A warp point cannot contain whitespace, `:`, `/` or `\`, cannot be only dots, and cannot share a name with a command. These match the original rules, with   backslash added because it is a Windows path separator.
- Paths under the home directory are stored with `~`, like the original `wd`.
- `clean` prompts before removing anything unless `--force` is given.
- Colour follows the terminal and is disabled when output is redirected or `NO_COLOR` is set.
- `--quiet` suppresses informational messages. The resolved path for a warp is still emitted on stdout so the PowerShell wrapper can consume it.

## Versioning

The version lives in both `Cargo.toml` and `bach.toml`. Bump both, or pass `bach build --app-version x.y.z`.

## Licence

MIT. The command names, config format and behaviour are based on [mfaerevaag/wd](https://github.com/mfaerevaag/wd), also MIT.

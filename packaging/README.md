# Battlemap Studio — desktop packaging

## Portable layout

Release binaries expect this folder layout next to the executable:

```
battlemap-studio/
  battlemap-studio.exe   (or `battlemap-studio` on Linux/macOS)
  assets/
    placeholders/
      *.png
```

Asset paths are resolved from the executable directory first, then the repo root when using `cargo run`.

## Windows (recommended)

1. Install [Rust](https://rustup.rs/) (1.89+, matching `rust-toolchain.toml`).
2. Open PowerShell in the repository root.
3. Build and pack:

```powershell
.\scripts\package-windows.ps1
```

4. Run:

```powershell
.\dist\battlemap-studio\battlemap-studio.exe
```

Or distribute `dist/battlemap-studio-portable.zip` — unzip anywhere and run the `.exe` inside (keep the `assets` folder alongside it).

### Manual Windows release (without script)

```powershell
cargo build --release -p battlemap-studio
mkdir dist\battlemap-studio\assets
xcopy /E /I assets\placeholders dist\battlemap-studio\assets\placeholders
copy target\release\battlemap-studio.exe dist\battlemap-studio\
```

Optional: wrap the folder in an NSIS/WiX installer later; the portable zip is the supported MVP release path.

## Linux / macOS

```bash
chmod +x scripts/package-release.sh
./scripts/package-release.sh
./dist/battlemap-studio/battlemap-studio
```

## Development

```bash
cargo run -p battlemap-studio
```

Uses workspace `assets/` automatically.

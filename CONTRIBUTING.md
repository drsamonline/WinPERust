# Contributing to WinPERust

## Quality Gates
Run these before opening a pull request (Windows x64):

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -W clippy::all
cargo build --workspace --release
```

## Ground Rules
1. **The host does the downloading.** Every tool is fetched, SHA-256 verified and baked into the image before boot; the PE must not need network access at runtime.
2. **Do not add OpenGL, DX12 or WebView2 dependencies** to `WinPEShell`. It must run on `BasicDisplay.sys` alone.
3. **Respect the stripping contract.** Anything added to the keep-list needs a note in `SPEC.md` explaining which WinPE component breaks without it.
4. **Catalog entries are data.** New tools go in `catalog/tools.json` with a pinned version, URL, SHA-256 and a RAM/USB/Skip placement.
5. **Never target a non-removable disk.** The guards in `usb-split-layout.ps1` stay in place.

## Commit Style
Conventional Commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`.

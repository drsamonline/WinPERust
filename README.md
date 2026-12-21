# WinPERust — Micro Windows 10/11 PE & Rust Recovery Suite

<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="WinPERust: WinPERust - Micro Windows 10/11 PE &amp; Rust Recovery Suite" width="100%">
</p>
<!-- visual:end -->

**Author:** Dr. Sohil Momin ([drsamonline.github.com](https://drsamonline.github.com))  
**License:** [MIT](LICENSE) (`SPDX-License-Identifier: MIT`)

`WinPERust` builds ultra-stripped **Windows 10 and Windows 11 PE** (`boot.wim` / ISO / Dual-Partition USB) recovery & OS deployment disks powered by **Rust-native tools and open-source GitHub utilities** — with **all tools downloaded, verified, extracted, and baked into the PE image on the host before boot**.

## Highlights

- **Pure Win32 GDI On-PE Recovery Shell (`WinPEShell.exe`):** Zero OpenGL 2.0 / DX12 / WebView2 runtime dependencies so it boots reliably on `BasicDisplay.sys` (`~214 KB` stripped/compressed) and keeps `winpeshl.ini` open across `cmd`, `wimlib-imagex`, `yara-x`, `clamscan`, and `testdisk_win`.
- **Surgical Micro-Stripping (`en-US` Lock + Pure x64):** Keeps `System32\en-US\ulib.dll.mui` (`diskpart`/`bcdboot`), `\Boot\Fonts\*`, storage, `Keyboard`/`Mouse`/`HIDClass`, and `LAN` + `WLAN` (`wlansvc` via `Winre.wim`/`install.wim`) + `WAN`/`WWAN` + `USB RNDIS` drivers while removing non-English locales, `SysWOW64`/`WinSxS\wow64_*`, CJK `.ttc` bloat, heavy Optional Packages, and disabled background services.
- **6 Built-In Profiles (`catalog/profiles.json`):** `pe10-pure` (`~95 MB` WIM est.), `pe11-pure` (`~115 MB`), `pe10-rescue` (`~160 MB`), `pe11-rescue` (`~180 MB`), `pe-universal-usb` (`RAM` + split `Y:\Tools`), and `pe-custom`.
- **45 Rust & Open-Source Utilities (`catalog/tools.json`):** Per-tool `RAM` (`X:\Tools`), `USB`/`ISO` (`Y:\Tools` via `WINPERUST.TAG`), or `Skip` picker in CLI and the 4-stage Metro GUI + 7-page Guided Wizard (`winpe-builder-gui`).
- **Pre-Flight Safety Guards:** Enforces `ScratchSpace >= 64 MB`, refuses 32-bit `x86` PE binaries when `WOW64` is stripped, verifies SHA-256 on downloaded archives, and blocks non-removable/system disks in `usb-split-layout.ps1`.

## Build & Verify (Windows x64)

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings -W dead_code -W unused
cargo build --workspace --release
```

## Documentation

- [SPEC.md](SPEC.md) · [FEASIBILITY-AND-METRICS.md](FEASIBILITY-AND-METRICS.md) · [SOFTWARE-CATALOG.md](SOFTWARE-CATALOG.md)
- [ENHANCEMENTS.md](ENHANCEMENTS.md) · [ROADMAP.md](ROADMAP.md) · [TASKS.md](TASKS.md)
- [NOTICE.md](NOTICE.md) · [SECURITY.md](SECURITY.md) · [PRIVACY.md](PRIVACY.md)
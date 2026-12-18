# WinPERust — Agent Rules, Constraints, and Engineering Standards

> **Project**: `WinPERust` — Micro Win10/11 PE + Rust Universal Recovery & Deployment Disk (FOSS Hiren's Equivalent)  
> **Author**: Dr. Sohil Momin (`drsamonline.github.com`)  
> **Reference Codebase**: Reuse verified patterns and crates from [HybridKit](../HybridKit/)  
> **Status**: Planning & Specification Phase (do not write application code until the user authorizes implementation)

---

## 1. Mission & Strict Scope

`WinPERust` exclusively targets **Windows 10 PE (`10.0.19041+`) and Windows 11 PE (`10.0.22621+`) x64** (no Windows 7 PE builds) to create either:
1. A **purely tiny barebone PE (`pe10-pure` ~75–105 MB / `pe11-pure` ~95–125 MB)** with English (`en-US`) only, bareboot drivers, and essential CLI/recovery tools; OR
2. A **Hiren's BootCD PE-grade Universal Recovery Disk (`pe10-rescue` / `pe-universal-usb`)** where the user picks exact open-source GitHub & Rust-native tools cleanly via an **easy multipage GUI & Guided Wizard**.

---

## 2. Hard Architectural & Safety Rules

### 2.1 English-Only (`en-US`) & Micro-Trimming Rule
- **Strip all non-English languages by default (`en-US` only)**:
  - Inside `boot.wim`: remove all non-`en-US` `*.mui` folders across `Windows\System32\`, `Windows\`, `Program Files\`, and `WinSxS\`, plus non-English NLS/IME/TTS packs (saving `~15–35 MB`). Allow explicit single-locale override only if user specifies one.
  - On ISO/USB boot media (`\boot\` & `\efi\microsoft\boot\`): prune all 35+ non-English boot-menu language folders (`bg-bg`..`zh-tw`), keeping ONLY `en-us` and `\Fonts\` (`~15–20 MB` extra saved on boot media).
- **Zero heavy scripting/managed runtimes**: Exclude `WinPE-DotNet`, `WinPE-PowerShell`, `WinPE-HTA`, `WinPE-WSH`, `WinPE-Scripting`, WinRT/UWP, Media codecs, Biometrics, TTS, and Print Spooler from minimal builds unless toggled on in `pe-custom`.
- **No `SysWOW64` / `WOW64` on pure-x64 builds**: Strip `Windows\SysWOW64` and `WinSxS\wow64_*` / `x86_*` (`~40–50 MB` saved). Enforce a pre-flight `PE32+` x64 header check rejecting any accidental 32-bit binary before injection.
- **Minimalist Fonts**: Keep ONLY `segoeui.ttf`, `segoeuib.ttf`, `consola.ttf`, and `lucon.ttf` (~2 MB) in GUI profiles; purge all large CJK `.ttc`/`.ttf` collections (`~60–105 MB` saved).
- **Zero WebView2 / Electron / Chromium**: Both the Builder GUI (`winpe-builder-gui`) and the on-PE Shell (`WinPEShell.exe`) MUST compile statically to pure native Rust UI (`<= 8 MB`) with zero browser runtimes.

### 2.2 User Choice: "Purely Small PE" vs Selective Picking
- Every optional tool, driver class beyond boot essentials, and GUI component MUST have an individual opt-in checkbox and show its compressed RAM-disk vs. USB size impact in real time before building.
- Choosing **`Purely Small`** (`pe10-pure` / `pe11-pure`) builds the minimum bootable footprint with zero unrequested utilities.

### 2.3 Split RAM-Disk (`X:\`) vs. USB Data (`Y:\Tools\`) Architecture
- Keep **`boot.wim` small (`~75–175 MB`)** in RAM (`X:\`) so `512 MB–1 GB` PCs boot reliably.
- Automatically stage heavy optional payloads (`ClamAV .cvd` `~260 MB`, `ImHex`, `Double Commander`, `CrystalDiskInfo/Mark`, extra driver packs, `MemTest86+`, `Rescuezilla`) onto **USB NTFS Partition 2 (`Y:\Tools\`)** so RAM usage stays minimal.

### 2.4 Boot-Critical Driver & File Protection Rule
- Never strip boot-critical driver classes (`Storage/NVMe/AHCI/VMD`, `USB3 xHCI`, `Keyboard/Mouse/HID/I2C`, `BasicDisplay/GOP`, `LAN/NDIS`, `WLAN/Wi-Fi`, `WAN/WWAN/Cellular/PPPoE`, and `USB RNDIS` tethering INFs).
- Preserve `wlansvc`/`wlanapi`/WAN connection DLLs & services when Wi-Fi or Cellular/WAN recovery connectivity is enabled.
- Never remove boot-critical `System32` / `WinSxS` binaries (`ntoskrnl`, `ntdll`, `kernel32`, `smss`, `csrss`, `wininit`, `winlogon`, `lsass`, `services`, `svchost`, `wpesinit.exe`, `cmd.exe`, `diskpart.exe`, `bcdboot.exe`, `vds.exe`, `reg.exe`).

### 2.5 Reuse `G:\WINWORK\HybridKit` Foundations Cleanly
- Reuse proven designs and modules from [HybridKit](../HybridKit/) rather than reinventing from scratch:
  - `hybridkit-dism`: XML WIM edition parser, host environment validation, safe mount checks.
  - `hybridkit-core`: `AuditLog` + JSON manifest pattern, built-in zero-dependency **SHA-256** streaming engine, `Doctor` toolchain checker, `SelfTest` invariant runner, and `HybridKit` `plan.json` handoff support for deploying custom Windows directly from `WinPEShell.exe`.
  - `hybridkit-gui`: Clean **Windows Phone / Metro colorful square-tile multipage GUI + 7-step Guided Wizard + hideable Live Output pane** with `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` (`PE_SUBSYSTEM=WINDOWS`).

### 2.6 Verification, Safety & Code Quality Gates
- Every downloaded GitHub release MUST verify **SHA-256** against `catalog/tools.json` before extraction, and output `LICENSES/`.
- Refuse raw disk formatting/flashing on fixed internal disks (`NVMe`/`SATA`).
- Always pass `cargo test --workspace`, strict `cargo clippy --workspace --all-targets -- -D warnings -W dead_code -W unused`, and `PE_SUBSYSTEM=WINDOWS` on GUIs.

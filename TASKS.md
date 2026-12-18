# WinPERust — Actionable Task Tracker (`TASKS.md`)

**Status**: Phase 0-3 Core Implementation, Staging Engine, Builder GUI & WinPEShell Complete & Verified (`15/15` tests, strict clippy clean, release binaries staged in `bin/`). Optional live ADK/ISO execution & QEMU UEFI tests await user ISO/ADK input.

| ID | Phase | Task | Acceptance Criteria | Status |
| :--- | :--- | :--- | :--- | :--- |
| `T0-01` | Phase 0 | Initialize Cargo workspace reusing verified `HybridKit` `dism`, `sha256`, `audit`, `doctor`, and Metro UI modules | `cargo check --workspace` passes with 0 warnings | `Done` |
| `T0-02` | Phase 0 | Author `catalog/profiles.json` (`pe10-pure`, `pe11-pure`, `pe10-rescue`, `pe11-rescue`, `pe-universal-usb`, `pe-custom`), `tools.json`, and `strip-rules.json` | `winpe-cli test` validates all schemas, `en-US` rules, pure-x64 invariants, licenses, and boot allowlists | `Done` |
| `T1-01` | Phase 1 | Implement GitHub Release downloader script + `tools-lock.json` SHA-256 verifier + `PE32+` x64 pre-flight check | Generates `fetch-github-tools.ps1` + refuses x86 binaries when WOW64 stripped | `Done` |
| `T1-02` | Phase 1 | Implement ClamAV `.cvd`, YARA & Hayabusa Sigma updaters + `--offline` cache + `LICENSES/` bundle | Stages `LICENSES-NOTICE.txt` & offline cache config in build dir | `Done` |
| `T2-01` | Phase 2 | Implement Win10/11 ADK & ISO `boot.wim` inspector + staged heavy OC purge script | `winpe-dism` inspects WIM XML; staged script removes `-PowerShell`, `-HTA`, `-WSH`, `-DotNet` | `Done` |
| `T2-02` | Phase 2 | Implement `en-US`-only WIM + `\boot\`/\`\efi\` strip, `WOW64` strip, minimal fonts, `System32`/`WinSxS` & service strip script | Staged strip rules + `ulib.dll.mui`/font locks verified by `winpe-cli test` | `Done` |
| `T2-03` | Phase 2 | Implement INF class-filtered driver pruner & host essential driver harvester (`Storage`/`USB3`/`KB`/`Mouse`/`LAN`/`WLAN`/`WAN`/`RNDIS`) | `audit-inf` & `catalog` reject printer/audio bloat and protect HID/LAN/WLAN/WAN | `Done` |
| `T2-04` | Phase 2 | Implement `winpeshl.ini` generator, `X:\Tools` staging & live RAM-disk size calculator | Verified via unit & CLI `build --verify` tests (`15/15` passing) | `Done` |
| `T3-01` | Phase 3 | Build `WinPEShell.exe` pure Win32 GDI recovery UI, `WINPERUST.TAG` USB detector & LAN/Wi-Fi `wpeinit` runner | Compiles to 235 KB `WindowsGui` binary (no OpenGL 2.0 req); passes shell unit tests | `Done` |
| `T3-02` | Phase 3 | Implement Windows Deploy (`wimlib` + `gptman` + `bcdboot` + HybridKit `plan.json` handoff) & Ghost capture command builders | Tested in `WinPEShell` (`command_builders_produce_safe_arguments`, `detects_synthetic_offline_windows_volume`) | `Done` |
| `T3-03` | Phase 3 | Implement AV/Forensics (`YARA-X`, `ClamAV` quarantine, `Hayabusa`/`Chainsaw`) & offline SAM/Registry action hooks | Integrated in `WinPEShell` command dispatch & catalog | `In Progress` |
| `T4-01` | Phase 4 | Implement hybrid UEFI+BIOS `.iso` writer, removable-only Dual-Partition USB script (`FAT32 ESP` + `NTFS Y:\`) & Ventoy export | Staged `usb-split-layout.ps1` with fixed-disk guard; live USB/ISO burn awaits media test | `In Progress` |
| `T4-02` | Phase 4 | Implement optional QEMU + OVMF UEFI boot verification | Requires host QEMU + real WinPE ISO execution | `Pending` |
| `T5-01` | Phase 5 | Build `winpe-builder-gui` (Metro 4-stage multipage UI + 7-page Guided Wizard + live MB picker + hideable log) | `cargo test --workspace`, strict clippy, `WindowsGui` subsystem verified | `Done` |

# WinPERust — Exhaustive Enhancement Backlog (`ENHANCEMENTS.md`)

**Author**: Dr. Sohil Momin (`drsamonline.github.com`)  
**Target**: Micro **Win10 & Win11 x64 PE** (`en-US` only) + Rust Universal Recovery Disk

---

## A. Surgical Micro `boot.wim` & English-Only Stripping
1. **Multi-Source Win10/11 Ingestion**: Auto-discover Windows 10/11 ADK `winpe.wim` OR harvest `sources\boot.wim` directly from any Win10/11 ISO.
2. **English-Only (`en-US`) Deep Strip**: Purge all non-`en-US` `*.mui` folders, NLS/IME packs inside `boot.wim` AND purge all 35+ non-English boot-manager language folders under `\boot\` and `\efi\microsoft\boot\` (`-20 to -45 MB`). Allow explicit opt-in single-locale override.
3. **Heavy Runtime Removal**: Omit/remove `WinPE-PowerShell`, `WinPE-HTA`, `WinPE-WSH`, `WinPE-NetFx`, `WinPE-Scripting`, `WinPE-StorageWMI`, and `WinPE-WDS-Tools` (`-140 to -230 MB`).
4. **Pure-x64 `WOW64` Removal + PE32+ Guard**: Strip `SysWOW64` & `WinSxS\wow64_*` / `x86_*` (`~45 MB` saved) + verify every selected binary is native x64 before staging.
5. **Aggressive Font Prune (`-60 to -105 MB`)**: Drop oversized CJK `.ttc` collections; keep ONLY `segoeui.ttf`, `segoeuib.ttf`, `consola.ttf`, `lucon.ttf`.
6. **Surgical `System32` / `WinSxS` & Service Pruning**: Strip `WinSxS\Backup`, `CatRoot` redundancy, WinRT/UWP stubs, Media codecs, TTS, Biometrics, Defender PE stubs, Telemetry, Spooler, Wallpapers, and legacy EXEs replaced by Rust (`findstr`, etc.)—enforced by a strict **Boot-Critical Allowlist** (`~14–18` core services retained including LAN/WLAN/WAN).
7. **Boot-Essential Driver Pruner + Host Driver Harvester**: Protect `Storage/NVMe/AHCI/VMD/USB3`, `KB/Mouse/HID/I2C`, `BasicDisplay/GOP`, and **`LAN` + `WLAN` (Wi-Fi) + `WAN` (`WWAN`/Cellular/`USB RNDIS`)** INFs; strip printers, audio, cameras, legacy modems, scanners, Bluetooth; 1-click harvest working drivers from the host PC (`dism /Online /Export-Driver` filtered by INF `Class=`).
8. **Live Footprint & RAM Estimator**: Compute exact compressed `boot.wim` size, `X:\` RAM usage, and minimum machine RAM (`2 * WIM + Scratch + Working Set`) in real time as the user checks/unchecks tools.

---

## B. Flexible "Purely Small PE" vs Selective Picking & Split USB Architecture
9. **"Purely Small PE" 1-Click Mode (`pe10-pure` / `pe11-pure`)**: Zero unrequested bloat (`~80–110 MB` Win10 / `~100–130 MB` Win11 `boot.wim`, keeping KB/Mouse/Storage + LAN/WLAN/WAN).
10. **Granular Per-Tool Picker (`RAM` vs `USB` vs `Skip`)**: User controls *every* single tool's inclusion and whether it embeds in RAM (`X:\Tools`) or sits on USB NTFS (`Y:\Tools`), seeing live byte costs.
11. **Dynamic USB Data Auto-Discovery (`WINPERUST.TAG`)**: `WinPEShell` detects USB `Y:\Tools\` automatically on boot and wires PATH, `ClamAV` `.cvd` DBs, `Double Commander`, `ImHex`, and `RustDesk` transparently.
12. **Self-Contained ISO & Ventoy Sidecar Support**: Build standalone hybrid UEFI+BIOS `.iso` OR Ventoy drop-in alongside `MemTest86+` + `Rescuezilla`.

---

## C. Better GUI Navigation & Guided Wizard (Builder + On-PE Shell)
13. **Builder Windows Phone / Metro Multipage UI (`winpe-builder-gui.exe`)**:
    - Built directly on [HybridKit](../HybridKit/)'s refined UI framework: `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`, zero duplicate buttons, clickable stage tiles, hideable right-hand Live Output pane, Author (`Dr. Sohil Momin`) & Website (`drsamonline.github.com`) attribution.
    - **7-Page Easy Guided Wizard**: `1. Target Base (Win10/11)` -> `2. Profile (Pure Small / Rescue / Universal USB / Custom)` -> `3. English-Only & Stripping Switches` -> `4. Drivers` -> `5. Pick Rust & OSS Tools (with live MB counter)` -> `6. ISO/USB Output & QEMU` -> `7. Review & Build`.
14. **On-PE Guided Recovery Shell (`WinPEShell.exe` via `winpeshl.ini`)**:
    - Identical uncluttered colorful Metro square-tile navigation designed for stressed users during emergencies: large Guided Wizards for *Deploy Windows*, *Ghost Backup*, *Antivirus/Junk Clean*, *Partition/File Rescue*, *Reset Password*, and *Fix Boot*, plus 1-click Terminal (`yazi`/`cmd`).

---

## D. Reuse Best Modules from `G:\WINWORK\HybridKit`
15. **HybridKit Dism & Manifest Engine**: Reuse `hybridkit-dism` WIM/ISO probing, `AuditLog` JSON manifests, and `--verify` integrity checks.
16. **HybridKit Plan Handoff in `WinNTSetup` Tab**: Directly select a `HybridKit` `plan.json` inside `WinPEShell` to apply Windows via `wimlib` AND auto-stage `firstboot\apply-firstboot.ps1` + `tweaks.reg` + `install-rust-tools.ps1` onto the newly installed `C:\`!
17. **HybridKit SHA-256 Engine & Doctor Checks**: Reuse zero-dep SHA-256 verification and host diagnostics (`dism`, ADK, `wimlib`, `qemu`, MSVC).

---

## E. Full Hiren's-Class On-PE Tool Suites & GitHub Downloader
18. **OSS `WinNTSetup` Deployment Suite**: GPT/MBR via `gptman` + `diskpart` -> `wimlib-imagex apply` -> `bcdboot.exe` -> `autounattend.xml` (TPM/RAM/MSA bypass toggles) + driver injection.
19. **Ghost Capture & Sector Cloning**: WIM capture/append/verify (`LZX`), `ddrescue` bad-sector cloning, GPT JSON table backup/restore.
20. **AV, Threat Hunting & Junk Cleaner**: **`YARA-X`**, **`ClamAV`** (fresh `.cvd` DBs + Quarantine), **`Hayabusa`** & **`Chainsaw`** offline EVTX Sigma scanners, **`notatin`** Rust offline Registry/Autorun hijack auditor, and safe **Temp/Dump/Update Sweeper**.
21. **Passwords, Repair & Remote**: **`chntpw`** (with `SAM.bak`), BCD/DISM/SFC repair, **`System Informer`**, **`CrystalDiskInfo/Mark`**, **`smartctl`**, **`TestDisk`/`PhotoRec`**, **`ImHex`/`hexyl`**, **`RustDesk`**, **`Sniffnet`**.
22. **Automated GitHub Release Downloader & Verification**: Pinned/latest regex asset fetch, resume, mandatory SHA-256 lock (`tools-lock.json`), offline cache mode (`--offline`), `LICENSES/` bundler, and QEMU + OVMF live-boot smoke test.

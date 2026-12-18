# WinPERust — Technical Specification (`SPEC.md`)

**Author**: Dr. Sohil Momin (`drsamonline.github.com`)  
**Target Platform**: Windows 10 (`22H2+`) & Windows 11 (`24H2+`) x64 PE Only  
**Foundation**: Built on proven modules & UI ergonomics from [HybridKit](../HybridKit/)

---

## 1. Purpose & Product Design

`WinPERust` gives users two clean outcomes from one easy **Multipage Metro GUI, Guided Wizard & CLI**:
1. **Build a "Purely Small" Micro Win10/11 PE (`~75–125 MB` `boot.wim`)**: English (`en-US`) only, stripped of PowerShell/.NET/HTA/WSH/WOW64/CJK fonts/bloat services/non-boot drivers, retaining strictly Keyboard, Mouse, Storage (`NVMe`/`AHCI`/`USB3`), and basic LAN + core Rust recovery CLI (`wimlib`, `gptman`, `fd`, `ripgrep`, `dust`, `ouch`, `procs`).
2. **Or Customize Tool-by-Tool into a Full Open-Source "Hiren's-Class" Recovery Disk (`~135–175 MB` `boot.wim` + optional USB `Y:\Tools`)**: Hand-pick individual Rust & open-source GitHub tools (OS deploy `WinNTSetup` replacement, Ghost cloning, partitioning, SMART, `YARA-X`, `ClamAV`, `Hayabusa`/`Chainsaw`, offline Autoruns & Junk cleaner, `chntpw` password reset, `RustDesk` remote support) with a live RAM-disk size meter before building.

---

## 2. Standard Profiles (Win10 & Win11 x64 Only)

| Profile ID | Target Base | `boot.wim` Size | Min RAM | Included Scope |
| :--- | :--- | :--- | :--- | :--- |
| **`pe10-pure`** | Win10 22H2 ADK/ISO | **`~80 – 110 MB`** | **`512 MB`** | **Purely minimal**: `en-US` only, no WOW64, no PowerShell/.NET/HTA/WSH, minimal fonts, KB/Mouse/Storage + LAN/WLAN/WAN, `wimlib` + `gptman` + core tiny Rust CLI (`yazi`/`cmd` shell). |
| **`pe11-pure`** | Win11 24H2+ ADK/ISO | **`~100 – 130 MB`** | `512 MB–1 GB` | Same purely small minimal build on newest Win11 NVMe/USB4/VMD + LAN/WLAN/WAN hardware stack. |
| **`pe10-rescue`** *(Recommended)* | Win10 22H2 ADK/ISO | **`~140 – 180 MB`** | **`1 GB`** | **`WinPEShell.exe` Rust GUI**, `en-US` only, `wimlib` Deploy/Ghost, `gptman`, `TestDisk`/`PhotoRec`, `YARA-X`, `Hayabusa`/`Chainsaw`, `chntpw`, `7za`, `smartctl`, `Explorer++`, full Rust CLI pack, KB/Mouse/Storage + LAN/WLAN/WAN. |
| **`pe11-rescue`** | Win11 24H2+ ADK/ISO | **`~155 – 205 MB`** | **`1 GB`** | Full Hiren's-class Rust Recovery GUI on latest Win11 base. |
| **`pe-universal-usb`** *(Split Dual-Partition)* | Win10 or Win11 | `boot.wim ~155 MB` + USB Data `~450+ MB` | **`1 GB`** | Keeps `boot.wim` micro in RAM while placing **`ClamAV` + `.cvd` DBs (`~280 MB`)**, **`System Informer`**, **`CrystalDiskInfo/Mark`**, **`Double Commander`**, **`ImHex`**, **`RustDesk`**, extra NIC/Wi-Fi INFs, **`MemTest86+`**, and **`Rescuezilla`** on USB `Y:\Tools\`. |
| **`pe-custom`** | Win10 or Win11 | Live Computed | Live Computed | User checks/unchecks every strip rule, service trim, driver class, and individual GitHub/Rust tool cleanly. |

---

## 3. Surgical Stripping Pipeline (`en-US` Only + Zero Bloat)

Applied inside an isolated mount folder via `winpe-core::stripper`:
1. **Package Purge (`DISM`)**: Omit or remove `WinPE-PowerShell`, `WinPE-HTA`, `WinPE-WSH`, `WinPE-NetFx`, `WinPE-Scripting`, `WinPE-StorageWMI`, `WinPE-WDS-Tools`, `WinPE-EnhancedStorage` (unless BitLocker toggled on).
2. **English-Only Localization Strip (`-20 to -45 MB` across WIM + Boot Media)**:
   - Delete all non-`en-US` `*.mui` folders in `Windows\System32`, `Windows\`, `Program Files`, and `WinSxS`.
   - Delete all 35+ non-English boot-manager language folders (`\boot\<xx-xx>`, `\efi\microsoft\boot\<xx-xx>`) when writing ISO/USB, leaving ONLY `en-us` and `Fonts`.
3. **Font Minimalism (`-60 to -105 MB`)**: Remove huge CJK `.ttc`/`.ttf` files (`mingliu.ttc`, `msyh.ttc`, `msgothic.ttc`, `malgun.ttf`, etc.); keep ONLY `segoeui.ttf`, `segoeuib.ttf`, `consola.ttf`, `lucon.ttf`.
4. **`WOW64` x64-Only Strip (`-40 to -50 MB`)**: Remove `SysWOW64` + `WinSxS\wow64_*` / `x86_*` after pre-flight verifying every user-selected binary is `PE32+` x64.
5. **Surgical `WinSxS` & `System32` Slimming (`strip-rules.json`)**: Remove `WinSxS\Backup`, orphaned manifest/CatRoot redundancy, WinRT/UWP stubs, Media codecs, TTS/Speech, Biometrics, Defender PE stubs, Telemetry, Spooler, Wallpapers, and legacy EXEs replaced by Rust (`findstr`, etc.), while strictly honoring the **Boot-Critical Allowlist**.
6. **Service & Driver Pruning**:
   - Services (`SYSTEM\ControlSet001\Services`): Keep only `~14–18` core services (PnP, RPC, VDS, Disk/FS, TCP/IP + LAN/WLAN/WAN/RNDIS networking); strip Audio, Spooler, Bluetooth, Search, DiagTrack, Camera.
   - Drivers (`DriverStore`): Keep ONLY Storage (`NVMe`/`AHCI`/`VMD`/`USB3`), Input (`KB`/`Mouse`/`HID`/`I2C`), Core Display (`BasicDisplay`/GOP), and **`LAN` + `WLAN` (Wi-Fi) + `WAN`/`WWAN` + `USB RNDIS`** INFs; purge Printer, Scanner, legacy dial-up Modem, Audio, Camera, Consumer GPU packs.
   - *Note*: Preserve/inject `wlansvc` + `wlanapi` + WAN/WWAN support from the Win10/11 ISO when wireless or cellular recovery connectivity is enabled.
7. **`wimlib-imagex optimize --recompress` (`LZX` Max)**: Rebuilds compact final `boot.wim` without dead clusters.

---

## 4. Easy Navigation GUI & Guided Wizard Architecture

### 4.1 Builder Desktop App (`winpe-builder-gui.exe` — Windows Phone / Metro UI)
Designed directly on the proven **Windows Phone / Metro colorful square-tile multipage pattern** perfected in [HybridKit](../HybridKit/):
- **Zero Background Console** (`windows_subsystem = "windows"`), crisp `0px` square tiles, generous spacing, zero horizontal scrolling, and a **collapsible/hideable right-hand Live Output pane**.
- **4 Clean Main Stages** with clickable step bars + `< Back` / `Next >` footers:
  1. **`1. SOURCE`**: Probe Windows 10/11 ADK or Windows ISO (`boot.wim`), inspect size/packages/drivers, or jump straight to the Guided Wizard.
  2. **`2. WIZARD` (7-Page Step-by-Step Guided Flow)**:
     - *Page 1 — Target Base (`Win10` / `Win11`)*: Choose ADK vs ISO source + OS version.
     - *Page 2 — Build Size Profile*: Choose **`Purely Small`** (`pe10-pure` / `pe11-pure`), **Hiren's Rescue** (`pe10-rescue` / `pe11-rescue`), **Universal Split USB**, or **Custom**—with instant estimated `boot.wim` MB & RAM cards.
     - *Page 3 — Stripping & English-Only Rules*: Toggle `en-US Only` (on by default), `No PowerShell/.NET/HTA`, `Strip WOW64 (x64-only)`, `Minimal Fonts`, `Surgical System32/WinSxS Trim`, and `Prune Non-Boot Services`.
     - *Page 4 — Drivers & Hardware*: Pick `Boot Essentials (KB/Mouse/Storage + LAN/WLAN/WAN)` + `Harvest Host PC Essential Drivers` (includes active Wi-Fi/WWAN/LAN & USB RNDIS INFs) 1-click button.
     - *Page 5 — Pick Rust & OSS Tools (With Live Size Meter)*: Category-organized checklist (`Deploy/Ghost`, `Partitioning/SMART`, `AV/Forensics/Cleaners`, `Shell/Files/Hex`, `Network/Remote`) with toggle per tool for `RAM (X:\)` vs `USB (Y:\)` vs `Skip` + **`Pure Minimal (0 Extras)`** 1-click preset!
     - *Page 6 — Output Target*: Choose Hybrid `.iso`, Dual-Partition USB (`FAT32 ESP + NTFS`), Ventoy drop-in, + optional QEMU boot check.
     - *Page 7 — Review & Build*: Complete summary table + `[Preview Size Budget]` + `[Download & Verify Tools]` + primary `[Build Micro WinPE >]`.
  3. **`3. BUILD & MEDIA`**: Live build progress, SHA-256 verification status, USB flashing (removable drives only), and QEMU UEFI boot test.
  4. **`4. TOOLS & CATALOG`**: Inspect `tools.json`, `strip-rules.json`, cached GitHub assets, host ADK/`wimlib`/QEMU readiness (`Doctor`), and self-tests.

### 4.2 On-PE Recovery Shell (`WinPEShell.exe` — Booted via `winpeshl.ini`)
Booted directly in WinPE with the exact same **clean Windows Phone square-tile navigation** (large readable buttons, zero cluttered menus, 1-click guided wizards for non-technical repair):
- **Easy Guided Action Tiles on Home Screen**: *"Install Windows (WinNTSetup)"*, *"Scan & Clean Viruses"*, *"Backup / Ghost OS"*, *"Fix Partitions / Recover Files"*, *"Reset Forgotten Password"*, *"Fix Broken Boot"*, *"Open Rust Terminal (`yazi` / `cmd`)"*.
- Each workflow walks the user step-by-step (`Select Disk -> Preview Changes -> Confirm & Execute`) with clear MB/GB readouts and automatic safety backups (`SAM.bak`, GPT JSON backup, AV Quarantine).

---

## 6. Hardened WinPE Edge-Case Protections (Research Audit Fixes)

1. **Software-Rendered On-PE GUI (`WinPEShell.exe`)**: Compiled with **`+crt-static`** and backed by CPU software rendering (`egui` + `tiny-skia` / `softbuffer` / Win32 GDI) instead of OpenGL 2.0 `glow` or hardware `wgpu`, preventing crashes on WinPE's `BasicDisplay.sys` (`OpenGL 1.1`).
2. **`WinRE.wim` Base + Wi-Fi Profile Export for Real WLAN/WAN**: Supports `WinRE.wim` (`WinPE-WiFi` included natively) or `install.wim` Wi-Fi/WWAN harvesting (`wlansvc`/`wlanapi`/`wcmsvc`), plus optional host Wi-Fi XML profile export so wireless recovery works without typing passwords.
3. **`FBWF` Scratch Space Sizing**: Automatically raises WinPE `ScratchSpace` (`64–128 MB` on `pe-pure`, `256–512 MB` on `pe-rescue`) and redirects `TEMP`/`TMP` to `Y:\Temp` when USB is detected.
4. **Pre-Flight `PE32+` & CRT Auditor**: Inspects COFF headers + imports of every injected binary to block accidental 32-bit x86 binaries on `WOW64`-stripped images and inject verified x64 `vcruntime140*.dll`/`msvcp140.dll` only if C++ tools require them.
5. **Protected `en-US\*.mui` & `\Boot\Fonts\` Lock**: Strips non-English locales safely while keeping `System32\en-US\*.mui` (required by `diskpart`/`bcdboot`) and `\Boot\Fonts\{segmono_boot,segoe_slboot,wgl4_boot}.ttf`.
6. **Dynamic Offline Windows & BitLocker Discovery**: `WinPEShell` detects target OS drives by probing `\Windows\System32\ntoskrnl.exe` and BitLocker lock status rather than assuming `C:\`, and owns a persistent `winpeshl.ini` loop with explicit Reboot/Shutdown/CMD actions.

---

## 5. Direct Reuse from `G:\WINWORK\HybridKit`

| Component in [HybridKit](../HybridKit/) | Reused in `WinPERust` |
| :--- | :--- |
| `hybridkit-dism` | ISO/WIM metadata reader, XML parser, mount folder path validation (`derive`/workspace reuse). |
| `hybridkit-core::rust_tools` SHA-256 + installer model | Zero-dependency SHA-256 stream verifier (`tools-lock.json`) + GitHub release asset resolver. |
| `hybridkit-core::audit` & `build-manifest.json` | Step-by-step audit trail, verification report (`--verify`), and immutable JSON manifest. |
| `hybridkit-core::doctor` & `selftest` | Host readiness checks (`DISM`, ADK, `wimlib`, `qemu`, MSVC) + config invariant suite. |
| `HybridKit` `plan.json` + `firstboot/` | Direct **WinNTSetup Deploy Handoff**: apply `install.wim` in `WinPEShell` AND stage a HybridKit `plan.json` debloat/tweak/Rust bundle straight onto `C:\` in one boot! |
| `hybridkit-gui` Theme & Multipage Stepper | Reusable Windows Phone / Metro tile components, contrast unit tests, and hideable Output panel. |

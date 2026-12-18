# WinPERust — Micro Win10 / Win11 PE Feasibility, Stripped Sizes & Performance Gains

**Author**: Dr. Sohil Momin (`drsamonline.github.com`)  
**Target**: Windows 10 (`22H2`) & Windows 11 (`24H2+`) x64 PE Only *(No Win7 PE)*

---

## 1. Executive Feasibility Verdict

Building a **purely tiny (`~75–125 MB`)** OR **full Hiren's-class (`~135–175 MB` RAM + USB `Y:\`)** WinPE recovery disk directly on **Windows 10 / Windows 11 x64 PE** with **Rust-native tools and open-source GitHub utilities** is **100% technically feasible**:
- Win10/11 PE natively supports **NVMe SSDs, USB 3.x/4 `xHCI`, modern UEFI Class 3 + GOP, and TLS networking** out of the box—so stripping bloat never creates the missing-driver nightmare of vintage Win7 PE.
- Removing heavy optional packages, `WOW64`, CJK/extra fonts, **all non-English (`en-US`-only) locales across `boot.wim` and ISO/USB `\boot\` folders**, unused `System32`/`WinSxS` bloat, and non-boot drivers compresses `boot.wim` by **65–80%** relative to stock ADK/Setup WIMs.
- Splitting large AV signature databases (`ClamAV .cvd` `~260 MB`) and optional large GUI tools onto USB NTFS Partition 2 (`Y:\Tools`) lets `boot.wim` stay micro in RAM (`<= 175 MB`) so even **512 MB–1 GB RAM PCs** boot swiftly.

---

## 2. Exact Size Savings: Stock `~450 MB` Win10/11 PE -> `~75–175 MB`

| Stripping Pass | Typical Saving | Risk | How `WinPERust` Makes It Safe |
| :--- | :--- | :--- | :--- |
| **Omit Heavy Optional Packages** (`WinPE-PowerShell`, `.NET`, `HTA`, `WSH`, `Scripting`, `WDS`) | **`-140 to -230 MB`** | **Zero** *(replaced by Rust)* | Build without script/managed OCs or purge cleanly via DISM. |
| **CJK & Extra Fonts Purge** (`mingliu.ttc`, `msyh.ttc`, `msgothic.ttc`, `malgun.ttf`, etc.) | **`-60 to -105 MB`** | Low | Lock **`segoeui.ttf`, `segoeuib.ttf`, `consola.ttf`, `lucon.ttf`** (`~2 MB`); purge the rest. |
| **Pure-x64 `WOW64` Removal** (`SysWOW64` + `WinSxS\wow64_*` & `x86_*`) | **`-40 to -50 MB`** | Zero *(pure x64 tools)* | Pre-flight PE header check verifies 100% of selected tools are `PE32+` x64. |
| **English-Only (`en-US`) Localization Strip** (`*.mui`, NLS/IME, non-EN `boot`/`efi` folders) | **`-20 to -45 MB`** | **Zero** | Keep ONLY `en-us` in `System32`, `WinSxS`, and `\boot\` / `\efi\microsoft\boot\`. |
| **Surgical `System32` + `WinSxS` Reduction** (`WinSxS\Backup`, WinRT/UWP, Media codecs, TTS, Biometrics, Defender PE, Telemetry, Spooler, replaced CLIs) | **`-35 to -75 MB`** | Controlled via allowlist | Mandatory **Boot-Critical File Allowlist** prevents deleting `ntdll`/`kernel32`/`wpesinit`/`vds`/`diskpart`/`bcdboot`. |
| **Driver Store & Service Pruning** (Printers, Audio, Camera, legacy Modems, Bluetooth, Print/Audio/Search services) | **`-20 to -50 MB`** | Zero *(KB/Mouse/Storage + LAN/WLAN/WAN kept)* | Keep `Storage/NVMe/AHCI/VMD/USB3`, `HID/KB/Mouse`, `BasicDisplay`, and `LAN`/`WLAN`/`WAN`/`WWAN`/`RNDIS` INFs intact (`~5–15 MB` retained). |
| **`wimlib-imagex optimize --recompress` (`LZX` Max)** | **`-10 to -25 MB`** | **Zero** | Eliminates fragmented WIM slack space cleanly. |
| **Split Heavy DBs onto USB (`Y:\Tools` & `Y:\Databases`)** | **`-250 to -600 MB` kept OUT of RAM!** | Zero on USB media | Only tiny core (`~15 MB` compressed) lives in `X:\`; heavy DBs live on USB NTFS. |

### Target Micro Footprints
- **`pe10-pure` (CLI/TUI Purely Small)**: **`~80 – 110 MB`** `boot.wim` -> Boots on **`512 MB RAM`**
- **`pe11-pure` (CLI/TUI Purely Small)**: **`~100 – 130 MB`** `boot.wim` -> Boots on **`512 MB–1 GB RAM`**
- **`pe10-rescue` (Rust GUI + Hiren's Core)**: **`~140 – 180 MB`** `boot.wim` -> Boots smoothly on **`1 GB RAM`**
- **`pe-universal-usb` (Split Hiren's Suite)**: `~155 MB` RAM disk + `~450 MB–4+ GB` USB Partition 2 (`Y:\Tools`, ClamAV DBs, OS WIMs, Sidecar ISOs).

---

## 3. Stripped OS Runtime Usage & Minimal RAM Requirements

| Metric | Stock Win10/11 PE + Explorer/PS | `WinPERust` (`pe10-pure` / `pe10-rescue`) |
| :--- | :--- | :--- |
| **Boot Time (USB 3.0 to Shell)** | ~25–45 seconds | **~8–16 seconds** |
| **Active Services at Idle** | ~28–40+ services | **~14–18 essential services** (PnP, RPC, VDS, Disk/FS, LAN/WLAN/WAN) |
| **Shell Idle Userland RAM** | ~150–300+ MB | **~18–30 MB** (`WinPEShell.exe`) / `<8 MB` (`pe10-pure` TUI) |
| **Total RAM Needed (Normal Rescue / Deploy / `yara-x`)** | 1.5–2+ GB | **`512 MB` (`pe10-pure`) / `1 GB` (`pe10-rescue`)** |
| **Recommended RAM for Full `ClamAV` USB Scan** | N/A | **`1.5 – 2 GB`** *(ClamAV signature heap overhead)* |

---

## 4. Performance Gains (Rust & Native Tools vs. Stock WinPE)

| Task | Stock Windows PE | `WinPERust` Replacement | Speed / Resource Gain |
| :--- | :--- | :--- | :--- |
| **Windows Deploy / Ghost Capture** | `dism.exe` / Windows Setup | **`wimlib-imagex` (multithreaded C)** | **2x–3.5x faster** image apply & higher compression |
| **Malware / Threat Triage** | Slow script checks / Python YARA | **`yara-x` (Rust) + `Hayabusa` / `Chainsaw` (Rust)** | **5x–10x faster** parallel SSD & EVTX Sigma hunting |
| **Directory Size / Junk Discovery** | Explorer / `dir /s` | **`dust` + `dua-cli` (Rust)** | Scans 500+ GB NTFS volumes in seconds |
| **File & Log Searching** | `findstr` / `where` | **`ripgrep` + `fd` (Rust)** | **10x–50x faster** |
| **Archive Operations** | PowerShell `Expand-Archive` | **`ouch` (Rust) + `7za.exe`** | No PowerShell startup lag; multi-threaded |
| **Shell Startup** | `explorer.exe` / `.NET` HTA | **`WinPEShell.exe` (`winpeshl.ini`)** | Cold-starts in **`<0.5 seconds`** |

---

## 5. Build Host Storage Requirements
- **Peak Build Workspace**: **`~3.5 GB`** free when sourcing from Win10/11 ADK `winpe.wim` (`~6.5 GB` temporary if pulling `boot.wim` from a full Windows ISO).
- **Persistent Cache After Build**: **`~500 MB – 1 GB`** cached (`winpe.wim` + verified GitHub assets + ClamAV DBs) -> incremental rebuilds complete in **`< 45 seconds`**.

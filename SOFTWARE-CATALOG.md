# WinPERust — Complete Open-Source, Rust-First, Portable WinPE Software Catalog

**Author**: Dr. Sohil Momin (`drsamonline.github.com`)  
**Scope**: Micro **Win10 / Win11 x64 PE** (`en-US` only). **Zero proprietary/closed bloat, zero `.NET` / PowerShell dependencies.**

Every entry is tagged so the user can choose **"Purely Small PE" (`Core Pure`)** OR selectively toggle individual tools for a **Hiren's-class Universal Recovery Disk**:
- **`[CORE PURE]`**: Tiny default included even in minimal builds (`pe10-pure` / `pe10-rescue`).
- **`[OPT RAM]`**: Optional selectable tool placed in `X:\Tools` inside `boot.wim` (shows exact compressed MB impact in Wizard).
- **`[OPT USB]`**: Optional selectable tool staged onto USB NTFS Partition 2 (`Y:\Tools`) — **zero RAM disk impact!**
- **`[SIDECAR]`**: Optional bare-metal UEFI/BIOS rescue image added to Ventoy / Multiboot USB menu.

---

## Category 1: Shells, File Managers, Search & Archives (`X:\Tools` / `Y:\Tools`)

| Tool | GitHub Repo | License | Stack | Raw -> Est. WIM Size | Mode | Replaces / Capability |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`WinPEShell.exe`** | Built-in (`WinPERust`) | MIT | **Rust** | `6 MB -> ~2.5 MB` | `[CORE PURE]` *(Rescue)* | Native `winpeshl.ini` recovery GUI + guided wizards (replaces `explorer.exe`/HTA) |
| **`yazi`** | `sxyazi/yazi` | MIT | **Rust** | `7 MB -> ~3.0 MB` | `[CORE PURE]` | Async terminal twin/preview file manager (replaces Explorer file navigation) |
| **`Explorer++`** | `derceg/explorerplusplus` | GPLv3 | C++ Win32 | `4 MB -> ~1.6 MB` | `[OPT RAM]` | Ultra-light classic tabbed Win32 GUI file browser with drag-and-drop |
| **`Double Commander`** | `doublecmd/doublecmd` | GPLv2 | FreePascal | `28 MB` | `[OPT USB]` | Full Total Commander-class dual-pane open-source GUI file manager |
| **`Far Manager`** | `FarGroup/FarManager` | BSD-3 | C++ | `6 MB -> ~2.5 MB` | `[OPT RAM]` | Classic fast console twin-pane file & archive commander |
| **`7-Zip` (`7za.exe`)** | `ip7z/7zip` | LGPL-2.1+ | C/C++ | `2.5 MB -> ~1.1 MB` | `[CORE PURE]` | Universal `.7z`/`.zip`/`.wim`/`.iso`/`.tar`/`.rar` engine |
| **`ouch`** | `ouch-org/ouch` | MIT | **Rust** | `3.5 MB -> ~1.5 MB` | `[CORE PURE]` | Single-binary multi-format compressor/extractor (replaces PS archive) |
| **`fd`** | `sharkdp/fd` | MIT/Apache | **Rust** | `3.0 MB -> ~1.3 MB` | `[CORE PURE]` | 20x faster parallel replacement for `dir /s` & `where.exe` |
| **`ripgrep` (`rg`)** | `BurntSushi/ripgrep` | MIT/Unlicense | **Rust** | `4.5 MB -> ~1.9 MB` | `[CORE PURE]` | Fast regex/content search (`findstr` replacement) |
| **`eza`** / **`lsd`** | `eza-community/eza` | MIT | **Rust** | `2.5 MB -> ~1.1 MB` | `[CORE PURE]` | Colorized tree & metadata directory listing (`dir` replacement) |
| **`xcp`** | `tarka/xcp` | GPLv3 | **Rust** | `2.0 MB -> ~0.9 MB` | `[OPT RAM]` | Multi-threaded rescue copy with progress bar (`xcopy` replacement) |

---

## Category 2: Windows Deployment (`WinNTSetup` Replacement), Ghost & Cloning

| Tool | GitHub Repo | License | Stack | Size | Mode | Replaces / Capability |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`wimlib` (`wimlib-imagex`)** | `ebiggers/wimlib` | LGPLv3/GPLv3 | C | `7 MB -> ~3 MB` | `[CORE PURE]` | Multithreaded `.wim`/`.esd`/`.swm` deploy, Ghost capture/append, verify, compact |
| **Rust `WinNTSetup` Deployer** | Built-in (`WinPEShell`) | MIT | **Rust** | Built-in | `[CORE PURE]` | Full guided OS setup: `gptman`+`diskpart` -> `wimlib apply` -> `bcdboot` -> `autounattend` + **HybridKit `plan.json` handoff** |
| **`gptman`** *(Crate)* | `rust-disk-partition-management/gptman` | MIT/Apache | **Rust** | Built-in | `[CORE PURE]` | Direct GPT partition creation, cloning, backup, GUID & attribute editing |
| **GNU `ddrescue`** *(Win port)* | GNU / OSS | GPLv2+ | C | `2 MB -> ~1 MB` | `[OPT RAM]` | Bad-sector aware raw disk/partition cloner & rescue map |
| **`Rescuezilla`** | `rescuezilla/rescuezilla` | GPLv3 | Linux/Partclone | `~1.1 GB ISO` | `[SIDECAR]` | Bootable Ventoy sidecar for bare-metal Clonezilla/ext4/APFS GUI cloning |

---

## Category 3: Partitioning, Undelete, File Carving & Disk Cleanup

| Tool | GitHub Repo | License | Stack | Size | Mode | Replaces / Capability |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Rust Partition Manager** | Built-in (`WinPEShell`) | MIT | **Rust** | Built-in | `[CORE PURE]` | Visual disk/partition table (`gptman` + `vds`/`diskpart`), format, drive letters |
| **`TestDisk` & `PhotoRec`** | `cgsecurity/testdisk` | GPLv2+ | C | `18 MB -> ~7 MB` | `[OPT RAM]` / `[OPT USB]` | Recover lost partitions, repair boot sectors/MFT, carve deleted files (`PhotoRec`) |
| **`dust`** | `bootandy/dust` | Apache-2.0 | **Rust** | `2.5 MB -> ~1.1 MB` | `[CORE PURE]` | Instant tree breakdown showing oversized folders on dead drives |
| **`dua-cli`** | `Byron/dua-cli` | MIT | **Rust** | `2.5 MB -> ~1.1 MB` | `[OPT RAM]` | Interactive TUI disk space analyzer & rapid cleanup deleter |
| **Rust Junk Sweeper** | Built-in (`WinPEShell`) | MIT | **Rust** | Built-in | `[CORE PURE]` | Cleans offline `Temp`, `SoftwareDistribution`, `Minidump`, `$Windows.~BT`, `$Recycle.Bin` |

---

## Category 4: Disk Health (SMART), SSD Diagnostics & RAM Testing

| Tool | GitHub Repo | License | Stack | Size | Mode | Replaces / Capability |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`smartmontools` (`smartctl`)** | `smartmontools/smartmontools` | GPLv2 | C++ | `3 MB -> ~1.3 MB` | `[CORE PURE]` | CLI NVMe/SATA/SAS SMART health, wear telemetry & self-tests |
| **`DriveHealth-NVMeSmartCheck`** | `OutpostRepair/DriveHealth-NVMeSmartCheck` | OSS | Native Win | `2 MB -> ~1 MB` | `[OPT RAM]` | Compact portable NVMe/SSD TBW & life-remaining reporter |
| **`ssd-sentinel`** | `yuefdev/ssd-sentinel` | MIT | **Rust** | `~12 MB` | `[OPT USB]` | Rust SSD health dashboard, benchmark & NTFS recovery UI |
| **`CrystalDiskInfo`** | `hiyohiyo/CrystalDiskInfo` | MIT | C++ Win32 | `~10 MB` | `[OPT USB]` | Full GUI S.M.A.R.T. health, temp & attribute viewer |
| **`CrystalDiskMark`** | `hiyohiyo/CrystalDiskMark` | MIT | C++ Win32 | `~6 MB` | `[OPT USB]` | Quick SSD/HDD read-write speed sanity test |
| **`MemTest86+`** | `memtest86plus/memtest86plus` | GPLv2 | C/Asm | `~1 MB` | `[SIDECAR]` | Bare-metal UEFI/BIOS RAM fault tester on boot menu |

---

## Category 5: Antivirus, Forensic Threat Hunting & Hijack Removal

| Tool | GitHub Repo | License | Stack | Size | Mode | Replaces / Capability |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`YARA-X`** | `VirusTotal/yara-x` | BSD-3 | **Rust** | `8 MB -> ~3.5 MB` | `[CORE PURE]` *(Rescue)* | Pure-Rust multi-threaded offline ransomware/malware/miner signature scan |
| **`ClamAV`** | `Cisco-Talos/clamav` | GPLv2 | C/C++ | `35 MB` + `~260 MB` DBs | `[OPT USB]` | Full offline AV scanner (`clamscan.exe`) + auto-updated `.cvd` DBs + Quarantine |
| **`Hayabusa`** | `Yamato-Security/hayabusa` | GPLv3 | **Rust** | `~18 MB -> ~8 MB` | `[OPT RAM]` / `[OPT USB]` | Ultra-fast Sigma threat-hunting timeline against offline Windows `.evtx` logs |
| **`Chainsaw`** | `WithSecureLabs/chainsaw` | MIT | **Rust** | `~10 MB -> ~4 MB` | `[OPT RAM]` | Rapid offline DFIR hunt across Windows Event Logs & registry artifacts |
| **`System Informer`** | `winsiderss/systeminformer` | GPLv3 | C/C++ | `~20 MB` | `[OPT USB]` | Advanced Task/Process/DLL/Handle/Driver malware inspector |
| **Offline Autorun Auditor** | Built-in (`WinPEShell` + **`notatin`**) | MIT/Apache | **Rust** | Built-in | `[CORE PURE]` *(Rescue)* | Parses offline `SOFTWARE`/`SYSTEM`/`NTUSER.DAT` hives safely for `Run`, Services, IFEO, `Winlogon`, `hosts` hijacks |

---

## Category 6: Passwords, Registry, Text & Binary Hex Editors

| Tool | GitHub Repo | License | Stack | Size | Mode | Replaces / Capability |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`chntpw` (Win OSS)** | OSS `chntpw` | GPLv2 | C | `1.5 MB -> ~0.7 MB` | `[CORE PURE]` *(Rescue)* | Offline `SAM` local account unlock / password reset (auto `SAM.bak`) |
| **`RegistryEditor`** | `jiripolasek/RegistryEditor` | OSS | Native Win | `~4 MB` | `[OPT USB]` | Modern tabbed registry GUI replacing `regedit.exe` |
| **`hexyl`** | `sharkdp/hexyl` | MIT/Apache | **Rust** | `2 MB -> ~0.9 MB` | `[CORE PURE]` | Colored terminal hex inspector (`certutil -dump` replacement) |
| **`ImHex`** | `WerWolv/ImHex` | GPLv2 | C++/ImGui | `~35 MB` | `[OPT USB]` | Full GUI hex editor with raw disk sector inspection, entropy & templates |
| **`Helix`** (`hx.exe`) | `helix-editor/helix` | MPL-2.0 | **Rust** | `~12 MB -> ~5 MB` | `[OPT RAM]` / `[OPT USB]` | Modern syntax-highlighted config/unattend editor (`notepad.exe` replacement) |
| **`bat`** & **`delta`** | `sharkdp/bat`, `dandavison/delta` | MIT/Apache | **Rust** | `4.5 MB ea` | `[OPT RAM]` | Syntax viewer & side-by-side config diff (`more` & `fc.exe` replacement) |

---

## Category 7: System Monitoring, Network & Remote Rescue

| Tool | GitHub Repo | License | Stack | Size | Mode | Replaces / Capability |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`procs`** & **`bottom`** | `dalance/procs`, `ClementTsang/bottom` | MIT | **Rust** | `3.5 MB ea` | `[CORE PURE]` / `[OPT RAM]` | Process tree + live CPU/RAM/disk/net monitor (`tasklist`/`taskmgr` replacement) |
| **`macchina`** | `Macchina-CLI/macchina` | MIT | **Rust** | `2 MB -> ~0.9 MB` | `[CORE PURE]` | Instant hardware/BIOS/CPU/RAM summary (`systeminfo` replacement) |
| **`RustDesk`** | `rustdesk/rustdesk` | AGPLv3 | **Rust** | `~22 MB` | `[OPT USB]` | Open-source portable remote desktop rescue once LAN/NIC is active |
| **`Sniffnet`** | `GyulyVGC/sniffnet` | MIT/Apache | **Rust** | `~18 MB` | `[OPT USB]` | Native Rust GUI live packet & bandwidth monitor |
| **`gping`**, **`trippy`**, **`doggo`**, **`bandwhich`**, **`xh`** | `orf/gping`, `fujiapple852/trippy`, `mr-karan/doggo`, `imsnif/bandwhich`, `ducaale/xh` | MIT/Apache | **Rust** | `~2–5 MB ea` | `[OPT RAM]` | Full Rust replacement suite for `ping`, `tracert`, `nslookup`, `netstat`, and `curl` |

---

## Category 8: Bootable Media Creators

| Tool | GitHub Repo | License | Stack | Role |
| :--- | :--- | :--- | :--- | :--- |
| **Native Rust Dual-Partition USB Builder** | Built-in (`winpe-core`) | MIT | **Rust** | Formats removable USBs cleanly: **FAT32 ESP Boot** + **NTFS `Y:\Tools` Data** |
| **`Ventoy`** | `ventoy/Ventoy` | GPLv3 | C/Shell | Multi-boot USB hosting `WinPERust.iso` + `MemTest86+` + `Rescuezilla` + Windows ISOs |
| **`Rufus`** | `pbatard/rufus` | GPLv3 | C Win32 | Optional portable USB flasher |
| **`BootForge`** *(Ref)* & **`oscdimg`/`xorriso`** | `botdigit-official/BootForge` / GNU | OSS | **Rust** / C | Hybrid UEFI+BIOS `.iso` generation & QEMU verification |

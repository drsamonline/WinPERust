# WinPERust — Phased Development Roadmap

**Author**: Dr. Sohil Momin (`drsamonline.github.com`)

---

## Phase 0: Workspace Setup, `HybridKit` Core Reuse & Catalog Schemas *(Next Step)*
- Initialize Cargo workspace (`winpe-core`, `winpe-dism`, `winpe-cli`, `winpe-builder-gui`, `winpe-shell`) importing/sharing battle-tested utilities from [HybridKit](../HybridKit/).
- Author `catalog/profiles.json` (`pe10-pure`, `pe11-pure`, `pe10-rescue`, `pe11-rescue`, `pe-universal-usb`, `pe-custom`).
- Author `catalog/tools.json` (all Rust & Hiren's-class OSS portable x64 tools tagged `[CORE PURE]` / `[OPT RAM]` / `[OPT USB]` / `[SIDECAR]`) and `catalog/strip-rules.json` (`en-US` only, `WOW64`, `Fonts`, `WinSxS`, `System32` allow/prune, PE Services, Protected Boot Drivers).
- Implement `winpe-cli test` config & allowlist verification checks.

## Phase 1: GitHub Downloader, SHA-256 Lock & Offline DB Updater
- Implement GitHub Releases API resolver + resumable HTTPS downloader (`winpe-core::downloader`).
- Enforce strict SHA-256 check (`tools-lock.json`), x64 `PE32+` header pre-flight guard, and `ouch`/`7za` extraction.
- Implement pre-build updaters for **ClamAV `.cvd`**, **YARA rules**, and **Hayabusa Sigma rules**, plus `--offline` cache reuse & `LICENSES/` bundling.

## Phase 2: Micro Win10/11 Stripper, `en-US` Pruner & Driver Filter
- Ingest Windows 10/11 ADK `winpe.wim` or ISO `sources\boot.wim`.
- Execute OC package removal, `en-US`-only locale + `\boot\`/\`\efi\` language prune, `SysWOW64` strip, minimalist UI fonts, surgical `System32`/`WinSxS` & PE service strip, INF class-filtered driver pruner + host driver harvester.
- Generate `winpeshl.ini`, stage `X:\Tools`, run `wimlib-imagex optimize --recompress` (`LZX`), and report live RAM-disk footprint (`pe10-pure <= 110 MB`, `pe10-rescue <= 180 MB`, retaining LAN/WLAN/WAN network stack).
- Preserve `wlansvc`/`wlanapi` + `Net`/`NetTrans`/`WWAN`/`RNDIS` INF support for Ethernet LAN, Wi-Fi, Cellular WAN, and USB phone tethering in WinPE.

## Phase 3: `WinPEShell.exe` — Guided Rust On-PE Universal Recovery Suite
- Build static native Rust Metro multipage GUI launched from `winpeshl.ini`:
  - `WINPERUST.TAG` USB `Y:\Tools` auto-locator, LAN/SMB mount, terminal (`yazi`/`cmd`).
  - **Deploy Windows Wizard** (`gptman`/`diskpart` + `wimlib apply` + `bcdboot` + `autounattend` + **HybridKit `plan.json` handoff**).
  - **Ghost & Partition Rescue** (WIM capture/verify, `ddrescue`, `TestDisk`/`PhotoRec`, `smartctl`/`CrystalDiskInfo`, `Explorer++`/`Double Commander`).
  - **AV, Forensics & Junk Cleaner** (`YARA-X`, `ClamAV` USB + Quarantine, `Hayabusa`/`Chainsaw`, `notatin` Autorun hijack inspector, safe Temp/dump/WinSxS sweeper).
  - **Repair & Remote** (`chntpw` SAM reset + `.bak`, BCD/DISM/SFC repair, `System Informer`, `ImHex`/`hexyl`, `RustDesk`).

## Phase 4: ISO, Dual-Partition USB Builder & QEMU Verification
- Hybrid UEFI+BIOS `.iso` export (`oscdimg`/`xorriso`) with non-English `\boot\`/`\efi\` folders stripped.
- Safe removable-only Dual-Partition USB creator (`FAT32 ESP` + `NTFS Y:\`) + Ventoy + `MemTest86+`/`Rescuezilla` sidecars.
- Optional QEMU + OVMF UEFI automated boot smoke test.

## Phase 5: Builder GUI Polish & Release Verification
- Finalize `winpe-builder-gui` (Windows Phone/Metro colorful multipage UI + 7-page Guided Wizard + live MB calculator + hideable Live Output, `PE_SUBSYSTEM=WINDOWS`).
- Pass `cargo test --workspace`, strict `cargo clippy --workspace --all-targets -- -D warnings -W dead_code -W unused`, and release binary staging.

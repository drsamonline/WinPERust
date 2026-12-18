# WinPERust — Task Execution Plan

**Project**: WinPERust (`G:\WINWORK\WinPERust`)  
**Author**: Dr. Sohil Momin (`drsamonline.github.com`)

---

### Phase 0: Workspace, Breaking-Point Fixes & Catalog Schemas
**Status:** done
- Initialized Cargo workspace (`winpe-dism`, `winpe-core`, `winpe-cli`, `winpe-builder-gui`, `winpe-shell`) reusing HybridKit architecture and global MSVC/SDK toolchain.
- Created verified `catalog/profiles.json`, `catalog/tools.json` (45 tools), and `catalog/strip-rules.json`.
- Enforced English-only (`en-US` lock), pure-x64 `PE32+` binary audit guard, LAN/WLAN/WAN/RNDIS allowlists, `Set-ScratchSpace` minimum bounds, and Split USB vs. RAM-disk sizing.
- Verified with `cargo test --workspace` (15/15 passing) and strict `cargo clippy --workspace --all-targets -- -D warnings -W dead_code -W unused` (0 warnings).

### Phase 1: Builder Engine (`winpe-dism`, `winpe-core`, `winpe-cli`)
**Status:** done
- Implemented `PE32+` COFF/Import Table auditor (`winpe-dism`) + ISO/WIM/WinRE metadata inspector + INF class parser.
- Implemented live size/RAM-disk estimator, INF class-filtered driver pruner (Storage/USB3/HID/LAN/WLAN/WAN/RNDIS), surgical stripper + DISM/wimlib staging PowerShell generators, and `winpeshl.ini` generator.
- Implemented GitHub release download script generator (`fetch-github-tools.ps1`) + `tools-lock.json` SHA-256 verification & `LICENSES-NOTICE.txt` generator.

### Phase 2: Builder Desktop GUI (`winpe-builder-gui`) & WinPE Shell Core (`winpe-shell`)
**Status:** done
- Built `winpe-builder-gui.exe` (Windows Phone Metro 4-stage multipage UI + 7-page Guided Wizard + live MB calculator + hideable Output panel, `subsystem=WindowsGui`, 5,349,376 bytes).
- Built `WinPEShell.exe` (`subsystem=WindowsGui`, 240,640 bytes) in pure Win32 GDI (zero OpenGL 2.0 requirement) with offline Windows OS volume & BitLocker detection, `wimlib` deploy/capture command builders, YARA-X/ClamAV/chntpw actions, and async `wpeinit.exe`.

### Phase 3: Verification, Release Staging & Hardening
**Status:** done
- Ran full unit + CLI + GUI test suites (15/15 passed), strict clippy (0 warnings), release builds staged in `G:\WINWORK\WinPERust\bin\`, and verified `PE_SUBSYSTEM` (`WindowsGui` for `winpe-builder-gui.exe` and `WinPEShell.exe`; `Console` for `winpe-cli.exe`). Next optional phase: live ADK/ISO `boot.wim` extraction & QEMU UEFI boot smoke testing when a Windows ISO/ADK is provided.

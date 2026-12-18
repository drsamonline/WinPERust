# WinPERust — Technical Research & Breaking-Point Audit Findings

**Last Updated**: 2026-12-18

---

## Critical Breaking Points Identified & Solved Before Implementation

1. **`eframe`/`egui_glow` OpenGL 2.0 Crash inside WinPE (`BasicDisplay.sys` = OpenGL 1.1 only)**
   - *Cause*: WinPE ships Microsoft Basic Display Adapter (`OpenGL 1.1`), lacking vendor 3D ICD drivers. Stock `eframe` (`glow`) crashes with `OpenGL 2.0+ required`, and `wgpu` WARP can fault under stripped DX12 setups.
   - *Fix*: Split rendering backends:
     * **`winpe-builder-gui.exe`** (Desktop Host): Standard `eframe` Metro UI (`windows_subsystem = "windows"`).
     * **`WinPEShell.exe`** (On-PE Recovery Shell): Pure **CPU software rasterizer (`egui` + `tiny-skia` + `softbuffer` / Win32 GDI)** or direct Win32 GDI — zero OpenGL 2.0+, zero DX12 WARP, zero Mesa 40 MB bloat, works on every PC from legacy VGA to modern UEFI GOP.

2. **Standard ADK `winpe.wim` Lacks Wi-Fi (`wlansvc`) Components**
   - *Cause*: `winpe.wim` strips `wlansvc`, `wlanapi.dll`, and `nwifi` bus components. Injecting Wi-Fi `.inf` drivers alone fails (`wlansvc is not running`).
   - *Fix*: Prefer **`WinRE.wim`** (`install.wim -> \Windows\System32\Recovery\Winre.wim`, which ships `WinPE-WiFi` natively) OR harvest `wlansvc`/`wlanapi`/`wcmsvc`/`wwan` files from matching-build `install.wim` + add **Auto-Export Host Wi-Fi XML Profiles** (`netsh wlan export profile key=clear`) & USB RNDIS tethering fallback.

3. **Default `FBWF` 32 MB Scratch Space Overflow**
   - *Cause*: Default WinPE RAM scratch (`X:\`) is 32 MB. Running `yara-x`, `Hayabusa`, `wimlib` temp files, or extracting ZIPs crashes WinPE with `disk full`.
   - *Fix*: Configure `dism /Set-ScratchSpace:128` (`pe-pure`) / `256`–`512` (`pe-rescue`) and redirect `TEMP`/`TMP` to USB `Y:\Temp` when attached.

4. **Missing `VCRUNTIME140.dll` & Accidental x86 Binaries (`0xc000007b`)**
   - *Cause*: Stripping `SysWOW64` + WinPE's lack of VC++ Redistributables crashes C++ tools (`TestDisk`, `ClamAV`, `Explorer++`, `System Informer`).
   - *Fix*: Compile all Rust targets with **`+crt-static`**, bundle verified x64 `vcruntime140.dll` / `vcruntime140_1.dll` / `msvcp140.dll` / `ucrtbase.dll` when C++ tools are selected, and run a mandatory **PE32+ COFF/Import Auditor (`winpe_dism::audit_pe`)** before staging any file into a `WOW64`-stripped WIM.

5. **`en-US` & `WinSxS` Over-Stripping (`diskpart` / UEFI Boot Glyphs Break)**
   - *Cause*: Deleting `System32\en-US\ulib.dll.mui` makes `diskpart.exe` produce empty output/errors; deleting `\Boot\Fonts\*` breaks UEFI boot progress text.
   - *Fix*: Strip **only non-`en-US`** `.mui` folders and `\boot\`/`\efi\` locale folders; lock `System32\en-US\*.mui` and `\Boot\Fonts\{segmono_boot,segoe_slboot,wgl4_boot}.ttf`.

6. **`winpeshl.ini` Instant-Reboot-On-Exit & Drive-Letter Shifting (`C:` Is Often Not `C:`)**
   - *Cause*: WinPE reboots immediately when `[LaunchApps]` exits, and in WinPE the EFI/Recovery partition often takes `C:\` pushing target Windows to `D:\`/`E:\`.
   - *Fix*: `WinPEShell.exe` runs persistently via `winpeshl.ini` (launching `wpeinit.exe` async internally, offering explicit Reboot/Shutdown/CMD actions) and scans all volumes dynamically for `\Windows\System32\ntoskrnl.exe` + BitLocker state before touching any drive.

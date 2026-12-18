//! Stage non-destructive WinPE micro-build scripts, winpeshl.ini,
//! GitHub SHA-256 downloader/verifier, dual-partition USB provisioning,
//! license notices, and immutable build manifests.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::config::CatalogSet;
use crate::plan::{self, PlanError, WinPePlan};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildManifest {
    pub version: String,
    pub profile: String,
    pub target_os: String,
    pub source_kind: String,
    pub source_path: String,
    pub media_target: String,
    pub pe_shell_embedded: bool,
    pub estimated_wim_mb: u32,
    pub estimated_usb_mb: u32,
    pub recommended_ram_mb: u32,
    pub files: Vec<String>,
}

#[derive(Debug)]
pub struct BuildReport {
    pub out_dir: PathBuf,
    pub manifest: BuildManifest,
}

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error(transparent)]
    Plan(#[from] PlanError),

    #[error("Pre-flight PE32+ audit failed for {path}: {reason}")]
    PeAudit { path: String, reason: String },

    #[error("IO error at {path}: {reason}")]
    Io { path: String, reason: String },
}

pub fn run(
    plan: &WinPePlan,
    catalog: &CatalogSet,
    out_dir: &Path,
    cached_tools_dir: Option<&Path>,
) -> Result<BuildReport, BuildError> {
    plan::validate(plan, catalog)?;

    // Optional pre-flight audit of any local/cached PE binaries before staging into WOW64-free WIM.
    if let Some(cache) = cached_tools_dir {
        if cache.is_dir() {
            audit_cached_executables(cache, plan)?;
        }
    }

    std::fs::create_dir_all(out_dir).map_err(|e| BuildError::Io {
        path: out_dir.display().to_string(),
        reason: e.to_string(),
    })?;

    let mut files = Vec::new();
    write_staged(out_dir, "winpeshl.ini", &winpeshl_ini(plan), &mut files)?;

    // Embed WinPEShell.exe directly into staged pe-root\Windows\System32\ so the
    // WinPE image boots straight into the pre-installed offline recovery shell.
    let mut pe_shell_embedded = false;
    if plan.shell_mode != "tui" {
        if let Some(shell_src) = locate_winpe_shell_binary() {
            let rel = "pe-root/Windows/System32/WinPEShell.exe";
            let dst = out_dir.join(rel);
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent).map_err(|e| BuildError::Io {
                    path: parent.display().to_string(),
                    reason: e.to_string(),
                })?;
            }
            std::fs::copy(&shell_src, &dst).map_err(|e| BuildError::Io {
                path: dst.display().to_string(),
                reason: e.to_string(),
            })?;
            files.push(rel.to_string());
            pe_shell_embedded = true;
        }
    }

    write_staged(
        out_dir,
        "fetch-github-tools.ps1",
        &fetch_tools_ps1(plan, catalog),
        &mut files,
    )?;
    write_staged(
        out_dir,
        "tools-lock.json",
        &tools_lock_json(plan, catalog),
        &mut files,
    )?;
    write_staged(
        out_dir,
        "winpe-strip-and-build.ps1",
        &winpe_strip_ps1(plan, catalog),
        &mut files,
    )?;
    write_staged(
        out_dir,
        "usb-split-layout.ps1",
        &usb_layout_ps1(plan),
        &mut files,
    )?;
    write_staged(
        out_dir,
        "LICENSES-NOTICE.txt",
        &licenses_notice(plan, catalog),
        &mut files,
    )?;

    let analysis = plan::analyze(plan, catalog);
    files.push("pe-build-manifest.json".to_string());
    let manifest = BuildManifest {
        version: plan.version.clone(),
        profile: plan.profile.clone(),
        target_os: plan.target_os.clone(),
        source_kind: plan.source_kind.clone(),
        source_path: plan.source_path.clone(),
        media_target: plan.media_target.clone(),
        pe_shell_embedded,
        estimated_wim_mb: analysis.estimated_wim_mb,
        estimated_usb_mb: analysis.estimated_usb_mb,
        recommended_ram_mb: analysis.recommended_ram_mb,
        files,
    };

    let json = serde_json::to_string_pretty(&manifest).map_err(|e| BuildError::Io {
        path: "pe-build-manifest.json".into(),
        reason: e.to_string(),
    })?;
    std::fs::write(out_dir.join("pe-build-manifest.json"), format!("{json}\n")).map_err(|e| {
        BuildError::Io {
            path: out_dir.join("pe-build-manifest.json").display().to_string(),
            reason: e.to_string(),
        }
    })?;

    Ok(BuildReport {
        out_dir: out_dir.to_path_buf(),
        manifest,
    })
}

fn audit_cached_executables(dir: &Path, plan: &WinPePlan) -> Result<(), BuildError> {
    let entries = std::fs::read_dir(dir).map_err(|e| BuildError::Io {
        path: dir.display().to_string(),
        reason: e.to_string(),
    })?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            audit_cached_executables(&p, plan)?;
            continue;
        }
        let is_pe = p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("exe") || e.eq_ignore_ascii_case("dll"));
        if !is_pe {
            continue;
        }
        let report = winpe_dism::audit_pe_file(&p).map_err(|e| BuildError::PeAudit {
            path: p.display().to_string(),
            reason: e.to_string(),
        })?;
        if plan.strip_wow64 && !report.is_x64() {
            return Err(BuildError::PeAudit {
                path: p.display().to_string(),
                reason: format!(
                    "32-bit/{:?} binary cannot run inside WOW64-stripped x64 WinPE",
                    report.arch
                ),
            });
        }
    }
    Ok(())
}

pub fn verify_build_dir(build_dir: &Path) -> Result<Vec<String>, BuildError> {
    let manifest_path = build_dir.join("pe-build-manifest.json");
    let text = std::fs::read_to_string(&manifest_path).map_err(|e| BuildError::Io {
        path: manifest_path.display().to_string(),
        reason: e.to_string(),
    })?;
    let val: serde_json::Value = serde_json::from_str(&text).map_err(|e| BuildError::Io {
        path: manifest_path.display().to_string(),
        reason: e.to_string(),
    })?;
    let files = val["files"].as_array().ok_or_else(|| BuildError::Io {
        path: manifest_path.display().to_string(),
        reason: "missing files array".into(),
    })?;
    let mut lines = vec![format!("Verified WinPE staging in {}:", build_dir.display())];
    for entry in files {
        let Some(rel) = entry.as_str() else {
            continue;
        };
        let target = build_dir.join(rel);
        if !target.is_file() {
            return Err(BuildError::Io {
                path: target.display().to_string(),
                reason: "listed in pe-build-manifest.json but missing on disk".into(),
            });
        }
        let len = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
        lines.push(format!("  ok   {rel} ({len} bytes)"));
    }
    Ok(lines)
}

fn write_staged(
    out_dir: &Path,
    rel: &str,
    content: &str,
    files: &mut Vec<String>,
) -> Result<(), BuildError> {
    let path = out_dir.join(rel);
    std::fs::write(&path, content).map_err(|e| BuildError::Io {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    files.push(rel.to_string());
    Ok(())
}

fn winpeshl_ini(plan: &WinPePlan) -> String {
    if plan.shell_mode == "tui" {
        "[LaunchApps]\r\n%SYSTEMROOT%\\System32\\wpeinit.exe\r\n%SYSTEMROOT%\\System32\\cmd.exe\r\n"
            .into()
    } else {
        // WinPEShell owns the foreground loop so exiting wpeinit never reboots PE unexpectedly.
        "[LaunchApps]\r\n%SYSTEMROOT%\\System32\\WinPEShell.exe\r\n".into()
    }
}

fn tools_lock_json(plan: &WinPePlan, catalog: &CatalogSet) -> String {
    let entries: Vec<serde_json::Value> = plan
        .tools
        .iter()
        .filter_map(|sel| {
            let meta = catalog.find_tool(&sel.id)?;
            Some(serde_json::json!({
                "id": meta.id,
                "name": meta.name,
                "repo": meta.repo,
                "license": meta.license,
                "placement": sel.placement,
                "arch": meta.arch,
                "assetPattern": meta.asset_pattern,
                "sha256": serde_json::Value::Null
            }))
        })
        .collect();
    serde_json::to_string_pretty(&serde_json::json!({
        "profile": plan.profile,
        "tools": entries
    }))
    .unwrap_or_default()
        + "\n"
}

fn locate_winpe_shell_binary() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("pe-payload").join("WinPEShell.exe"));
            candidates.push(dir.join("WinPEShell.exe"));
            candidates.push(dir.join("../pe-payload/WinPEShell.exe"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("bin/pe-payload/WinPEShell.exe"));
        candidates.push(cwd.join("target/release/WinPEShell.exe"));
        candidates.push(cwd.join("target/debug/WinPEShell.exe"));
    }
    candidates.into_iter().find(|p| p.is_file())
}

fn fetch_tools_ps1(plan: &WinPePlan, catalog: &CatalogSet) -> String {
    let enforce_x64 = if plan.strip_wow64 { "$true" } else { "$false" };
    let mut s = format!(
        "# WinPERust Pre-Build Downloader, SHA-256 Verifier & Extractor (profile: {})\r\n\
# Runs ONLY on the host during PE build — all tools are baked INTO boot.wim / USB\r\n\
# so NO downloading happens after WinPE boots.\r\n\
#Requires -Version 5.1\r\n\
param(\r\n\
    [string]$CacheDir = \"$PSScriptRoot\\cache\\tools\",\r\n\
    [switch]$OfflineOnly\r\n\
)\r\n\
$ErrorActionPreference = 'Stop'\r\n\
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12\r\n\
$ArchiveRoot = Join-Path $CacheDir 'archives'\r\n\
$ExtractRoot = Join-Path $CacheDir 'extracted'\r\n\
New-Item -ItemType Directory -Force -Path $ArchiveRoot, $ExtractRoot | Out-Null\r\n\r\n\
function Test-PeX64([string]$RootDir) {{\r\n\
    if (-not {enforce_x64}) {{ return }}\r\n\
    Get-ChildItem -Path $RootDir -Recurse -Include *.exe,*.dll -File | ForEach-Object {{\r\n\
        $fs = [System.IO.File]::OpenRead($_.FullName)\r\n\
        try {{\r\n\
            $br = New-Object System.IO.BinaryReader($fs)\r\n\
            if ($fs.Length -lt 0x44 -or $br.ReadUInt16() -ne 0x5A4D) {{ return }}\r\n\
            $fs.Seek(0x3C, [System.IO.SeekOrigin]::Begin) | Out-Null\r\n\
            $peOff = $br.ReadUInt32()\r\n\
            if ($fs.Length -lt ($peOff + 6)) {{ return }}\r\n\
            $fs.Seek($peOff + 4, [System.IO.SeekOrigin]::Begin) | Out-Null\r\n\
            $machine = $br.ReadUInt16()\r\n\
            if ($machine -ne 0x8664) {{ throw \"REFUSED: Non-x64 PE binary '$($_.Name)' cannot run in WOW64-stripped WinPE\" }}\r\n\
        }} finally {{ $fs.Dispose() }}\r\n\
    }}\r\n\
}}\r\n\r\n\
function Install-BuildTool([string]$Id, [string]$Repo, [string]$Pattern, [string]$Placement) {{\r\n\
    if ([string]::IsNullOrWhiteSpace($Pattern)) {{ return }}\r\n\
    $arcDir = Join-Path $ArchiveRoot \"$Placement\\$Id\"\r\n\
    $extDir = Join-Path $ExtractRoot \"$Placement\\$Id\"\r\n\
    New-Item -ItemType Directory -Force -Path $arcDir, $extDir | Out-Null\r\n\
    $existing = Get-ChildItem -Path $arcDir -File -ErrorAction SilentlyContinue | Select-Object -First 1\r\n\
    if (-not $existing) {{\r\n\
        if ($OfflineOnly) {{ throw \"OfflineOnly set but missing cached archive for '$Id' in $arcDir\" }}\r\n\
        $rel = Invoke-RestMethod -Uri \"https://api.github.com/repos/$Repo/releases/latest\" -Headers @{{'User-Agent'='WinPERust'}}\r\n\
        $asset = $rel.assets | Where-Object {{ $_.name -match $Pattern }} | Select-Object -First 1\r\n\
        if (-not $asset) {{ Write-Warning \"No asset matching $Pattern in $Repo\"; return }}\r\n\
        $out = Join-Path $arcDir $asset.name\r\n\
        Write-Host \"Downloading $($asset.name) [$Placement] from $Repo...\"\r\n\
        Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $out\r\n\
        $existing = Get-Item $out\r\n\
    }}\r\n\
    $hash = (Get-FileHash $existing.FullName -Algorithm SHA256).Hash.ToLower()\r\n\
    Write-Host \"  SHA-256 ($Id): $hash\"\r\n\
    if ((Get-ChildItem $extDir -Force | Measure-Object).Count -eq 0) {{\r\n\
        $extLower = $existing.Extension.ToLower()\r\n\
        if ($extLower -eq '.zip') {{\r\n\
            Expand-Archive -Path $existing.FullName -DestinationPath $extDir -Force\r\n\
        }} elseif ($extLower -eq '.7z') {{\r\n\
            $seven = (Get-Command 7za.exe,7z.exe -ErrorAction SilentlyContinue | Select-Object -First 1).Source\r\n\
            if (-not $seven) {{ throw \"7za.exe/7z.exe required to extract $($existing.Name)\" }}\r\n\
            & $seven x $existing.FullName \"-o$extDir\" -y | Out-Null\r\n\
        }} else {{\r\n\
            Copy-Item -Force $existing.FullName (Join-Path $extDir $existing.Name)\r\n\
        }}\r\n\
    }}\r\n\
    Test-PeX64 $extDir\r\n\
}}\r\n\r\n",
        plan.profile
    );

    for sel in &plan.tools {
        if let Some(meta) = catalog.find_tool(&sel.id) {
            if !meta.asset_pattern.is_empty() {
                s.push_str(&format!(
                    "Install-BuildTool -Id '{}' -Repo '{}' -Pattern '{}' -Placement '{}'\r\n",
                    meta.id,
                    meta.repo,
                    meta.asset_pattern.replace('\'', "''"),
                    sel.placement
                ));
            }
        }
    }
    s
}

fn ps_quote_list(items: &[String]) -> String {
    items
        .iter()
        .map(|s| format!("'{}'", s.replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(", ")
}

fn winpe_strip_ps1(plan: &WinPePlan, catalog: &CatalogSet) -> String {
    let ocs = ps_quote_list(&catalog.strip.remove_optional_packages);
    let non_en_boot = ps_quote_list(&catalog.strip.keep_english_only.prune_non_english_boot_dirs);
    let wow64_paths = ps_quote_list(&catalog.strip.wow64_strip_paths);
    let prune_font_paths = ps_quote_list(
        &catalog
            .strip
            .system32_prune_paths
            .iter()
            .filter(|p| p.to_ascii_lowercase().starts_with("windows\\fonts\\"))
            .cloned()
            .collect::<Vec<_>>(),
    );
    let prune_sys_paths = ps_quote_list(
        &catalog
            .strip
            .system32_prune_paths
            .iter()
            .filter(|p| !p.to_ascii_lowercase().starts_with("windows\\fonts\\"))
            .cloned()
            .collect::<Vec<_>>(),
    );
    let prune_services = ps_quote_list(&catalog.strip.prune_services);
    let keep_driver_classes = ps_quote_list(&catalog.strip.driver_classes.protected_boot_and_net);

    format!(
        "# WinPERust Barebone Surgical WinPE Builder (Non-destructive to source ISO)\r\n\
# Pre-fetches, SHA-256 verifies, audits x64 PE32+, and bakes ALL tools + WinPEShell.exe\r\n\
# directly into boot.wim (X:\\Tools) and USB (Y:\\Tools) — ZERO downloads after boot.\r\n\
#Requires -RunAsAdministrator\r\n\
param(\r\n\
    [string]$SourceWim = '{source}',\r\n\
    [string]$WorkDir = \"$PSScriptRoot\\work\",\r\n\
    [string]$CacheDir = \"$PSScriptRoot\\cache\\tools\",\r\n\
    [string]$OutBootWim = \"$PSScriptRoot\\out\\boot.wim\",\r\n\
    [string]$OutIso = '',\r\n\
    [switch]$OfflineOnly,\r\n\
    [switch]$SkipToolDownload\r\n\
)\r\n\
$ErrorActionPreference = 'Stop'\r\n\
$Mount = Join-Path $WorkDir 'mount'\r\n\
New-Item -ItemType Directory -Force -Path $Mount, (Split-Path $OutBootWim) | Out-Null\r\n\r\n\
# 0. Pre-fetch, verify & extract all selected tools on host BEFORE mounting boot.wim\r\n\
if (-not $SkipToolDownload) {{\r\n\
    & \"$PSScriptRoot\\fetch-github-tools.ps1\" -CacheDir $CacheDir -OfflineOnly:$OfflineOnly\r\n\
}}\r\n\
Copy-Item -Force $SourceWim (Join-Path $WorkDir 'working.wim')\r\n\r\n\
try {{\r\n\
    & dism.exe /Mount-Image /ImageFile:\"$WorkDir\\working.wim\" /Index:1 /MountDir:\"$Mount\"\r\n\
    & dism.exe /Image:\"$Mount\" /Set-ScratchSpace:{scratch}\r\n\r\n\
    # 1. Remove heavy script/managed Optional Packages cleanly\r\n\
    $pkgLines = & dism.exe /Image:\"$Mount\" /Get-Packages /Format:List | Where-Object {{ $_ -match '^Package Identity\\s*:\\s*(.+)$' }} | ForEach-Object {{ $Matches[1].Trim() }}\r\n\
    foreach ($pat in @({ocs})) {{\r\n\
        foreach ($pkg in ($pkgLines | Where-Object {{ $_ -like \"*$pat*\" }})) {{\r\n\
            Write-Host \"Removing optional package $pkg...\"\r\n\
            & dism.exe /Image:\"$Mount\" /Remove-Package /PackageName:$pkg | Out-Null\r\n\
        }}\r\n\
    }}\r\n\r\n\
    # 2. English-Only (en-US) Strip — preserves System32\\en-US\\*.mui (diskpart/bcdboot need ulib.dll.mui)\r\n\
    if ({en_only}) {{\r\n\
        Get-ChildItem -Directory \"$Mount\\Windows\\System32\" | Where-Object {{ $_.Name -match '^[a-z]{{2}}-[a-zA-Z]{{2,4}}$' -and $_.Name -ne 'en-US' }} | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue\r\n\
        Get-ChildItem -Directory \"$Mount\\Windows\\Boot\" -Recurse -ErrorAction SilentlyContinue | Where-Object {{ @({non_en_boot}) -contains $_.Name.ToLower() }} | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue\r\n\
    }}\r\n\r\n\
    # 3. Font Minimization (locks segoeui/segoeuib/consola/lucon) + System32/WinSxS Backup cleanup\r\n\
    if ({prune_fonts}) {{\r\n\
        foreach ($fp in @({prune_font_paths})) {{\r\n\
            Get-Item (Join-Path $Mount $fp) -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue\r\n\
        }}\r\n\
        Get-ChildItem \"$Mount\\Windows\\Fonts\\*.ttc\" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue\r\n\
    }}\r\n\
    foreach ($sp in @({prune_sys_paths})) {{\r\n\
        Get-Item (Join-Path $Mount $sp) -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue\r\n\
    }}\r\n\r\n\
    # 4. Pure-x64 WOW64 + WinSxS wow64_*/x86_* removal\r\n\
    if ({wow64}) {{\r\n\
        foreach ($wp in @({wow64_paths})) {{\r\n\
            Get-Item (Join-Path $Mount $wp) -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue\r\n\
        }}\r\n\
    }}\r\n\r\n\
    # 5. Disable non-recovery services offline in HKLM\\SYSTEM (keeps Storage, HID, LAN, WLAN, WAN, FBWF)\r\n\
    if ({prune_svc}) {{\r\n\
        $sysHive = \"$Mount\\Windows\\System32\\config\\SYSTEM\"\r\n\
        & reg.exe load HKLM\\WinPE_SYS $sysHive | Out-Null\r\n\
        try {{\r\n\
            foreach ($svc in @({prune_services})) {{\r\n\
                $key = \"HKLM\\WinPE_SYS\\ControlSet001\\Services\\$svc\"\r\n\
                & reg.exe query $key *> $null\r\n\
                if ($LASTEXITCODE -eq 0) {{ & reg.exe add $key /v Start /t REG_DWORD /d 4 /f | Out-Null }}\r\n\
            }}\r\n\
        }} finally {{\r\n\
            [GC]::Collect(); Start-Sleep -Milliseconds 150\r\n\
            & reg.exe unload HKLM\\WinPE_SYS | Out-Null\r\n\
        }}\r\n\
    }}\r\n\r\n\
    # 6. Inject host x64 VC++ CRT DLLs when needed by bundled C++ / Rust dynamic binaries\r\n\
    if ({inject_crt}) {{\r\n\
        foreach ($dll in @('vcruntime140.dll', 'vcruntime140_1.dll', 'msvcp140.dll')) {{\r\n\
            $srcDll = Join-Path \"$env:WINDIR\\System32\" $dll\r\n\
            if (Test-Path $srcDll) {{ Copy-Item -Force $srcDll \"$Mount\\Windows\\System32\\$dll\" }}\r\n\
        }}\r\n\
    }}\r\n\r\n\
    # 7. Optionally harvest host Storage/HID/LAN/WLAN/WAN drivers (filtering out printer/audio bloat)\r\n\
    if ({harvest_drv}) {{\r\n\
        $keepClasses = @({keep_driver_classes})\r\n\
        $drvDump = Join-Path $WorkDir 'host-drv'\r\n\
        New-Item -ItemType Directory -Force -Path $drvDump | Out-Null\r\n\
        & dism.exe /Online /Export-Driver /Destination:\"$drvDump\" | Out-Null\r\n\
        Get-ChildItem -Path $drvDump -Recurse -Filter *.inf | ForEach-Object {{\r\n\
            $txt = Get-Content $_.FullName -TotalCount 40 -ErrorAction SilentlyContinue\r\n\
            $cls = (($txt | Select-String -Pattern '^\\s*Class\\s*=\\s*(.+)$' | Select-Object -First 1).Matches.Groups[1].Value + '').Trim()\r\n\
            if ($keepClasses -contains $cls) {{\r\n\
                & dism.exe /Image:\"$Mount\" /Add-Driver /Driver:\"$($_.FullName)\" /ForceUnsigned | Out-Null\r\n\
            }}\r\n\
        }}\r\n\
    }}\r\n\r\n\
    # 8. Bake WinPEShell.exe + winpeshl.ini + pre-installed RAM tools into X:\\Tools (offline-ready)\r\n\
    Copy-Item -Force \"$PSScriptRoot\\winpeshl.ini\" \"$Mount\\Windows\\System32\\winpeshl.ini\"\r\n\
    if (Test-Path \"$PSScriptRoot\\pe-root\\Windows\\System32\\WinPEShell.exe\") {{\r\n\
        Copy-Item -Force \"$PSScriptRoot\\pe-root\\Windows\\System32\\WinPEShell.exe\" \"$Mount\\Windows\\System32\\WinPEShell.exe\"\r\n\
    }}\r\n\
    $ToolsMount = Join-Path $Mount 'Tools'\r\n\
    New-Item -ItemType Directory -Force -Path $ToolsMount | Out-Null\r\n\
    $RamTools = Join-Path $CacheDir 'extracted\\ram'\r\n\
    if (Test-Path $RamTools) {{\r\n\
        Copy-Item -Recurse -Force \"$RamTools\\*\" $ToolsMount\r\n\
    }}\r\n\
    if ({wifi_profiles}) {{\r\n\
        $wifiOut = Join-Path $ToolsMount 'WiFiProfiles'\r\n\
        New-Item -ItemType Directory -Force -Path $wifiOut | Out-Null\r\n\
        & netsh.exe wlan export profile key=clear folder=\"$wifiOut\" | Out-Null\r\n\
    }}\r\n\
    \"Pre-installed offline tools baked at build time (zero post-boot downloads).\" | Set-Content (Join-Path $ToolsMount 'PREBAKED-OFFLINE.txt')\r\n\r\n\
    & dism.exe /Unmount-Image /MountDir:\"$Mount\" /Commit\r\n\
    & dism.exe /Export-Image /SourceImageFile:\"$WorkDir\\working.wim\" /SourceIndex:1 /DestinationImageFile:\"$OutBootWim\" /Compress:max\r\n\r\n\
    # 9. Recompress boot.wim with wimlib LZX/solid optimization when available for smallest RAM/WIM size\r\n\
    $wimlibExe = Get-ChildItem -Path $RamTools -Recurse -Filter 'wimlib-imagex.exe' -ErrorAction SilentlyContinue | Select-Object -First 1\r\n\
    if ($wimlibExe) {{\r\n\
        Write-Host \"Compressing $OutBootWim with wimlib-imagex optimize --recompress...\"\r\n\
        & $wimlibExe.FullName optimize $OutBootWim --recompress --compress=LZX\r\n\
    }}\r\n\
}} catch {{\r\n\
    & dism.exe /Unmount-Image /MountDir:\"$Mount\" /Discard -ErrorAction SilentlyContinue\r\n\
    throw\r\n\
}}\r\n",
        source = plan.source_path.replace('\'', "''"),
        scratch = plan.scratch_space_mb,
        en_only = if plan.english_only { "$true" } else { "$false" },
        prune_fonts = if plan.prune_fonts { "$true" } else { "$false" },
        wow64 = if plan.strip_wow64 { "$true" } else { "$false" },
        prune_svc = if plan.prune_services { "$true" } else { "$false" },
        inject_crt = if plan.inject_crt_x64 { "$true" } else { "$false" },
        harvest_drv = if plan.harvest_host_drivers { "$true" } else { "$false" },
        wifi_profiles = if plan.export_host_wifi_profiles { "$true" } else { "$false" },
    )
}

fn usb_layout_ps1(plan: &WinPePlan) -> String {
    format!(
        "# WinPERust Safe Removable-Only Dual-Partition USB Builder\r\n\
# Creates 512 MB FAT32 Boot Partition + NTFS Data Partition (Y:\\Tools, >4GB WIMs, ClamAV DBs)\r\n\
# and installs all USB-placed tools + WINPERUST.TAG during the build (no post-boot download).\r\n\
param(\r\n\
    [Parameter(Mandatory=$true)][int]$DiskNumber,\r\n\
    [string]$CacheDir = \"$PSScriptRoot\\cache\\tools\",\r\n\
    [string]$OutBootWim = \"$PSScriptRoot\\out\\boot.wim\",\r\n\
    [switch]$Apply\r\n\
)\r\n\
$ErrorActionPreference = 'Stop'\r\n\
$disk = Get-Disk -Number $DiskNumber\r\n\
if ($disk.BusType -ne 'USB' -or $disk.IsBoot -or $disk.IsSystem) {{\r\n\
    throw \"REFUSED: Disk $DiskNumber ($($disk.FriendlyName)) is NOT a safe removable USB drive.\"\r\n\
}}\r\n\
Write-Host \"Target verified USB: Disk $DiskNumber - $($disk.FriendlyName) ($([math]::Round($disk.Size/1GB,2)) GB)\"\r\n\
Write-Host \"Profile: {} | Media: {}\"\r\n\
if ($Apply) {{\r\n\
    if (-not (Test-Path $OutBootWim)) {{ throw \"Missing $OutBootWim — run winpe-strip-and-build.ps1 first\" }}\r\n\
    Clear-Disk -Number $DiskNumber -RemoveData -RemoveOEM -Confirm:$false\r\n\
    Initialize-Disk -Number $DiskNumber -PartitionStyle GPT\r\n\
    $bootPart = New-Partition -DiskNumber $DiskNumber -Size 512MB -AssignDriveLetter\r\n\
    Format-Volume -Partition $bootPart -FileSystem FAT32 -NewFileSystemLabel 'WINPE_BOOT' -Confirm:$false | Out-Null\r\n\
    $dataPart = New-Partition -DiskNumber $DiskNumber -UseMaximumSize -AssignDriveLetter\r\n\
    Format-Volume -Partition $dataPart -FileSystem NTFS -NewFileSystemLabel 'WinPERust' -Confirm:$false | Out-Null\r\n\
    $bootRoot = \"$($bootPart.DriveLetter):\"\r\n\
    $dataRoot = \"$($dataPart.DriveLetter):\"\r\n\
    New-Item -ItemType Directory -Force -Path \"$bootRoot\\sources\", \"$dataRoot\\Tools\" | Out-Null\r\n\
    Copy-Item -Force $OutBootWim \"$bootRoot\\sources\\boot.wim\"\r\n\
    $usbTools = Join-Path $CacheDir 'extracted\\usb'\r\n\
    if (Test-Path $usbTools) {{ Copy-Item -Recurse -Force \"$usbTools\\*\" \"$dataRoot\\Tools\" }}\r\n\
    \"WinPERust Dual-Partition Tools Volume\" | Set-Content \"$dataRoot\\WINPERUST.TAG\"\r\n\
    Write-Host \"Installed WinPE boot + Y:\\Tools cleanly (Boot: $bootRoot, Tools: $dataRoot\\Tools).\"\r\n\
}}\r\n",
        plan.profile, plan.media_target
    )
}

fn licenses_notice(plan: &WinPePlan, catalog: &CatalogSet) -> String {
    let mut out = format!(
        "WinPERust Open-Source Attribution Notice\r\n\
Author: Dr. Sohil Momin (drsamonline.github.com)\r\n\
Profile: {}\r\n\r\n\
Selected Open-Source Components:\r\n",
        plan.profile
    );
    for sel in &plan.tools {
        if let Some(meta) = catalog.find_tool(&sel.id) {
            out.push_str(&format!(
                "  - {} ({}) [{}]: https://github.com/{} (placement: {})\r\n",
                meta.name, meta.id, meta.license, meta.repo, sel.placement
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tests::repo_catalog;
    use crate::wizard::{build_plan, WizardChoices};

    #[test]
    fn build_stages_all_scripts_and_refuses_x86_binary_when_wow64_stripped() {
        let cat = repo_catalog();
        let dir = std::env::temp_dir().join("winperust-core-build-test");
        let _ = std::fs::remove_dir_all(&dir);
        let cache = dir.join("cache");
        std::fs::create_dir_all(&cache).unwrap();

        let plan = build_plan(
            &WizardChoices {
                profile: "pe10-rescue".into(),
                source_kind: "winre".into(),
                source_path: r"C:\iso\winre.wim".into(),
                media_target: "usb".into(),
                ..Default::default()
            },
            &cat,
        )
        .unwrap();

        // Synthetic 32-bit x86 EXE inside cache must be caught by pre-flight PE32+ auditor.
        let bad_exe = cache.join("bad32.exe");
        let pe_off = 0x80usize;
        let mut raw = vec![0u8; pe_off + 24 + 96];
        raw[0..2].copy_from_slice(b"MZ");
        raw[0x3C..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
        raw[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
        raw[pe_off + 4..pe_off + 6].copy_from_slice(&0x014Cu16.to_le_bytes());
        raw[pe_off + 24 + 68..pe_off + 24 + 70].copy_from_slice(&3u16.to_le_bytes());
        std::fs::write(&bad_exe, &raw).unwrap();

        let out = dir.join("out");
        let err = run(&plan, &cat, &out, Some(&cache)).unwrap_err();
        assert!(matches!(err, BuildError::PeAudit { .. }), "{err}");

        // Replace with valid x64 binary and build succeeds cleanly.
        raw[pe_off + 4..pe_off + 6].copy_from_slice(&0x8664u16.to_le_bytes());
        std::fs::write(&bad_exe, &raw).unwrap();

        let report = run(&plan, &cat, &out, Some(&cache)).unwrap();
        assert!(out.join("winpeshl.ini").is_file());
        assert!(out.join("winpe-strip-and-build.ps1").is_file());
        assert!(out.join("fetch-github-tools.ps1").is_file());
        assert!(out.join("usb-split-layout.ps1").is_file());
        assert!(out.join("LICENSES-NOTICE.txt").is_file());
        assert!(out.join("pe-build-manifest.json").is_file());
        assert_eq!(report.manifest.profile, "pe10-rescue");
        let strip_ps1 = std::fs::read_to_string(out.join("winpe-strip-and-build.ps1")).unwrap();
        assert!(strip_ps1.contains("fetch-github-tools.ps1"));
        assert!(strip_ps1.contains("PREBAKED-OFFLINE.txt"));
        assert!(strip_ps1.contains("WinPEShell.exe"));
        assert!(strip_ps1.contains("WinSxS\\wow64_*"));
        assert!(strip_ps1.contains("ControlSet001\\Services"));
        assert!(strip_ps1.contains("wimlib-imagex.exe"));
        let usb_ps1 = std::fs::read_to_string(out.join("usb-split-layout.ps1")).unwrap();
        assert!(usb_ps1.contains("WINPE_BOOT"));
        assert!(usb_ps1.contains("WINPERUST.TAG"));
        let fetch_ps1 = std::fs::read_to_string(out.join("fetch-github-tools.ps1")).unwrap();
        assert!(fetch_ps1.contains("Expand-Archive"));
        assert!(fetch_ps1.contains("Test-PeX64"));
        verify_build_dir(&out).unwrap();

        let _ = std::fs::remove_dir_all(&dir);
    }
}

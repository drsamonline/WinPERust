//! WinPERust build plan schema, validation, and RAM/WIM size analyzer.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::CatalogSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolSelection {
    pub id: String,
    /// Placement: `"ram"` (`X:\Tools`), `"usb"` (`Y:\Tools`), or `"sidecar"` (Ventoy).
    pub placement: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WinPePlan {
    pub version: String,
    pub profile: String,
    /// `"win10"` or `"win11"` (no Win7 PE).
    pub target_os: String,
    /// `"adk"` | `"iso"` | `"wim"` | `"winre"`
    pub source_kind: String,
    pub source_path: String,
    pub english_only: bool,
    pub strip_wow64: bool,
    pub prune_fonts: bool,
    pub prune_services: bool,
    pub keep_wlan_wan: bool,
    pub inject_crt_x64: bool,
    pub scratch_space_mb: u32,
    /// `"tui"` (`pe-pure`) or `"gui"` (`WinPEShell.exe`)
    pub shell_mode: String,
    pub harvest_host_drivers: bool,
    pub export_host_wifi_profiles: bool,
    /// `"iso"` | `"usb"` | `"ventoy"`
    pub media_target: String,
    pub verify_qemu: bool,
    #[serde(default)]
    pub hybridkit_plan: Option<String>,
    pub tools: Vec<ToolSelection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanAnalysis {
    pub estimated_wim_mb: u32,
    pub estimated_usb_mb: u32,
    pub recommended_ram_mb: u32,
    pub ram_tool_count: usize,
    pub usb_tool_count: usize,
    pub sidecar_count: usize,
    pub warnings: Vec<String>,
}

impl PlanAnalysis {
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![
            format!("estimated boot.wim: ~{} MB", self.estimated_wim_mb),
            format!("estimated USB Y:\\Tools: ~{} MB", self.estimated_usb_mb),
            format!("recommended min RAM: {} MB", self.recommended_ram_mb),
            format!(
                "selected tools: {} RAM, {} USB, {} sidecar",
                self.ram_tool_count, self.usb_tool_count, self.sidecar_count
            ),
        ];
        for w in &self.warnings {
            out.push(format!("warning: {w}"));
        }
        out
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PlanError {
    #[error("cannot read plan {path}: {reason}")]
    Read { path: String, reason: String },

    #[error("cannot write plan {path}: {reason}")]
    Write { path: String, reason: String },

    #[error("plan version {found} does not match catalog {expected}")]
    VersionMismatch { found: String, expected: String },

    #[error("unsupported target OS '{0}' (only win10 and win11 supported)")]
    UnsupportedOs(String),

    #[error("unknown profile '{0}'")]
    UnknownProfile(String),

    #[error("unknown tool '{0}'")]
    UnknownTool(String),

    #[error("Refused: {0}")]
    Refused(String),
}

impl PlanError {
    pub fn is_refusal(&self) -> bool {
        matches!(self, PlanError::Refused(_))
    }
}

pub fn read_plan(path: &str) -> Result<WinPePlan, PlanError> {
    let raw = std::fs::read_to_string(path).map_err(|e| PlanError::Read {
        path: path.to_string(),
        reason: e.to_string(),
    })?;
    serde_json::from_str(&raw).map_err(|e| PlanError::Read {
        path: path.to_string(),
        reason: e.to_string(),
    })
}

pub fn write_plan(plan: &WinPePlan, path: &str) -> Result<(), PlanError> {
    let parent = Path::new(path).parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(dir) = parent {
        std::fs::create_dir_all(dir).map_err(|e| PlanError::Write {
            path: path.to_string(),
            reason: e.to_string(),
        })?;
    }
    let json = serde_json::to_string_pretty(plan).map_err(|e| PlanError::Write {
        path: path.to_string(),
        reason: e.to_string(),
    })?;
    std::fs::write(path, format!("{json}\n")).map_err(|e| PlanError::Write {
        path: path.to_string(),
        reason: e.to_string(),
    })
}

pub fn validate(plan: &WinPePlan, catalog: &CatalogSet) -> Result<(), PlanError> {
    if plan.version != catalog.schema_version {
        return Err(PlanError::VersionMismatch {
            found: plan.version.clone(),
            expected: catalog.schema_version.clone(),
        });
    }
    if !matches!(plan.target_os.as_str(), "win10" | "win11") {
        return Err(PlanError::UnsupportedOs(plan.target_os.clone()));
    }
    if catalog.find_profile(&plan.profile).is_none() {
        return Err(PlanError::UnknownProfile(plan.profile.clone()));
    }
    if plan.source_path.trim().is_empty() {
        return Err(PlanError::Refused("source_path is empty".into()));
    }
    if !matches!(
        plan.source_kind.as_str(),
        "adk" | "iso" | "wim" | "winre"
    ) {
        return Err(PlanError::Refused(format!(
            "source_kind must be adk, iso, wim, or winre: {}",
            plan.source_kind
        )));
    }
    if !matches!(plan.media_target.as_str(), "iso" | "usb" | "ventoy") {
        return Err(PlanError::Refused(format!(
            "media_target must be iso, usb, or ventoy: {}",
            plan.media_target
        )));
    }
    if plan.scratch_space_mb < 64 {
        return Err(PlanError::Refused(format!(
            "FBWF scratch_space_mb ({}) must be >= 64 MB to avoid WinPE X:\\ overflow",
            plan.scratch_space_mb
        )));
    }
    for sel in &plan.tools {
        let Some(meta) = catalog.find_tool(&sel.id) else {
            return Err(PlanError::UnknownTool(sel.id.clone()));
        };
        if !matches!(sel.placement.as_str(), "ram" | "usb" | "sidecar") {
            return Err(PlanError::Refused(format!(
                "invalid tool placement '{}' for {}",
                sel.placement, sel.id
            )));
        }
        if plan.strip_wow64 && meta.arch != "x64" {
            return Err(PlanError::Refused(format!(
                "WOW64 is stripped, so non-x64 tool {} cannot be included",
                sel.id
            )));
        }
    }
    Ok(())
}

pub fn analyze(plan: &WinPePlan, catalog: &CatalogSet) -> PlanAnalysis {
    let base_wim = match (plan.target_os.as_str(), plan.shell_mode.as_str()) {
        ("win11", "tui") => 100u32,
        ("win11", _) => 130,
        (_, "tui") => 82,
        _ => 112,
    };

    // Account for unchecked micro strips if user disabled them.
    let mut strip_penalty = 0u32;
    if !plan.english_only {
        strip_penalty += 25;
    }
    if !plan.strip_wow64 {
        strip_penalty += 45;
    }
    if !plan.prune_fonts {
        strip_penalty += 65;
    }
    if !plan.prune_services {
        strip_penalty += 12;
    }
    if plan.inject_crt_x64 {
        strip_penalty += 2;
    }

    let mut ram_tools_wim = 0u32;
    let mut usb_mb = 0u32;
    let mut ram_count = 0usize;
    let mut usb_count = 0usize;
    let mut sidecar_count = 0usize;
    let mut needs_cpp_crt_in_ram = false;
    let mut has_clamav = false;

    for sel in &plan.tools {
        let Some(meta) = catalog.find_tool(&sel.id) else {
            continue;
        };
        if sel.id == "clamav" {
            has_clamav = true;
        }
        match sel.placement.as_str() {
            "ram" => {
                ram_count += 1;
                ram_tools_wim += if meta.wim_mb > 0 {
                    meta.wim_mb
                } else {
                    (meta.raw_mb * 45 / 100).max(1)
                };
                if meta.tech == "cpp" {
                    needs_cpp_crt_in_ram = true;
                }
            }
            "usb" => {
                usb_count += 1;
                usb_mb += meta.raw_mb;
            }
            "sidecar" => {
                sidecar_count += 1;
                usb_mb += meta.raw_mb;
            }
            _ => {}
        }
    }

    let estimated_wim_mb = base_wim + strip_penalty + ram_tools_wim;
    let working_ram = if has_clamav { 450 } else { 180 };
    let recommended_ram_mb = (estimated_wim_mb * 2) + plan.scratch_space_mb + working_ram;

    let mut warnings = Vec::new();
    if needs_cpp_crt_in_ram && !plan.inject_crt_x64 {
        warnings.push(
            "RAM-embedded C++ tools selected without inject_crt_x64; vcruntime140.dll may be missing in stripped WinPE."
                .into(),
        );
    }
    if plan.source_kind == "adk" && plan.keep_wlan_wan {
        warnings.push(
            "Stock ADK winpe.wim omits wlansvc; build script will prompt/merge Wi-Fi binaries from WinRE.wim or install.wim if available."
                .into(),
        );
    }
    if estimated_wim_mb > 320 {
        warnings.push(format!(
            "boot.wim is ~{estimated_wim_mb} MB; move bulky tools or ClamAV DBs to USB (Y:\\Tools) to boot cleanly on 1 GB RAM PCs."
        ));
    }

    PlanAnalysis {
        estimated_wim_mb,
        estimated_usb_mb: usb_mb,
        recommended_ram_mb,
        ram_tool_count: ram_count,
        usb_tool_count: usb_count,
        sidecar_count,
        warnings,
    }
}

pub fn summary_lines(plan: &WinPePlan, catalog: &CatalogSet) -> Vec<String> {
    let mut by_place: BTreeMap<&str, usize> = BTreeMap::new();
    for t in &plan.tools {
        *by_place.entry(t.placement.as_str()).or_default() += 1;
    }
    let mut lines = vec![
        format!("profile: {}", plan.profile),
        format!("target os: {} x64 (en-US only: {})", plan.target_os, plan.english_only),
        format!("source ({}): {}", plan.source_kind, plan.source_path),
        format!(
            "strip options: wow64={}, fonts={}, services={}, wlan_wan={}, crt_x64={}, scratch={} MB",
            plan.strip_wow64,
            plan.prune_fonts,
            plan.prune_services,
            plan.keep_wlan_wan,
            plan.inject_crt_x64,
            plan.scratch_space_mb
        ),
        format!(
            "media: {} | shell: {} | qemu check: {}",
            plan.media_target, plan.shell_mode, plan.verify_qemu
        ),
        format!(
            "tools: {} RAM, {} USB, {} sidecar",
            by_place.get("ram").copied().unwrap_or(0),
            by_place.get("usb").copied().unwrap_or(0),
            by_place.get("sidecar").copied().unwrap_or(0)
        ),
    ];
    if let Some(hk) = &plan.hybridkit_plan {
        lines.push(format!("hybridkit deploy handoff: {hk}"));
    }
    lines.extend(analyze(plan, catalog).lines());
    lines
}

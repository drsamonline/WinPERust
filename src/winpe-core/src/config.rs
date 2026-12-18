//! WinPERust catalog loader & strict safety invariant validator.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct CatalogRoot {
    pub path: PathBuf,
}

impl CatalogRoot {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn discover() -> Option<Self> {
        if let Some(env_dir) = std::env::var_os("WINPERUST_CATALOG") {
            let p = PathBuf::from(env_dir);
            if p.join("profiles.json").is_file() {
                return Some(Self::new(p));
            }
        }
        if let Ok(exe) = std::env::current_exe() {
            for anc in exe.ancestors() {
                let candidate = anc.join("catalog");
                if candidate.join("profiles.json").is_file() {
                    return Some(Self::new(candidate));
                }
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            for anc in cwd.ancestors() {
                let candidate = anc.join("catalog");
                if candidate.join("profiles.json").is_file() {
                    return Some(Self::new(candidate));
                }
            }
        }
        None
    }

    pub fn load(&self) -> Result<CatalogSet, CatalogError> {
        let profiles: ProfilesFile = self.read_json("profiles.json")?;
        let tools: ToolsFile = self.read_json("tools.json")?;
        let strip: StripRules = self.read_json("strip-rules.json")?;

        if profiles.schema_version != tools.schema_version
            || profiles.schema_version != strip.schema_version
        {
            return Err(CatalogError::Invariant(
                "schemaVersion mismatch across catalog/*.json".into(),
            ));
        }

        let set = CatalogSet {
            root: self.path.clone(),
            schema_version: profiles.schema_version.to_string(),
            profiles: profiles.profiles,
            tools: tools.tools,
            strip,
        };
        set.validate()?;
        Ok(set)
    }

    fn read_json<T: for<'de> Deserialize<'de>>(&self, name: &str) -> Result<T, CatalogError> {
        let full = self.path.join(name);
        let raw = std::fs::read_to_string(&full).map_err(|e| CatalogError::Missing {
            file: format!("{}: {e}", full.display()),
        })?;
        serde_json::from_str(&raw).map_err(|e| CatalogError::Parse {
            file: name.to_string(),
            reason: e.to_string(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct CatalogSet {
    pub root: PathBuf,
    pub schema_version: String,
    pub profiles: Vec<PeProfile>,
    pub tools: Vec<PeTool>,
    pub strip: StripRules,
}

impl CatalogSet {
    pub fn find_profile(&self, id: &str) -> Option<&PeProfile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn find_tool(&self, id: &str) -> Option<&PeTool> {
        self.tools.iter().find(|t| t.id == id)
    }

    /// Enforce safety & consistency invariants across profiles, tools, and strip rules.
    pub fn validate(&self) -> Result<(), CatalogError> {
        let mut tool_ids = HashSet::new();
        for tool in &self.tools {
            if !tool_ids.insert(tool.id.as_str()) {
                return Err(CatalogError::Invariant(format!(
                    "duplicate tool id in tools.json: {}",
                    tool.id
                )));
            }
            if !matches!(
                tool.placement.as_str(),
                "ram" | "usb" | "sidecar"
            ) {
                return Err(CatalogError::Invariant(format!(
                    "invalid placement '{}' for tool {}",
                    tool.placement, tool.id
                )));
            }
            if tool.license.trim().is_empty() {
                return Err(CatalogError::Invariant(format!(
                    "missing OSS license on tool {}",
                    tool.id
                )));
            }
        }

        let mut profile_ids = HashSet::new();
        for prof in &self.profiles {
            if !profile_ids.insert(prof.id.as_str()) {
                return Err(CatalogError::Invariant(format!(
                    "duplicate profile id: {}",
                    prof.id
                )));
            }
            if !matches!(prof.target_os.as_str(), "win10" | "win11") {
                return Err(CatalogError::Invariant(format!(
                    "profile {} targets unsupported OS '{}' (Win10/Win11 only)",
                    prof.id, prof.target_os
                )));
            }
            for tool_id in &prof.default_tools {
                let Some(tool) = self.find_tool(tool_id) else {
                    return Err(CatalogError::Invariant(format!(
                        "profile {} references unknown tool '{}'",
                        prof.id, tool_id
                    )));
                };
                if prof.strip_wow64 && tool.arch != "x64" {
                    return Err(CatalogError::Invariant(format!(
                        "profile {} strips WOW64 but includes non-x64 tool {}",
                        prof.id, tool_id
                    )));
                }
            }
        }

        // Protected boot binaries can never appear in prune paths.
        for boot_bin in &self.strip.protected_boot_binaries {
            let lower = boot_bin.to_ascii_lowercase();
            for prune in &self.strip.system32_prune_paths {
                if prune.to_ascii_lowercase().contains(&lower) {
                    return Err(CatalogError::Invariant(format!(
                        "system32PrunePaths cannot contain protected binary {boot_bin}"
                    )));
                }
            }
        }

        // Protected services cannot appear in pruneServices.
        for svc in &self.strip.keep_services {
            if self
                .strip
                .prune_services
                .iter()
                .any(|p| p.eq_ignore_ascii_case(svc))
            {
                return Err(CatalogError::Invariant(format!(
                    "service {svc} appears in both keepServices and pruneServices"
                )));
            }
        }

        // Protected driver classes (including LAN, WLAN, WAN, HID, Storage) cannot be pruned.
        for class in &self.strip.driver_classes.protected_boot_and_net {
            if self
                .strip
                .driver_classes
                .prune_non_recovery
                .iter()
                .any(|p| p.eq_ignore_ascii_case(class))
            {
                return Err(CatalogError::Invariant(format!(
                    "driver class {class} appears in both protectedBootAndNet and pruneNonRecovery"
                )));
            }
        }

        Ok(())
    }

    /// Classify a Windows `.inf` `[Version] Class=` string cleanly.
    pub fn classify_driver_class(&self, class_name: &str) -> DriverVerdict {
        if class_name.trim().is_empty() {
            return DriverVerdict::Unknown;
        }
        if self
            .strip
            .driver_classes
            .protected_boot_and_net
            .iter()
            .any(|c| c.eq_ignore_ascii_case(class_name))
        {
            DriverVerdict::KeepEssential
        } else if self
            .strip
            .driver_classes
            .prune_non_recovery
            .iter()
            .any(|c| c.eq_ignore_ascii_case(class_name))
        {
            DriverVerdict::PruneBloat
        } else {
            DriverVerdict::Unknown
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverVerdict {
    KeepEssential,
    PruneBloat,
    Unknown,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfilesFile {
    schema_version: u32,
    profiles: Vec<PeProfile>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToolsFile {
    schema_version: u32,
    tools: Vec<PeTool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeProfile {
    pub id: String,
    pub name: String,
    pub target_os: String,
    pub estimated_wim_mb: u32,
    pub min_ram_mb: u32,
    pub scratch_space_mb: u32,
    pub shell_mode: String,
    pub english_only: bool,
    pub strip_wow64: bool,
    pub prune_fonts: bool,
    pub prune_services: bool,
    pub keep_wlan_wan: bool,
    pub inject_crt_x64: bool,
    pub default_tools: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeTool {
    pub id: String,
    pub name: String,
    pub category: String,
    pub repo: String,
    pub license: String,
    pub tech: String,
    pub placement: String,
    pub raw_mb: u32,
    pub wim_mb: u32,
    pub core_pure: bool,
    pub arch: String,
    #[serde(default)]
    pub asset_pattern: String,
    #[serde(default)]
    pub replaces: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StripRules {
    pub schema_version: u32,
    pub protected_boot_binaries: Vec<String>,
    pub remove_optional_packages: Vec<String>,
    pub keep_english_only: EnglishOnlyRules,
    pub wow64_strip_paths: Vec<String>,
    pub system32_prune_paths: Vec<String>,
    pub keep_services: Vec<String>,
    pub prune_services: Vec<String>,
    pub driver_classes: DriverClassRules,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnglishOnlyRules {
    pub allowed_locale: String,
    pub protected_boot_fonts: Vec<String>,
    pub protected_ui_fonts: Vec<String>,
    pub prune_non_english_boot_dirs: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverClassRules {
    pub protected_boot_and_net: Vec<String>,
    pub prune_non_recovery: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("Missing catalog file: {file}")]
    Missing { file: String },

    #[error("Catalog JSON error in {file}: {reason}")]
    Parse { file: String, reason: String },

    #[error("Catalog rule invariant failed: {0}")]
    Invariant(String),
}

/// Inspect an `.inf` file on disk and classify it using the loaded driver rules.
pub fn classify_inf_file(path: &Path, catalog: &CatalogSet) -> Result<DriverVerdict, String> {
    let info = winpe_dism::inspect_inf_file(path).map_err(|e| e.to_string())?;
    Ok(catalog.classify_driver_class(&info.class_name))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn repo_catalog() -> CatalogSet {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog");
        CatalogRoot::new(root).load().expect("catalog must load")
    }

    #[test]
    fn loads_and_validates_all_profiles_tools_and_strip_rules() {
        let set = repo_catalog();
        assert_eq!(set.profiles.len(), 6);
        assert!(set.tools.len() >= 40);
        assert!(set.find_profile("pe10-pure").is_some());
        assert!(set.find_profile("pe11-pure").is_some());
        assert!(set.find_profile("pe10-rescue").is_some());
        assert!(set.find_profile("pe-universal-usb").is_some());
        assert_eq!(set.classify_driver_class("Net"), DriverVerdict::KeepEssential);
        assert_eq!(set.classify_driver_class("SCSIAdapter"), DriverVerdict::KeepEssential);
        assert_eq!(set.classify_driver_class("HIDClass"), DriverVerdict::KeepEssential);
        assert_eq!(set.classify_driver_class("Printer"), DriverVerdict::PruneBloat);
        assert_eq!(set.classify_driver_class("MEDIA"), DriverVerdict::PruneBloat);
    }

    #[test]
    fn refuses_overlapping_keep_and_prune_rules() {
        let mut set = repo_catalog();
        set.strip.prune_services.push("wlansvc".to_string());
        assert!(set.validate().is_err());
    }
}

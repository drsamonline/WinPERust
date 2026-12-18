//! Turn wizard choices and selected WinPE profile into a validated `WinPePlan`.

use crate::config::CatalogSet;
use crate::plan::{ToolSelection, WinPePlan};

pub const SOURCE_KINDS: [&str; 4] = ["adk", "iso", "wim", "winre"];
pub const TARGET_OS: [&str; 2] = ["win10", "win11"];
pub const MEDIA_TARGETS: [&str; 3] = ["iso", "usb", "ventoy"];

#[derive(Debug, Clone, Default)]
pub struct WizardChoices {
    pub profile: String,
    pub target_os: Option<String>,
    pub source_kind: String,
    pub source_path: String,
    pub media_target: String,
    pub english_only: Option<bool>,
    pub strip_wow64: Option<bool>,
    pub prune_fonts: Option<bool>,
    pub prune_services: Option<bool>,
    pub keep_wlan_wan: Option<bool>,
    pub inject_crt_x64: Option<bool>,
    pub scratch_space_mb: Option<u32>,
    pub harvest_host_drivers: bool,
    pub export_host_wifi_profiles: bool,
    pub verify_qemu: bool,
    pub hybridkit_plan: Option<String>,
    /// Explicit tool overrides (`None` uses profile defaults).
    pub tools: Option<Vec<ToolSelection>>,
}

pub fn build_plan(choices: &WizardChoices, catalog: &CatalogSet) -> Result<WinPePlan, String> {
    let profile_id = if choices.profile.trim().is_empty() {
        "pe10-rescue"
    } else {
        choices.profile.as_str()
    };
    let Some(prof) = catalog.find_profile(profile_id) else {
        return Err(format!("unknown WinPE profile: {profile_id}"));
    };

    let media = if choices.media_target.trim().is_empty() {
        if profile_id == "pe-universal-usb" {
            "usb"
        } else {
            "iso"
        }
    } else {
        choices.media_target.as_str()
    };

    let tools: Vec<ToolSelection> = match &choices.tools {
        Some(custom) => custom.clone(),
        None => prof
            .default_tools
            .iter()
            .filter_map(|id| catalog.find_tool(id))
            .map(|meta| ToolSelection {
                id: meta.id.clone(),
                placement: meta.placement.clone(),
            })
            .collect(),
    };

    Ok(WinPePlan {
        version: catalog.schema_version.clone(),
        profile: prof.id.clone(),
        target_os: choices
            .target_os
            .clone()
            .unwrap_or_else(|| prof.target_os.clone()),
        source_kind: if choices.source_kind.trim().is_empty() {
            "winre".to_string()
        } else {
            choices.source_kind.clone()
        },
        source_path: choices.source_path.trim().to_string(),
        english_only: choices.english_only.unwrap_or(prof.english_only),
        strip_wow64: choices.strip_wow64.unwrap_or(prof.strip_wow64),
        prune_fonts: choices.prune_fonts.unwrap_or(prof.prune_fonts),
        prune_services: choices.prune_services.unwrap_or(prof.prune_services),
        keep_wlan_wan: choices.keep_wlan_wan.unwrap_or(prof.keep_wlan_wan),
        inject_crt_x64: choices.inject_crt_x64.unwrap_or(prof.inject_crt_x64),
        scratch_space_mb: choices.scratch_space_mb.unwrap_or(prof.scratch_space_mb),
        shell_mode: prof.shell_mode.clone(),
        harvest_host_drivers: choices.harvest_host_drivers,
        export_host_wifi_profiles: choices.export_host_wifi_profiles,
        media_target: media.to_string(),
        verify_qemu: choices.verify_qemu,
        hybridkit_plan: choices.hybridkit_plan.clone(),
        tools,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tests::repo_catalog;
    use crate::plan::{analyze, validate};

    #[test]
    fn all_profiles_produce_valid_plans_with_realistic_micro_sizes() {
        let cat = repo_catalog();
        for prof in &cat.profiles {
            let plan = build_plan(
                &WizardChoices {
                    profile: prof.id.clone(),
                    source_kind: "winre".into(),
                    source_path: r"C:\iso\install.wim".into(),
                    media_target: if prof.id == "pe-universal-usb" {
                        "usb".into()
                    } else {
                        "iso".into()
                    },
                    ..Default::default()
                },
                &cat,
            )
            .unwrap();
            validate(&plan, &cat).unwrap();
            let metrics = analyze(&plan, &cat);
            if prof.id == "pe10-pure" {
                assert!(
                    metrics.estimated_wim_mb <= 110,
                    "pe10-pure too large: {}",
                    metrics.estimated_wim_mb
                );
            }
            if prof.id == "pe-universal-usb" {
                assert!(metrics.usb_tool_count >= 5);
                assert!(metrics.estimated_wim_mb <= 190);
            }
        }
    }
}

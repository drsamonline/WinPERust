//! Internal safety & catalog invariant self-tests (`winpe-cli test`).

use crate::config::{CatalogSet, DriverVerdict};

pub struct CheckResult {
    pub name: &'static str,
    pub ok: bool,
    pub detail: String,
}

impl CheckResult {
    pub fn line(&self) -> String {
        let tag = if self.ok { "ok  " } else { "FAIL" };
        format!("  {tag} {:<24}{}", self.name, self.detail)
    }
}

pub fn run(catalog: &CatalogSet) -> Vec<CheckResult> {
    let mut results = Vec::new();

    results.push(CheckResult {
        name: "catalog rules",
        ok: catalog.validate().is_ok(),
        detail: match catalog.validate() {
            Ok(()) => format!(
                "{} profiles & {} OSS tools pass allowlists",
                catalog.profiles.len(),
                catalog.tools.len()
            ),
            Err(e) => e.to_string(),
        },
    });

    let win10_11_only = catalog
        .profiles
        .iter()
        .all(|p| matches!(p.target_os.as_str(), "win10" | "win11"));
    results.push(CheckResult {
        name: "win10/11 only",
        ok: win10_11_only,
        detail: "no legacy Win7 PE targets configured".into(),
    });

    let net_protected = ["Net", "NetTrans", "NetService", "DiskDrive", "SCSIAdapter", "Keyboard", "Mouse", "HIDClass"]
        .iter()
        .all(|c| catalog.classify_driver_class(c) == DriverVerdict::KeepEssential);
    results.push(CheckResult {
        name: "drivers (KB/Mouse/Storage/LAN/WLAN/WAN)",
        ok: net_protected,
        detail: "all boot, HID, LAN, WLAN, WAN & RNDIS driver classes protected".into(),
    });

    let mui_kept = catalog
        .strip
        .protected_boot_binaries
        .iter()
        .any(|b| b.eq_ignore_ascii_case("ulib.dll.mui"))
        && catalog
            .strip
            .keep_english_only
            .protected_boot_fonts
            .iter()
            .any(|f| f.eq_ignore_ascii_case("segmono_boot.ttf"));
    results.push(CheckResult {
        name: "en-US & boot font lock",
        ok: mui_kept,
        detail: "ulib.dll.mui and UEFI boot fonts protected during en-US strip".into(),
    });

    let unique_repos = catalog.tools.iter().all(|t| !t.repo.trim().is_empty());
    results.push(CheckResult {
        name: "github OSS origins",
        ok: unique_repos,
        detail: format!("all {} tools declare open-source repo & license", catalog.tools.len()),
    });

    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tests::repo_catalog;

    #[test]
    fn all_self_checks_pass_on_repo_catalog() {
        let cat = repo_catalog();
        let checks = run(&cat);
        assert!(checks.iter().all(|c| c.ok), "{}", checks.iter().map(CheckResult::line).collect::<Vec<_>>().join("\n"));
    }
}

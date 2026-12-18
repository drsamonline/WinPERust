//! Host readiness diagnostics: ADK WinPE, DISM, wimlib, oscdimg, QEMU, MSVC, Cargo.

use std::path::PathBuf;
use std::process::Command;

use crate::config::CatalogSet;

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub name: &'static str,
    pub ok: bool,
    pub detail: String,
}

impl Diagnostic {
    pub fn line(&self) -> String {
        let mark = if self.ok { "ok  " } else { "WARN" };
        format!("  {mark} {:<15}{}", self.name, self.detail)
    }
}

fn find_on_path(bin: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|dir| dir.join(bin))
            .find(|p| p.is_file())
    })
}

fn first_existing(candidates: &[&str]) -> Option<PathBuf> {
    candidates.iter().map(PathBuf::from).find(|p| p.is_file())
}

pub fn run(catalog: Option<&CatalogSet>) -> Vec<Diagnostic> {
    let mut list = Vec::new();

    if let Some(cat) = catalog {
        list.push(Diagnostic {
            name: "catalog",
            ok: true,
            detail: format!(
                "{} ({} profiles, {} tools)",
                cat.root.display(),
                cat.profiles.len(),
                cat.tools.len()
            ),
        });
    } else {
        list.push(Diagnostic {
            name: "catalog",
            ok: false,
            detail: "catalog folder not found".into(),
        });
    }

    let dism = winpe_dism::host_status();
    list.push(Diagnostic {
        name: "dism",
        ok: dism.available,
        detail: dism
            .dism_path
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "dism.exe not found".into()),
    });

    let adk_winpe = first_existing(&[
        r"C:\Program Files (x86)\Windows Kits\10\Assessment and Deployment Kit\Windows Preinstallation Environment\amd64\en-us\winpe.wim",
        r"C:\Program Files\Windows Kits\10\Assessment and Deployment Kit\Windows Preinstallation Environment\amd64\en-us\winpe.wim",
    ]);
    list.push(Diagnostic {
        name: "adk winpe",
        ok: adk_winpe.is_some(),
        detail: adk_winpe
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "optional (can also pull boot.wim/Winre.wim from Windows ISO)".into()),
    });

    let oscdimg = first_existing(&[
        r"C:\Program Files (x86)\Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe",
    ])
    .or_else(|| find_on_path("oscdimg.exe"))
    .or_else(|| find_on_path("xorriso.exe"));
    list.push(Diagnostic {
        name: "iso creator",
        ok: oscdimg.is_some(),
        detail: oscdimg
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "not found (oscdimg.exe or xorriso.exe recommended for ISO)".into()),
    });

    let wimlib = find_on_path("wimlib-imagex.exe");
    list.push(Diagnostic {
        name: "wimlib",
        ok: wimlib.is_some(),
        detail: wimlib
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "auto-downloaded during WinPE build from ebiggers/wimlib".into()),
    });

    let qemu = first_existing(&[r"C:\Program Files\qemu\qemu-system-x86_64.exe"])
        .or_else(|| find_on_path("qemu-system-x86_64.exe"));
    list.push(Diagnostic {
        name: "qemu",
        ok: qemu.is_some(),
        detail: qemu
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "optional (for --verify-qemu UEFI boot smoke check)".into()),
    });

    let rustc_v = Command::new("rustc")
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    list.push(Diagnostic {
        name: "rustc",
        ok: rustc_v.is_some(),
        detail: rustc_v.unwrap_or_else(|| "rustc missing from PATH".into()),
    });

    list
}

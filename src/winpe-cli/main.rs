//! WinPERust CLI entrypoint.

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use winpe_core as core;

const EXIT_FAILURE: u8 = 1;
const EXIT_USAGE: u8 = 2;
const EXIT_INPUT: u8 = 3;
const EXIT_REFUSED: u8 = 7;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        return ExitCode::SUCCESS;
    }

    match args[1].as_str() {
        "--help" | "-h" | "help" => {
            print_usage();
            ExitCode::SUCCESS
        }
        "--version" | "-v" | "version" => {
            println!(
                "{} {} — by {} ({})",
                core::tool_name(),
                core::tool_version(),
                core::tool_author(),
                core::tool_website_display()
            );
            ExitCode::SUCCESS
        }
        "doctor" => cmd_doctor(),
        "test" => cmd_test(),
        "list" => cmd_list(&args[2..]),
        "info" => cmd_info(&args[2..]),
        "audit-pe" => cmd_audit_pe(&args[2..]),
        "audit-inf" => cmd_audit_inf(&args[2..]),
        "wizard" => cmd_wizard(&args[2..]),
        "plan" => cmd_plan(&args[2..]),
        "build" => cmd_build(&args[2..]),
        other => {
            eprintln!("Unknown command: {other}");
            print_usage();
            ExitCode::from(EXIT_USAGE)
        }
    }
}

fn print_usage() {
    println!(
        "{} {} — by {} ({})",
        core::tool_name(),
        core::tool_version(),
        core::tool_author(),
        core::tool_website_display()
    );
    println!("Micro Win10/11 PE + Rust Recovery & Deployment Disk Builder");
    println!("Commands:");
    println!("  doctor                 - check DISM, ADK WinPE, wimlib, oscdimg, QEMU, rustc");
    println!("  test                   - verify catalog safety invariants & boot allowlists");
    println!("  list [profiles|tools]  - list micro PE profiles and GitHub/Rust OSS tools");
    println!("  info <boot.wim|esd>    - read offline WIM/ESD XML editions");
    println!("  audit-pe <exe|dll>     - check x64 PE32+ compatibility & CRT DLL deps");
    println!("  audit-inf <file.inf>   - classify Windows driver INF (Storage/HID/LAN/WLAN/WAN vs bloat)");
    println!("  wizard [flags]         - build a validated WinPePlan JSON");
    println!("  plan <plan.json>       - validate and estimate boot.wim MB & min RAM");
    println!("  build <plan.json>      - stage non-destructive strip/build/USB/SHA-256 scripts");
}

fn load_catalog() -> Result<core::config::CatalogSet, ExitCode> {
    let Some(root) = core::config::CatalogRoot::discover() else {
        eprintln!("WinPERust: cannot find catalog folder; set WINPERUST_CATALOG");
        return Err(ExitCode::from(EXIT_FAILURE));
    };
    root.load().map_err(|e| {
        eprintln!("WinPERust: {e}");
        ExitCode::from(EXIT_FAILURE)
    })
}

fn cmd_doctor() -> ExitCode {
    let cat = core::config::CatalogRoot::discover().and_then(|r| r.load().ok());
    println!("WinPERust: host diagnostics");
    for d in core::doctor::run(cat.as_ref()) {
        println!("{}", d.line());
    }
    ExitCode::SUCCESS
}

fn cmd_test() -> ExitCode {
    let cat = match load_catalog() {
        Ok(c) => c,
        Err(code) => return code,
    };
    let checks = core::selftest::run(&cat);
    let mut failed = 0;
    for c in &checks {
        println!("{}", c.line());
        if !c.ok {
            failed += 1;
        }
    }
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(EXIT_FAILURE)
    }
}

fn cmd_list(args: &[String]) -> ExitCode {
    let section = args.first().map(String::as_str).unwrap_or("all");
    if !matches!(section, "all" | "profiles" | "tools") {
        eprintln!("Usage: winpe-cli list [all|profiles|tools]");
        return ExitCode::from(EXIT_USAGE);
    }
    let cat = match load_catalog() {
        Ok(c) => c,
        Err(code) => return code,
    };

    if section == "all" || section == "profiles" {
        println!("profiles ({}):", cat.profiles.len());
        for p in &cat.profiles {
            println!(
                "  {:<18} {:<6} ~{:<3} MB WIM  {:>4} MB RAM  {}",
                p.id, p.target_os, p.estimated_wim_mb, p.min_ram_mb, p.name
            );
        }
    }
    if section == "all" || section == "tools" {
        println!("open-source & Rust tools ({}):", cat.tools.len());
        for t in &cat.tools {
            println!(
                "  {:<18} {:<10} {:<7} {:<7} {}",
                t.id, t.category, t.tech, t.placement, t.name
            );
        }
    }
    ExitCode::SUCCESS
}

fn cmd_info(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("Usage: winpe-cli info <boot.wim|esd>");
        return ExitCode::from(EXIT_USAGE);
    };
    match winpe_dism::read_image(path) {
        Ok(info) => {
            println!("{} ({}): {} image(s)", info.path, info.kind, info.image_count);
            for idx in info.indexes {
                println!(
                    "  [{}] {} (arch={}, ver={}, langs={})",
                    idx.index,
                    idx.name,
                    idx.arch.as_deref().unwrap_or("-"),
                    idx.version.as_deref().unwrap_or("-"),
                    idx.languages.join(",")
                );
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("WinPERust: {e}");
            ExitCode::from(EXIT_INPUT)
        }
    }
}

fn cmd_audit_pe(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("Usage: winpe-cli audit-pe <binary.exe|dll>");
        return ExitCode::from(EXIT_USAGE);
    };
    match winpe_dism::audit_pe_file(Path::new(path)) {
        Ok(report) => {
            println!(
                "{path}: arch={}, subsystem={:?}, wow64_safe={}, dynamic_crt={:?}",
                report.arch.label(),
                report.subsystem,
                report.is_x64(),
                report.dynamic_crt_dlls
            );
            if report.is_x64() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(EXIT_REFUSED)
            }
        }
        Err(e) => {
            eprintln!("WinPERust: {e}");
            ExitCode::from(EXIT_INPUT)
        }
    }
}

fn cmd_audit_inf(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("Usage: winpe-cli audit-inf <driver.inf>");
        return ExitCode::from(EXIT_USAGE);
    };
    let cat = match load_catalog() {
        Ok(c) => c,
        Err(code) => return code,
    };
    match winpe_dism::inspect_inf_file(Path::new(path)) {
        Ok(inf) => {
            let verdict = cat.classify_driver_class(&inf.class_name);
            println!(
                "{path}: Class={}, Provider={}, Verdict={verdict:?}",
                inf.class_name, inf.provider
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("WinPERust: {e}");
            ExitCode::from(EXIT_INPUT)
        }
    }
}

fn cmd_wizard(args: &[String]) -> ExitCode {
    let cat = match load_catalog() {
        Ok(c) => c,
        Err(code) => return code,
    };
    let mut choices = core::wizard::WizardChoices::default();
    let mut out_path = "winpe-plan.json".to_string();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--profile" if i + 1 < args.len() => {
                choices.profile = args[i + 1].clone();
                i += 2;
            }
            "--os" if i + 1 < args.len() => {
                choices.target_os = Some(args[i + 1].clone());
                i += 2;
            }
            "--kind" if i + 1 < args.len() => {
                choices.source_kind = args[i + 1].clone();
                i += 2;
            }
            "--source" if i + 1 < args.len() => {
                choices.source_path = args[i + 1].clone();
                i += 2;
            }
            "--media" if i + 1 < args.len() => {
                choices.media_target = args[i + 1].clone();
                i += 2;
            }
            "--no-wlan" => {
                choices.keep_wlan_wan = Some(false);
                i += 1;
            }
            "--hybridkit-plan" if i + 1 < args.len() => {
                choices.hybridkit_plan = Some(args[i + 1].clone());
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_path = args[i + 1].clone();
                i += 2;
            }
            flag => {
                eprintln!("Unknown/incomplete wizard flag: {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }

    let plan = match core::wizard::build_plan(&choices, &cat) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("WinPERust: {e}");
            return ExitCode::from(EXIT_INPUT);
        }
    };
    if let Err(e) = core::plan::validate(&plan, &cat) {
        eprintln!("WinPERust: {e}");
        return ExitCode::from(if e.is_refusal() {
            EXIT_REFUSED
        } else {
            EXIT_INPUT
        });
    }
    if let Err(e) = core::plan::write_plan(&plan, &out_path) {
        eprintln!("WinPERust: {e}");
        return ExitCode::from(EXIT_FAILURE);
    }
    for line in core::plan::summary_lines(&plan, &cat) {
        println!("  {line}");
    }
    println!("Plan written: {out_path}");
    ExitCode::SUCCESS
}

fn cmd_plan(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("Usage: winpe-cli plan <plan.json> [--json]");
        return ExitCode::from(EXIT_USAGE);
    };
    let as_json = args.get(1).is_some_and(|a| a == "--json");
    let cat = match load_catalog() {
        Ok(c) => c,
        Err(code) => return code,
    };
    let plan = match core::plan::read_plan(path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("WinPERust: {e}");
            return ExitCode::from(EXIT_INPUT);
        }
    };
    if let Err(e) = core::plan::validate(&plan, &cat) {
        eprintln!("WinPERust: {e}");
        return ExitCode::from(if e.is_refusal() {
            EXIT_REFUSED
        } else {
            EXIT_INPUT
        });
    }
    if as_json {
        let analysis = core::plan::analyze(&plan, &cat);
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "valid": true,
                "plan": plan,
                "analysis": analysis
            }))
            .unwrap_or_default()
        );
    } else {
        for line in core::plan::summary_lines(&plan, &cat) {
            println!("  {line}");
        }
    }
    ExitCode::SUCCESS
}

fn cmd_build(args: &[String]) -> ExitCode {
    let Some(plan_path) = args.first() else {
        eprintln!("Usage: winpe-cli build <plan.json> [out-dir] [--cache <dir>] [--verify]");
        return ExitCode::from(EXIT_USAGE);
    };
    let verify = args.iter().any(|a| a == "--verify");
    let mut cache_dir: Option<PathBuf> = None;
    let mut out_dir_arg: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--verify" => i += 1,
            "--cache" if i + 1 < args.len() => {
                cache_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            s if !s.starts_with("--") && out_dir_arg.is_none() => {
                out_dir_arg = Some(s.to_string());
                i += 1;
            }
            other => {
                eprintln!("Unknown build flag: {other}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let out_dir = out_dir_arg.map(PathBuf::from).unwrap_or_else(|| {
        let stem = plan_path.strip_suffix(".json").unwrap_or(plan_path);
        PathBuf::from(format!("{stem}.winpe"))
    });

    if verify {
        return match core::build::verify_build_dir(&out_dir) {
            Ok(lines) => {
                for l in lines {
                    println!("{l}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("WinPERust: {e}");
                ExitCode::from(EXIT_FAILURE)
            }
        };
    }

    let cat = match load_catalog() {
        Ok(c) => c,
        Err(code) => return code,
    };
    let plan = match core::plan::read_plan(plan_path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("WinPERust: {e}");
            return ExitCode::from(EXIT_INPUT);
        }
    };
    match core::build::run(&plan, &cat, &out_dir, cache_dir.as_deref()) {
        Ok(report) => {
            println!("Staged WinPE build into {}", report.out_dir.display());
            for f in &report.manifest.files {
                println!("  {f}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("WinPERust: {e}");
            ExitCode::from(EXIT_FAILURE)
        }
    }
}

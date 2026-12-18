use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_winpe-cli")
}

fn catalog_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog")
}

fn run_cli(args: &[&str]) -> Output {
    Command::new(cli_bin())
        .args(args)
        .env("WINPERUST_CATALOG", catalog_dir())
        .output()
        .expect("winpe-cli must execute")
}

fn minimal_pe_bytes(machine: u16, subsystem: u16) -> Vec<u8> {
    let mut buf = vec![0u8; 0x200];
    buf[0] = b'M';
    buf[1] = b'Z';
    let pe_off: usize = 0x80;
    buf[0x3C..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
    buf[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
    buf[pe_off + 4..pe_off + 6].copy_from_slice(&machine.to_le_bytes());
    let opt_off = pe_off + 24;
    let magic: u16 = if machine == 0x8664 { 0x020B } else { 0x010B };
    buf[opt_off..opt_off + 2].copy_from_slice(&magic.to_le_bytes());
    buf[opt_off + 68..opt_off + 70].copy_from_slice(&subsystem.to_le_bytes());
    buf
}

#[test]
fn cli_version_doctor_test_and_list_pass() {
    let ver = run_cli(&["--version"]);
    assert!(ver.status.success());
    let ver_out = String::from_utf8_lossy(&ver.stdout);
    assert!(ver_out.contains("WinPERust"));
    assert!(ver_out.contains("Dr. Sohil Momin"));
    assert!(ver_out.contains("drsamonline.github.com"));

    let test = run_cli(&["test"]);
    assert!(test.status.success(), "stderr: {}", String::from_utf8_lossy(&test.stderr));
    let test_out = String::from_utf8_lossy(&test.stdout);
    assert!(test_out.contains("  ok  "), "unexpected test stdout: {test_out}");
    assert!(!test_out.contains("FAIL"), "unexpected failure in test stdout: {test_out}");

    let doc = run_cli(&["doctor"]);
    assert!(doc.status.success());
    assert!(String::from_utf8_lossy(&doc.stdout).contains("WinPERust: host diagnostics"));

    let profs = run_cli(&["list", "profiles"]);
    assert!(profs.status.success());
    assert!(String::from_utf8_lossy(&profs.stdout).contains("pe10-pure"));

    let tools = run_cli(&["list", "tools"]);
    assert!(tools.status.success());
    assert!(String::from_utf8_lossy(&tools.stdout).contains("yara-x"));
}

#[test]
fn cli_wizard_plan_build_and_verify_roundtrip() {
    let dir = std::env::temp_dir().join("winpe-cli-int-roundtrip");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let plan_path = dir.join("plan.json");
    let out_dir = dir.join("staged");

    let wiz = run_cli(&[
        "wizard",
        "--profile",
        "pe10-pure",
        "--source",
        r"C:\iso\winre.wim",
        "--out",
        plan_path.to_str().unwrap(),
    ]);
    assert!(
        wiz.status.success(),
        "wizard failed: {}",
        String::from_utf8_lossy(&wiz.stderr)
    );
    assert!(plan_path.is_file());

    let plan_json = run_cli(&["plan", plan_path.to_str().unwrap(), "--json"]);
    assert!(plan_json.status.success());
    let parsed: serde_json::Value =
        serde_json::from_slice(&plan_json.stdout).expect("plan --json must be valid JSON");
    assert_eq!(parsed["valid"], serde_json::Value::Bool(true));

    let bld = run_cli(&[
        "build",
        plan_path.to_str().unwrap(),
        out_dir.to_str().unwrap(),
    ]);
    assert!(
        bld.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&bld.stderr)
    );

    for req in [
        "winpeshl.ini",
        "winpe-strip-and-build.ps1",
        "fetch-github-tools.ps1",
        "tools-lock.json",
        "usb-split-layout.ps1",
        "LICENSES-NOTICE.txt",
        "pe-build-manifest.json",
    ] {
        assert!(out_dir.join(req).is_file(), "missing staged file {req}");
    }

    let ver = run_cli(&[
        "build",
        plan_path.to_str().unwrap(),
        out_dir.to_str().unwrap(),
        "--verify",
    ]);
    assert!(
        ver.status.success(),
        "verify failed: {}",
        String::from_utf8_lossy(&ver.stderr)
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_audit_pe_and_audit_inf_behave_accurately() {
    let dir = std::env::temp_dir().join("winpe-cli-int-audit");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let x64_exe = dir.join("app64.exe");
    let x86_exe = dir.join("app32.exe");
    fs::write(&x64_exe, minimal_pe_bytes(0x8664, 2)).unwrap();
    fs::write(&x86_exe, minimal_pe_bytes(0x014C, 3)).unwrap();

    let ok64 = run_cli(&["audit-pe", x64_exe.to_str().unwrap()]);
    assert!(ok64.status.success());
    assert!(String::from_utf8_lossy(&ok64.stdout).contains("wow64_safe=true"));

    let bad86 = run_cli(&["audit-pe", x86_exe.to_str().unwrap()]);
    assert_eq!(bad86.status.code(), Some(7));
    assert!(String::from_utf8_lossy(&bad86.stdout).contains("wow64_safe=false"));

    let net_inf = dir.join("net_drv.inf");
    let prn_inf = dir.join("printer_drv.inf");
    fs::write(
        &net_inf,
        "[Version]\r\nSignature=\"$Windows NT$\"\r\nClass=Net\r\nProvider=%Contoso%\r\n",
    )
    .unwrap();
    fs::write(
        &prn_inf,
        "[Version]\r\nSignature=\"$Windows NT$\"\r\nClass=Printer\r\nProvider=%Contoso%\r\n",
    )
    .unwrap();

    let net_out = run_cli(&["audit-inf", net_inf.to_str().unwrap()]);
    assert!(net_out.status.success());
    assert!(String::from_utf8_lossy(&net_out.stdout).contains("KeepEssential"));

    let prn_out = run_cli(&["audit-inf", prn_inf.to_str().unwrap()]);
    assert!(prn_out.status.success());
    assert!(String::from_utf8_lossy(&prn_out.stdout).contains("PruneBloat"));

    let unk = run_cli(&["no-such-command"]);
    assert_eq!(unk.status.code(), Some(2));

    let _ = fs::remove_dir_all(&dir);
}

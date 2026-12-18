//! WinPERust DISM, WIM/ESD metadata, PE32+ binary auditor, and INF driver inspector.
//!
//! Built cleanly upon HybridKit's read-first offline WIM inspector, adding:
//! - COFF Machine (`x64` vs `x86` vs `arm64`), PE subsystem (`GUI` vs `CONSOLE`),
//!   and dynamic VC++ CRT (`vcruntime140*.dll`, `msvcp140.dll`) dependency detection
//!   to enforce pure-x64 WOW64-free WinPE builds.
//! - Windows driver `.inf` `[Version] Class=...` parser (UTF-8 / UTF-16 LE) to
//!   protect Storage/USB3/HID/LAN/WLAN/WAN/RNDIS drivers while pruning bloat.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Size of the fixed WIM header.
pub const WIM_HEADER_SIZE: usize = 208;
const WIM_MAGIC: &[u8; 8] = b"MSWIM\0\0\0";
const MAX_XML_BYTES: u64 = 32 * 1024 * 1024;
const XML_RESOURCE_OFFSET: usize = 0x48;
const RESOURCE_HEADER_SIZE: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageInfo {
    pub path: String,
    pub kind: String,
    pub image_count: u32,
    pub version: u32,
    pub indexes: Vec<IndexInfo>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexInfo {
    pub index: u32,
    pub name: String,
    pub description: String,
    pub edition_id: String,
    pub total_bytes: Option<u64>,
    pub display_name: String,
    pub arch: Option<String>,
    pub version: Option<String>,
    pub languages: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DismHostStatus {
    pub dism_path: Option<PathBuf>,
    pub available: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeArch {
    X64,
    X86,
    Arm64,
    Other(u16),
}

impl PeArch {
    pub fn label(self) -> &'static str {
        match self {
            PeArch::X64 => "x64",
            PeArch::X86 => "x86",
            PeArch::Arm64 => "arm64",
            PeArch::Other(_) => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeSubsystem {
    WindowsGui,
    Console,
    Native,
    Other(u16),
}

/// Pre-flight audit report for a binary to be staged inside `boot.wim` or `Y:\Tools`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeAudit {
    pub arch: PeArch,
    pub subsystem: PeSubsystem,
    pub dynamic_crt_dlls: Vec<String>,
}

impl PeAudit {
    /// True if binary is safe for a pure-x64 WinPE with `SysWOW64` stripped.
    pub fn is_x64(&self) -> bool {
        self.arch == PeArch::X64
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InfInfo {
    pub class_name: String,
    pub provider: String,
    pub catalog_file: String,
}

/// Probe whether `dism.exe` is present on this Windows host.
pub fn host_status() -> DismHostStatus {
    let mut candidates = Vec::new();
    if let Some(root) = std::env::var_os("SystemRoot") {
        let root = PathBuf::from(root);
        candidates.push(root.join("System32").join("dism.exe"));
        candidates.push(root.join("Sysnative").join("dism.exe"));
    }
    candidates.push(PathBuf::from(r"C:\Windows\System32\dism.exe"));

    let found = candidates.into_iter().find(|path| path.is_file());
    DismHostStatus {
        available: found.is_some(),
        dism_path: found,
    }
}

/// Validate a mount directory path before passing it to any DISM helper.
pub fn validate_mount_dir(path: &Path) -> Result<(), DismError> {
    if path.as_os_str().is_empty() {
        return Err(DismError::Refused("mount directory is empty".to_string()));
    }
    if !path.is_dir() {
        return Err(DismError::Image(format!(
            "mount directory does not exist: {}",
            path.display()
        )));
    }
    Ok(())
}

/// Inspect a PE executable/DLL file on disk before staging into a `WOW64`-stripped WinPE.
pub fn audit_pe_file(path: &Path) -> Result<PeAudit, DismError> {
    let bytes = std::fs::read(path)
        .map_err(|error| DismError::Image(format!("cannot read PE {}: {error}", path.display())))?;
    audit_pe_bytes(&bytes)
}

/// Inspect PE COFF Machine, Subsystem, and referenced VC++ CRT DLLs from bytes.
pub fn audit_pe_bytes(bytes: &[u8]) -> Result<PeAudit, DismError> {
    if bytes.len() < 0x40 || &bytes[0..2] != b"MZ" {
        return Err(DismError::Image("not a DOS/PE binary (missing MZ header)".into()));
    }
    let pe_offset = u32::from_le_bytes(bytes[0x3C..0x40].try_into().expect("4 bytes")) as usize;
    // Need PE signature (4) + COFF header (20) + minimum Optional header through Subsystem (70)
    if bytes.len() < pe_offset + 24 + 70 || &bytes[pe_offset..pe_offset + 4] != b"PE\0\0" {
        return Err(DismError::Image("invalid or truncated PE header".into()));
    }

    let coff = pe_offset + 4;
    let machine = u16::from_le_bytes(bytes[coff..coff + 2].try_into().expect("2 bytes"));
    let arch = match machine {
        0x8664 => PeArch::X64,
        0x014C => PeArch::X86,
        0xAA64 => PeArch::Arm64,
        other => PeArch::Other(other),
    };

    let opt = coff + 20;
    let raw_sub = u16::from_le_bytes(bytes[opt + 68..opt + 70].try_into().expect("2 bytes"));
    let subsystem = match raw_sub {
        1 => PeSubsystem::Native,
        2 => PeSubsystem::WindowsGui,
        3 => PeSubsystem::Console,
        other => PeSubsystem::Other(other),
    };

    let mut dynamic_crt_dlls = Vec::new();
    let lower_ascii: Vec<u8> = bytes.iter().map(u8::to_ascii_lowercase).collect();
    for dll in [
        "vcruntime140.dll",
        "vcruntime140_1.dll",
        "msvcp140.dll",
        "concrt140.dll",
    ] {
        let needle = dll.as_bytes();
        if lower_ascii.windows(needle.len()).any(|w| w == needle) {
            dynamic_crt_dlls.push(dll.to_string());
        }
    }

    Ok(PeAudit {
        arch,
        subsystem,
        dynamic_crt_dlls,
    })
}

/// Parse `[Version]` fields (`Class=`, `Provider=`, `CatalogFile=`) from a Windows `.inf` file.
pub fn inspect_inf_file(path: &Path) -> Result<InfInfo, DismError> {
    let bytes = std::fs::read(path)
        .map_err(|error| DismError::Image(format!("cannot read INF {}: {error}", path.display())))?;
    Ok(inspect_inf_bytes(&bytes))
}

/// Parse `.inf` bytes (UTF-8 or UTF-16 LE) cleanly without external dependencies.
pub fn inspect_inf_bytes(bytes: &[u8]) -> InfInfo {
    let text = decode_text(bytes);
    let mut info = InfInfo::default();
    let mut in_version = false;

    for raw_line in text.lines() {
        let line = raw_line.split(';').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_version = line.eq_ignore_ascii_case("[Version]");
            continue;
        }
        if !in_version {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = v.trim().trim_matches('"').to_string();
            if key.eq_ignore_ascii_case("Class") {
                info.class_name = val;
            } else if key.eq_ignore_ascii_case("Provider") {
                info.provider = val;
            } else if key.eq_ignore_ascii_case("CatalogFile") {
                info.catalog_file = val;
            }
        }
    }
    info
}

/// Read an offline WIM or ESD and list its indexes/editions read-only.
pub fn read_image(path: &str) -> Result<ImageInfo, DismError> {
    let mut file =
        File::open(path).map_err(|error| DismError::Image(format!("cannot open {path}: {error}")))?;
    read_open_image(&mut file, path)
}

pub fn read_open_image(file: &mut File, path: &str) -> Result<ImageInfo, DismError> {
    let file_len = file
        .metadata()
        .map_err(|error| DismError::Image(format!("cannot read the size of {path}: {error}")))?
        .len();

    if file_len < WIM_HEADER_SIZE as u64 {
        return Err(DismError::Image(format!(
            "file is too small to be a WIM or ESD: {path}"
        )));
    }

    let mut header = [0u8; WIM_HEADER_SIZE];
    file.seek(SeekFrom::Start(0))
        .and_then(|_| file.read_exact(&mut header))
        .map_err(|error| DismError::Image(format!("cannot read the header of {path}: {error}")))?;

    if &header[0..8] != WIM_MAGIC {
        return Err(DismError::Image(format!(
            "not a WIM or ESD file: {path}"
        )));
    }

    let header_size = u32::from_le_bytes(header[8..12].try_into().expect("4 bytes"));
    if header_size as usize != WIM_HEADER_SIZE {
        return Err(DismError::Image(format!(
            "unsupported WIM header size {header_size} in {path}"
        )));
    }

    let version = u32::from_le_bytes(header[0x0C..0x10].try_into().expect("4 bytes"));
    let image_count = u32::from_le_bytes(header[0x2C..0x30].try_into().expect("4 bytes"));
    let is_esd = Path::new(path)
        .extension()
        .map(|ext| ext.eq_ignore_ascii_case("esd"))
        .unwrap_or(false);

    let xml = read_xml_metadata(file, &header, file_len)?;
    let indexes = parse_indexes(&xml);

    Ok(ImageInfo {
        path: path.to_string(),
        kind: if is_esd { "ESD" } else { "WIM" }.to_string(),
        image_count,
        version,
        indexes,
    })
}

fn read_xml_metadata(
    file: &mut File,
    header: &[u8; WIM_HEADER_SIZE],
    file_len: u64,
) -> Result<Vec<u8>, DismError> {
    let resource = &header[XML_RESOURCE_OFFSET..XML_RESOURCE_OFFSET + RESOURCE_HEADER_SIZE];
    let first = u64::from_le_bytes(resource[8..16].try_into().expect("8 bytes"));
    let second = u64::from_le_bytes(resource[16..24].try_into().expect("8 bytes"));

    for (offset, size) in [(first, second), (second, first)] {
        if !(32..=MAX_XML_BYTES).contains(&size) {
            continue;
        }
        if offset.checked_add(size).is_none_or(|end| end > file_len) {
            continue;
        }

        let mut buffer = vec![0u8; size as usize];
        if file
            .seek(SeekFrom::Start(offset))
            .and_then(|_| file.read_exact(&mut buffer))
            .is_err()
        {
            continue;
        }

        if looks_like_xml(&buffer) {
            return Ok(buffer);
        }
    }

    Err(DismError::Image(
        "cannot find the XML metadata in this image".to_string(),
    ))
}

fn looks_like_xml(bytes: &[u8]) -> bool {
    let start = if bytes.starts_with(&[0xFF, 0xFE]) {
        &bytes[2..]
    } else {
        bytes
    };

    if start.starts_with(&[b'<', 0]) {
        return true;
    }

    let head = &start[..start.len().min(64)];
    head.starts_with(b"<") || head.windows(4).any(|window| window == b"<WIM")
}

fn parse_indexes(xml: &[u8]) -> Vec<IndexInfo> {
    let text = decode_text(xml);
    let mut indexes = Vec::new();
    let mut rest = text.as_str();

    while let Some(start) = rest.find("<IMAGE ") {
        let block = &rest[start..];
        let end = block.find("</IMAGE>").map_or(block.len(), |end| end + 8);
        let block = &block[..end];

        if let Some(index) = attribute(block, "INDEX").and_then(|value| value.parse().ok()) {
            indexes.push(IndexInfo {
                index,
                name: tag_text(block, "NAME").unwrap_or_default(),
                description: tag_text(block, "DESCRIPTION").unwrap_or_default(),
                edition_id: tag_text(block, "EDITIONID").unwrap_or_default(),
                total_bytes: tag_text(block, "TOTALBYTES").and_then(|value| value.parse().ok()),
                display_name: tag_text(block, "DISPLAYNAME").unwrap_or_default(),
                arch: parse_arch(block),
                version: parse_version(block),
                languages: all_tag_texts(block, "LANGUAGE"),
            });
        }

        rest = &rest[start + end..];
    }

    indexes
}

fn parse_arch(block: &str) -> Option<String> {
    let raw = tag_text(block, "ARCH")?;
    let label = match raw.as_str() {
        "0" => "x86",
        "5" => "arm",
        "6" => "ia64",
        "9" => "x64",
        "12" => "arm64",
        other => other,
    };
    Some(label.to_string())
}

fn parse_version(block: &str) -> Option<String> {
    let ver_block = match (block.find("<VERSION>"), block.find("</VERSION>")) {
        (Some(start), Some(end)) if end > start => &block[start..end],
        _ => block,
    };
    let major = tag_text(ver_block, "MAJOR")?;
    let minor = tag_text(ver_block, "MINOR")?;
    let build = tag_text(ver_block, "BUILD")?;
    match tag_text(ver_block, "SPBUILD") {
        Some(sp) if !sp.is_empty() => Some(format!("{major}.{minor}.{build}.{sp}")),
        _ => Some(format!("{major}.{minor}.{build}")),
    }
}

fn decode_text(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    } else if bytes.len() >= 2 && bytes[1] == 0 {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

fn decode_entities(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn attribute(block: &str, name: &str) -> Option<String> {
    let pattern = format!("{name}=\"");
    let start = block.find(&pattern)? + pattern.len();
    let end = block[start..].find('"')? + start;
    Some(decode_entities(&block[start..end]))
}

fn tag_text(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = block.find(&open)? + open.len();
    let end = block[start..].find(&close)? + start;
    Some(decode_entities(block[start..end].trim()))
}

fn all_tag_texts(block: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut results = Vec::new();
    let mut rest = block;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(&close) else {
            break;
        };
        let text = decode_entities(after[..end].trim());
        if !text.is_empty() && !results.contains(&text) {
            results.push(text);
        }
        rest = &after[end + close.len()..];
    }
    results
}

#[derive(Debug, thiserror::Error)]
pub enum DismError {
    #[error("Image error: {0}")]
    Image(String),

    #[error("Operation refused: {0}")]
    Refused(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDITIONS_XML: &str = r#"<WIM>
<IMAGE INDEX="1">
<NAME>Microsoft Windows PE (x64)</NAME>
<EDITIONID>WindowsPE</EDITIONID>
<TOTALBYTES>185000000</TOTALBYTES>
<WINDOWS>
<ARCH>9</ARCH>
<VERSION><MAJOR>10</MAJOR><MINOR>0</MINOR><BUILD>19045</BUILD><SPBUILD>1</SPBUILD></VERSION>
<LANGUAGES><LANGUAGE>en-US</LANGUAGE></LANGUAGES>
</WINDOWS>
</IMAGE>
</WIM>"#;

    fn make_wim(path: &Path, xml: &[u8]) {
        let xml_offset = WIM_HEADER_SIZE as u64;
        let mut bytes = vec![0u8; WIM_HEADER_SIZE + xml.len()];
        bytes[0..8].copy_from_slice(WIM_MAGIC);
        bytes[8..12].copy_from_slice(&(WIM_HEADER_SIZE as u32).to_le_bytes());
        bytes[0x0C..0x10].copy_from_slice(&0x0001_0D00u32.to_le_bytes());
        bytes[0x2C..0x30].copy_from_slice(&1u32.to_le_bytes());

        bytes[XML_RESOURCE_OFFSET + 8..XML_RESOURCE_OFFSET + 16]
            .copy_from_slice(&xml_offset.to_le_bytes());
        bytes[XML_RESOURCE_OFFSET + 16..XML_RESOURCE_OFFSET + 24]
            .copy_from_slice(&(xml.len() as u64).to_le_bytes());
        bytes[WIM_HEADER_SIZE..].copy_from_slice(xml);
        std::fs::write(path, bytes).expect("write test WIM");
    }

    fn make_synthetic_pe(machine: u16, subsystem: u16, extra_ascii: &[u8]) -> Vec<u8> {
        let pe_off = 0x80usize;
        let mut bytes = vec![0u8; pe_off + 24 + 96 + extra_ascii.len()];
        bytes[0..2].copy_from_slice(b"MZ");
        bytes[0x3C..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
        bytes[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
        bytes[pe_off + 4..pe_off + 6].copy_from_slice(&machine.to_le_bytes());
        bytes[pe_off + 24 + 68..pe_off + 24 + 70].copy_from_slice(&subsystem.to_le_bytes());
        bytes[pe_off + 24 + 96..].copy_from_slice(extra_ascii);
        bytes
    }

    #[test]
    fn reads_winpe_wim_xml_correctly() {
        let path = std::env::temp_dir().join("winpe-dism-test.wim");
        make_wim(&path, EDITIONS_XML.as_bytes());
        let info = read_image(path.to_str().unwrap()).expect("read WIM");
        assert_eq!(info.image_count, 1);
        assert_eq!(info.indexes[0].arch.as_deref(), Some("x64"));
        assert_eq!(info.indexes[0].version.as_deref(), Some("10.0.19045.1"));
        assert_eq!(info.indexes[0].languages, vec!["en-US"]);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn audits_pe_architecture_subsystem_and_crt_dlls() {
        let x64_gui = make_synthetic_pe(0x8664, 2, b"VCRUNTIME140.dll\0MSVCP140.dll");
        let report = audit_pe_bytes(&x64_gui).expect("audit x64");
        assert!(report.is_x64());
        assert_eq!(report.subsystem, PeSubsystem::WindowsGui);
        assert_eq!(
            report.dynamic_crt_dlls,
            vec!["vcruntime140.dll", "msvcp140.dll"]
        );

        let x86_cli = make_synthetic_pe(0x014C, 3, b"");
        let report_x86 = audit_pe_bytes(&x86_cli).expect("audit x86");
        assert!(!report_x86.is_x64());
        assert_eq!(report_x86.arch, PeArch::X86);
        assert_eq!(report_x86.subsystem, PeSubsystem::Console);
    }

    #[test]
    fn parses_inf_driver_class_and_provider() {
        let inf = "; Wi-Fi driver\r\n[Version]\r\nClass=Net\r\nProvider=%Intel%\r\nCatalogFile=netwtw.cat\r\n[Strings]\r\n";
        let parsed = inspect_inf_bytes(inf.as_bytes());
        assert_eq!(parsed.class_name, "Net");
        assert_eq!(parsed.catalog_file, "netwtw.cat");
    }
}

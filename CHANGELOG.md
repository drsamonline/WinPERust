# Changelog

## [Unreleased]
### Added
- GitHub Actions CI (workspace test, advisory clippy, release build) and a tagged release workflow that stages binaries, `catalog/` and SHA-256 checksums.
- `CONTRIBUTING.md` recording the PE safety contract (host-side downloads, no GPU/WebView2 runtime, stripping keep-list).
- `.gitattributes` so PowerShell/BAT stay CRLF and binaries are not line-ending mangled.

### Changed
- No functional change in this release; this entry records the repository scaffolding only.

## [0.1.0] - 2026-12-16
### Added
- Initial import: `winpe-core`, `winpe-dism`, `winpe-cli`, `winpe-builder-gui` and the pure Win32 GDI `WinPEShell`.
- 6 build profiles and a 45-tool catalog under `catalog/`.

# Audit — WinPERust micro Windows PE & Rust recovery suite

**Repository:** https://github.com/drsamonline/WinPERust
**Audit date:** 2026-12-18
**Version audited:** 0.1.0
**Auditor:** static analysis + test execution where the toolchain allowed

## How this audit was run

| Check | Tool | Result |
| --- | --- | --- |
| Repository cloned from GitHub and compared with the delivered archive | `git clone` | matches |
| All JSON config and data files parsed | `python json.load` | all files parsed, 0 invalid |
| Python byte-compiled | `python -m py_compile` | n/a — no Python |
| Python linted | `ruff check` (default rules) | n/a |
| Python test suite | `pytest gui/tests` | n/a |
| Workflow YAML parsed | `yaml.safe_load` | new `ci.yml` and `release.yml` both parse |
| Repository's own doc guard | `docs/check_docs.py` | n/a |
| Rust compiled / tested | `cargo test` | **not run** |
| .NET compiled / tested | `dotnet build` / `dotnet test` | **not run** |

### What could not be verified here, and why

The audit ran on Linux with no Rust toolchain, no .NET SDK and no C compiler, and the
sandbox cannot reach `static.rust-lang.org` or `dot.net`. So:

- **No `cargo build`, `cargo test`, `cargo clippy` or `dotnet build` was executed.** Any statement
  below about Rust or C# behaviour comes from reading the code, not from running it.
- **No Windows behaviour was observed.** WPF windows, `winpeshl.ini`, registry writes, WMI
  queries and `winget`/`officec2rclient` interactions are all outside what this environment can run.
- The first GitHub Actions run on `windows-latest` is the real proof for anything compiled.

Where a claim rests on reading code rather than running it, the finding says so.

## Verified findings

- **No `.github/` directory** — no CI, no release workflow — with 3.7 MB of committed binaries
  under `bin/` (`winpe-builder-gui.exe` 3.1 MB, `winpe-cli.exe` 0.4 MB, `pe-payload/WinPEShell.exe`
  0.2 MB). Added a CI workflow and a tagged release workflow that stages the binaries, `catalog/`
  and SHA-256 checksums.
- **No `CONTRIBUTING.md`, no `CHANGELOG.md`, no `.gitattributes`.** Added. The contributing guide
  records the contract this project depends on: the host does all downloading, `WinPEShell` stays
  free of OpenGL/DX12/WebView2, the stripping keep-list is documented, and no operation targets a
  non-removable disk.
- All `catalog/*.json` files parse as valid JSON.
- 15 `#[test]` functions across five crates.
- The documentation is unusually complete for the maturity: `SPEC.md`, `ROADMAP.md`,
  `FEASIBILITY-AND-METRICS.md`, `TASKS.md`, `progress.md`, `findings.md`, `SOFTWARE-CATALOG.md`,
  `ENHANCEMENTS.md`, `NOTICE.md`, `AGENTS.md`.

## Observations from reading the code

- **Nine top-level planning documents is more than a reader can navigate.** `findings.md`,
  `progress.md`, `task_plan.md`, `TASKS.md` and `AGENTS.md` are working notes, not product
  documentation. Consolidate to `SPEC.md` + `ROADMAP.md` + `TASKS.md` and move the rest to
  `docs/internal/`.
- **The README makes strong, specific claims** — a ~214 KB stripped shell, `~95 MB` WIM estimates,
  45 catalogued tools, six profiles. None of these could be verified here. Each is a promise a user
  will test on their first build.
- `panic = "abort"` in the release profile: correct for size, and it means a panic is a hard stop
  with no unwinding. For a builder that is the right failure mode, provided the output directory is
  not left in a half-written state that looks complete.
- `NOTICE.md` exists, which is more than most repos here — relevant because the catalog includes
  third-party tools.

## Risks worth tracking

1. **Third-party tool redistribution.** A catalog of 45 external utilities baked into a PE image
   raises licence questions the moment the image is shared. `NOTICE.md` is the right instinct;
   confirm it covers every catalogued tool, including licences that forbid redistribution.
2. **A half-staged USB or ISO that looks finished** is the worst failure mode. The build should
   write a completion marker last, and the tooling should refuse to treat an unmarked output as
   bootable.
3. **Blocking non-removable disks** is the single most important guard in the project. It needs a
   test, not only a check.

## Changed in this pass

- Added `.github/workflows/ci.yml` and `.github/workflows/release.yml`.
- Added `CONTRIBUTING.md`, `CHANGELOG.md`, `.gitattributes`.
- Added `docs/AUDIT.md` and `docs/PLAN.md`.

## Not verified — test these on Windows

1. `cargo test --workspace` on Windows — 15 tests, never yet run in CI.
2. A full build of `pe10-pure` and `pe11-rescue`, booted in a VM, with the resulting WIM size
   compared against the README's estimate.
3. `WinPEShell.exe` booting on `BasicDisplay.sys` only, with `winpeshl.ini` surviving a `cmd` launch.
4. `usb-split-layout.ps1` against a real USB stick, and the refusal path against a fixed disk.


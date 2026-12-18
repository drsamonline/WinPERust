# Plan — WinPERust micro Windows PE & Rust recovery suite

**Repository:** https://github.com/drsamonline/WinPERust
**Written:** 2026-12-18

## Where it stands

A Windows PE builder with a genuinely good idea behind it: do all the downloading, verifying
and extracting on the host, bake the tools into the image, and ship a recovery shell that needs
nothing but `BasicDisplay.sys`. Five crates, six profiles, a 45-tool catalog and a lot of
documentation. It has never had CI, its binaries are committed, and nine planning documents compete
for the reader's attention.

## Now — this fortnight

1. **Consolidate the documents.** Keep `SPEC.md`, `ROADMAP.md`, `TASKS.md`, `SOFTWARE-CATALOG.md`
   and `NOTICE.md` at the root; move `findings.md`, `progress.md`, `task_plan.md`, `AGENTS.md` and
   `ENHANCEMENTS.md` into `docs/internal/`. Acceptance: the repo root has one obvious reading order.
2. **Write the completion-marker guarantee.** The build writes a marker file last; the USB writer
   and the ISO packager refuse to proceed without it. Acceptance: a test that interrupts a build
   and asserts the output is rejected.
3. **Test the disk guard.** A unit test around the removable-only check, so the one guard that
   prevents someone wiping their system disk is not merely a line of PowerShell.

## Next — one to three months

4. **Publish real measured sizes.** Build each of the six profiles once, record the actual WIM
   size and boot time, and replace the `~95 MB` estimates in the README with measurements.
5. **Audit `NOTICE.md` against the catalog.** Every one of the 45 tools needs its licence named and
   its redistribution status stated.
6. **Share the staging engine with HybridKit.** Both projects stage a modified Windows image
   non-destructively; that logic should be one crate, not two.

## Later — once the above is green

7. A recovery-mode selftest that runs inside the PE and reports which baked tools are present
   and executable.
8. Signed releases with a published checksum manifest.

## What to reuse from your own fleet

- **`HybridKit`** — the sibling project: same non-destructive staging model, same
  `config/`-as-data approach, same Rust workspace shape. Share the staging crate.
- **`trestle`** — twelve Windows maintenance tools, one shared Win32 layer, two binaries per tool.
  The pattern to follow if the catalog grows.
- **`collection1`** — 56 upstream repositories with documentation, build manifests and core source
  kept. A useful reference shelf when evaluating a new catalog entry.
- **`kosh`** / **`ziptastic`** / **`heavenzip`** — compression and archive verification for WIM/ESD.
- **`All4ONE`** — 403 portable tools; a candidate source for catalog entries that are already
  single-binary and licence-checked.
- **`backup`** — snapshot before changing the stripping lists.


## Non-goals

- No network access from inside the PE. Everything is baked in on the host.
- No OpenGL, DX12 or WebView2 dependency in `WinPEShell`.
- No build that targets a non-removable disk.

## Definition of done per milestone

A milestone ships when `cargo test --workspace` is green in CI, each profile's measured size is
recorded in the README, the completion marker is enforced, and `NOTICE.md` covers every catalogued
tool.

# CHANGELOG.md — Linux migration changes (append-only, newest last)

Terse lines: `YYYY-MM-DD · area · what`. Details belong in `HISTORY.md`.

- 2026-12-10 · workspace · created `linux/` self-contained copy of the original workspace
  (crates, tools, third_party, Cargo.lock, build configs, changelogs/notice files required
  by `build.rs`)
- 2026-12-10 · workspace · `linux/Cargo.toml`: `default-members = ["crates/app"]`
  (indexd excluded from default builds; never `--workspace` on Linux)
- 2026-12-10 · workspace · `linux/rust-toolchain.toml`: 1.100.0 pin without the
  `x86_64-pc-windows-msvc` target
- 2026-12-10 · docs · added agent framework: `README.md`, `AGENTS.md`, `MIGRATION.md`,
  `HISTORY.md`, `NEXT.md`, `removed-features.md`, `plan/00-roadmap.md`, `plan/01-m0.md`
- 2026-12-10 · ci · added `.github/workflows/linux-migration.yml` (check + build +
  portable tests on Ubuntu, triggered by pushes to this branch)

## 2026-12-10 · CI baseline + portable test triage (agent 1)

### Added
- GitHub Actions migration workflow with failure-report check run.
- `linux/` self-contained Rust workspace (full snapshot, toolchain `1.100.0`).
- Porting guide, roadmap (M0–M4), next-agent prompt, removals log.

### Changed
- ~7,000 test path literals converted to portable forward slashes; Windows-only
  test modules gated `#[cfg(windows)]` (folder_handler/registry, NTFS file-table,
  case-merge paths).
- CI test runner: `cargo test` → cargo-nextest `profile.ci` (process isolation
  fixed global-state test races upstream never saw).

### Fixed
- Portable suite failures 150+ → 67 (see HISTORY.md for the remaining groups).

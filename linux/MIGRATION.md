# MIGRATION.md — Arke to Linux (Omarchy): master instruction

## Mission

Port Arke — a GPU-rendered Windows file explorer written in Rust — to Linux, targeting
**Omarchy (Arch + Hyprland/Wayland)**, keeping the product identical to the user in look,
feel and behavior. The Windows repo at the repository root is the specification: when unsure
what a feature does, read the original code, then make the same thing work on Linux.

## What is frozen vs. what may change

**Frozen (never touch):**
- All UI: layout, components, theme tokens, colors, motion, icons, spacing, navigation,
  keyboard behavior, accessibility tree, screen-reader names.
- Locale files' keys and existing wording. (A wording swap only where a Windows noun has no
  Linux meaning, keeping the same key — record it in `CHANGELOG.md`.)
- Settings schema and defaults, unless a setting exists solely for a removed Windows feature.

**May change:**
- Everything under `crates/platform/`, `crates/app/src/platform/`, and the `#[cfg]` seams in
  shared crates — this is the port.
- Backend semantics that map to Linux equivalents (Recycle Bin → freedesktop Trash, shell
  menus → `.desktop` actions, etc.). Same feature, same UI entry, different mechanism.

**Removed (logged in `removed-features.md`):** only features that carry no meaning on Linux
at all (e.g. NTFS ACL "blocked from internet" flags, elevation prompts, shell-extension
isolation hosts). Removing means the UI entry disappears too — log both.

## Workspace layout

- Repository root = pristine Windows original (reference only).
- `linux/` = this workspace: its own `Cargo.toml`, `Cargo.lock`, copies of `crates/`,
  `tools/`, `third_party/`. All edits happen here.
- Docs/memory for agents live at the top of `linux/` (see `README.md` file map).

## Crate architecture (unchanged; dependencies point down only)

| Crate | Role on Linux |
|---|---|
| `arke-formats` | unchanged (already portable) |
| `arke-notes` | unchanged |
| `arke-core` | unchanged logic; Windows fast paths stay `#[cfg(windows)]`, Linux uses the std/notify fallbacks already present |
| `arke-remote` | unchanged (SFTP/WebDAV/WPD — WPD phones are Windows-only, see removals) |
| `arke-ui` | unchanged; GPUI runs on Wayland/X11 |
| `arke-platform` | **new `src/linux/` module** replaces `src/windows/`: file-ops engine, Trash, icons, menus, places, devices |
| `arke-indexd` | Windows-only (NTFS MFT/USN); member but never built — replaced in M3 |
| `arke-app` | **new `src/platform/linux.rs`** implements the `Shell` trait (21 required methods) + `sys` + facades |

Port seams (from `docs/architecture.md`, read it):
1. `crates/app/src/shell.rs` — the `Shell` trait: 21 required + 100 defaulted methods.
   The unported defaults already return honest "unsupported"; replace them method by method.
2. `crates/app/src/platform/sys.rs` — system queries (locale, mounts, timings).
3. Facades: `takeover`, `tray`, `http`, `context_menu`, `hotkey` — swap
   `unported::` stand-ins for `linux::` implementations.
4. `crates/app/build.rs` — currently aborts on non-Windows unless `ARKE_UNPORTED=1`; M0
   makes Linux a first-class target here.

## Ground rules

- Keep all lints and source checks green (`cargo check`/`clippy`/tests via CI).
- Do not add a second abstraction layer: reuse `Fs` (core), `arke_platform::types`,
  `ShellError` — Linux code implements existing traits, it does not invent parallel ones.
- Windows-only code in this workspace is deleted only when its Linux replacement lands, and
  each deletion is listed in `removed-features.md`. Cheap `#[cfg(windows)]` gates may stay.
- Performance bar: the UI thread never blocks on I/O (the core already guarantees this —
  don't break it). Whole-disk search speed in M3 is best-effort; NTFS MFT speed is not
  achievable on Linux, document honestly.

## Phases (details in `plan/`)

| Phase | One-line goal | Status |
|---|---|---|
| M0 | App builds natively for Linux, runs, browses read-only | not started |
| M1 | File operations + Trash + open-with: daily-usable | not started |
| M2 | Shell integration parity: menus, tray, hotkey, DnD, devices | not started |
| M3 | Linux search index (indexd replacement) | not started |
| M4 | Cleanup, parity audit, packaging (PKGBUILD), perf | not started |

## Verification

1. **CI** (`.github/workflows/linux-migration.yml`, pushes to this branch): check + build +
   portable tests on Ubuntu, `ARKE_UNPORTED=1` until M0 removes the need. The agent sandbox
   itself cannot compile Rust (network allowlist) — GitHub Actions is the compiler.
2. **User's Omarchy device**: final feedback per phase; recorded in `HISTORY.md`.
3. `cargo test` results from CI are authoritative; UI behavior is reviewed by the user.

# plan/00-roadmap.md — phases

Edit the Status column as phases progress: `not started` → `in progress (@agent/chat)` →
`done (CI #<run>, YYYY-MM-DD)` → `done + user-verified`.

| Phase | Scope | Exit criteria | Status |
|---|---|---|---|
| **M0 — Runs on Linux** | 1. Baseline CI green for the copied workspace. 2. `build.rs` accepts `linux` natively (no `ARKE_UNPORTED`). 3. `sys` Linux impl (locale, time, `/proc/mounts` roots). 4. Minimal `LinShell` in `crates/app/src/platform/linux.rs`: the 21 required methods — real behavior where trivial (xdg-open, `$VAR` expansion, locale time, lossy ANSI), honest unsupported elsewhere. 5. Remove/keep as appropriate first Windows-only dead ends (list in removed-features.md). | CI green without `ARKE_UNPORTED`; app opens on Omarchy and browses folders read-only | in progress — portable fixes ready for branch CI; app suite first run reported 188 failures; M0 code not started (2026-12-11) |
| **M1 — Usable MVP** | Linux file-ops engine in `crates/platform/src/linux/` (copy/move/rename/delete with progress, cancel, undo/redo); freedesktop Trash (`.trashinfo` = restore/undo); file icons (freedesktop/theme lookup); clipboard files; reveal-in-folder; `open` via xdg-open everywhere; settings/properties dialog behavior. | User can manage files daily; CI green; trash round-trip tested | not started |
| **M2 — Shell parity** | Context menus (`.desktop` file actions + Arke's own menu path), tray icon (StatusNotifierItem), global hotkey (portal/Hyprland IPC), drag-and-drop out (Wayland data-control), video thumbnails in-process (drop `thumb_host`), "open folders in Arke" via `xdg-mime`, devices/eject (udisks2), network places (gvfs/SMB), disk spaces/places. | Feature-parity review vs `../docs/features.md`; each gap logged in removed-features.md or HISTORY | not started |
| **M3 — Search index** | Replace `arke-indexd`: Linux indexer (startup walk + inotify/fanotify incremental updates, stored under `~/.local/share/arke/`), wire into `TreeSource`; drop `crates/indexd` from the workspace (lock update!) or cfg-strip it. | Whole-computer search works without walking per query; speed documented honestly | not started |
| **M4 — Finish** | Delete remaining Windows-only code per removed-features.md; parity audit (UI freeze check: diff locale keys vs original); performance pass (100k-folder benchmark vs `../docs/benchmarks.md`); packaging (PKGBUILD / AppImage); README-linux. | User device acceptance test passed; docs final | not started |

## Cross-cutting rules

- One phase per agent chat; sub-tick within a phase is fine — update Status either way.
- If a phase turns out too big, split it: write `plan/0N-<part>.md` and say so in `NEXT.md`.
- Windows feature with no Linux meaning → remove + log (never leave a dead UI entry).
- UI freeze always applies (see `MIGRATION.md`).

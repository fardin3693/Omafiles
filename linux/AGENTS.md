# AGENTS.md — rules for every agent working on the Arke Linux port

You are one agent in a chain of agents migrating Arke (a Windows file explorer) to Linux
(Omarchy/Hyprland). Each chat has limited context, so the files in this folder are the
project's memory. Obey them.

## Read before doing anything (in this order)

1. `NEXT.md` — what state the port is in and what YOUR task is.
2. `plan/<active>.md` — the task checklist for the current phase.
3. `MIGRATION.md` — the master instruction (goal, UI freeze, architecture rules).
4. Relevant code in `crates/` (here) and the untouched original in `../` for comparison.

## Hard rules

1. **Stay inside `linux/`.** Never modify files in the repository root except
   `.github/workflows/linux-migration.yml` (CI only). The root is the pristine reference.
2. **UI/UX is frozen.** Layout, components, colors, motion, interactions, navigation, locale
   keys and text stay exactly as they are. You change *platform behavior underneath*, not the
   UI. Windows-only features with no Linux meaning are removed (see rule 4), never redesigned.
3. **Migrate as much as possible.** Prefer implementing a Linux equivalent over deleting a
   feature. Removal is the last resort, for things that carry no meaning on Linux at all.
4. **Log every removal** in `removed-features.md`: feature name + one-line description. Also
   log UI entries that disappear because of it.
5. **Append, don't rewrite history.** `HISTORY.md`, `CHANGELOG.md`, `removed-features.md`
   are append-only (or add-only). `NEXT.md` and the active `plan/*.md` are rewritten/edited.
6. **Keep files small** — the size rules in `README.md`. You are writing for a future agent
   with a fresh, small context window.
7. **Code style** (inherited from the project): every `unsafe` block does one operation with
   a `// SAFETY:` comment; `parking_lot` instead of std locks; modules are `foo.rs` beside
   `foo/` (never `mod.rs`); no `#[path]`; no `todo!`/`unimplemented!`/`dbg!`/`println!`;
   UI strings come from the locale files; colors/sizes come from the theme; new controls come
   from `arke_ui::components`. The source-check tests in
   `crates/app/src/tests/source_checks.rs` enforce several of these — keep them passing.
8. **Dependencies point down** the crate table in `MIGRATION.md`. Linux platform code goes in
   `crates/platform/src/linux/` (OS details) and `crates/app/src/platform/linux.rs` (the
   `Shell` glue). Shared crates (`core`, `formats`, `remote`, `ui`) stay platform-neutral:
   Windows-only branches there are `#[cfg(windows)]`; add `#[cfg(target_os = "linux")]` or
   portable code beside them, never fork the file.
9. **Never build `--workspace`** — `crates/indexd` is NTFS-only. Use explicit `-p` flags
   (see `README.md`).
10. **New dependencies:** allowed only if already in the workspace dependency list or added
    to `linux/Cargo.toml` with a one-line comment saying why. Prefer crates already in the
    build. No C toolchains beyond what the system provides (no `aws-lr-s`-style surprises).

## Verification loop (every task)

```bash
git push origin "$(git branch --show-current)"  # current Arena branch only
gh run watch                                     # wait; inspect the failure report on red
```

The sandbox cannot compile Rust (network allowlist blocks rust-lang.org and crates.io) —
CI on GitHub is the compiler. Fix, push, repeat until green. Never declare a phase done on
a red run.

## Definition of done (for your phase)

- [ ] All checklist items in the active `plan/*.md` ticked.
- [ ] CI green on your last push.
- [ ] `HISTORY.md`: one new entry (date, scope, what worked, what broke, decisions).
- [ ] `CHANGELOG.md`: one line per meaningful change (path/area + what).
- [ ] `removed-features.md`: updated if you removed anything.
- [ ] `plan/00-roadmap.md`: status column updated.
- [ ] `NEXT.md`: rewritten for the next agent — current state, next task, warnings.
- [ ] Working tree committed and pushed.

When in doubt: do the smaller, verifiable step and hand off cleanly.

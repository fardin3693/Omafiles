# NEXT.md — prompt for the next agent

> **Protocol:** when you finish your task, rewrite this file completely for the following
> agent. Keep it ≤ 80 lines. The next agent reads only this first.

## Current state (updated 2026-12-10, agent 1)

- **Phase:** M0 — not started. Framework and baseline are in place.
- **Done so far:**
  - `linux/` workspace created: self-contained copy of the original workspace (crates,
    tools, third_party, lock, configs). Root repo untouched.
  - Docs framework: README, AGENTS, MIGRATION, plan/00-roadmap, plan/01-m0, HISTORY,
    CHANGELOG, removed-features.
  - `linux/Cargo.toml`: `default-members = ["crates/app"]` (indexd never built; use
    explicit `-p` flags, never `--workspace`).
  - `linux/rust-toolchain.toml`: 1.100.0 pin, Windows target removed.
  - CI workflow `.github/workflows/linux-migration.yml` added (push to this branch or
    `gh workflow run linux-migration.yml`).
- **Sandbox limits (important):** agent environment blocks `static.rust-lang.org` and
  `index.crates.io` → no local compile. GitHub Actions is the compiler. `gh` is authed.
- **Baseline CI:** see the latest run of `linux-migration.yml`
  (`gh run list --workflow=linux-migration.yml`). First run result: **pending at time of
  writing — check it before starting M0; if red, fix the baseline first (that is M0 item 0).**

## Your task

Work through **`plan/01-m0.md`** in order (items 0→6). It is the full M0 definition:
native Linux acceptance in `build.rs`, `sys` locale/mounts, the `LinShell` skeleton with all
21 required `Shell` methods, first removals if any, CI green without `ARKE_UNPORTED`, and the
doc handoff.

Do not start M1 (file operations) in this chat even if M0 goes fast — hand off cleanly so the
next agent gets a green, documented state.

## Warnings from the previous agent

- Never modify files outside `linux/` except the workflow file.
- `crates/indexd` will not compile on Linux — never `--workspace`, never `-p arke-indexd`.
- Keep `source_checks.rs` and workspace lints green; they run on CI.
- UI freeze: no locale/theme/layout edits (see `MIGRATION.md`).
- When replacing an `unported::` stand-in, keep its error semantics (same `ShellError`
  variant) so the UI shows the messages it already has.

## Handoff protocol (do this before you stop)

1. CI green on your last push.
2. Append `HISTORY.md` entry; add `CHANGELOG.md` lines; update `removed-features.md` if you
   removed anything; tick `plan/01-m0.md`; set status in `plan/00-roadmap.md`.
3. Rewrite this `NEXT.md` for the next agent.
4. `git push origin arena/a07e12fd-omafiles`.

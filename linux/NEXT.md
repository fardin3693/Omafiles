# Next agent — CI baseline → portable test suite green

> **Branch:** `arena/a07e12fd-omafiles` · **Repo:** fardin3693/Omafiles (PUBLIC)
> **Handoff:** 2026-12-10, agent 1 · Read `HISTORY.md` (last 3 entries) first.

## Where we are

- `linux/` self-contained workspace builds on CI: **check portable ✓ check app ✓
  build app ✓** (GPUI compiles on Ubuntu 24.04). Toolchain pins `1.100.0`.
- **Portable tests: 67 failures remaining** (were 150+). App tests never ran yet
  (step gated behind portable). CI = GitHub Actions only (sandbox has no Rust).
- Trigger: push touching `linux/**` or the workflow → `gh run watch <id>`; read
  the categorized failures from the `failure report` check run (recipe in
  HISTORY.md — raw logs are unreachable from the sandbox).

## Your task this session

**Goal: `test portable crates` green, then triage the first `app tests` run.**

1. Read the failure report for run on `671af02` (or your fresh push) and work
   the groups in this order (table + diagnoses in HISTORY.md, "Remaining 67"):
   1. **leftover backslash fixtures** — `d:\media` in
      `index_service/tests/build.rs`, relative-chain names (`docs\a.txt`,
      `node_modules\x`) in index/search tests: convert with the recipe (registry
      hive blacklist; never touch `\\?\`).
   2. **gate Windows-subsystem tests** `#[cfg(windows)]`: net (UNC/WSL forms +
      errno-button), link verbatim target, watches (volume/`\\?\`), takeover
      explorer-specific cases, platform shell_new if it reads "New" registrations.
      Log each gated module in `removed-features.md` (M2/M3 replaces it).
   3. **per-test reading** for index/service/search/verify/scrub leftovers —
      messages are in the report (first 15; bump the `[:15]` in
      `.github/scripts/linux-failure-report.py` if you need more).
   4. `notes::the_changelogs_in_the_repo_match` — probably wants git/.changeset
      context; decide: provide it in `linux/` or scope the test to `linux/`.
2. When portable is green the **app tests step runs for the first time** —
   expect a fresh batch (fakes, locale, gpui source checks). Same loop.
3. Keep `linux/.config/nextest.toml` `profile.ci` as the test config (retries,
   junit). CI must stay: nextest (process isolation) + junit → failure report.

## Conventions (unchanged)

- One agent = one phase · UI/UX frozen · append-only docs · `linux/` only ·
  never `--workspace` build/test, never the `lint` alias · removals logged.
- Commit messages explain root cause; revert-with-reason is fine history.
- Definition of done: CI green on `arena/a07e12fd-omafiles`, docs updated,
  `NEXT.md` rewritten for the next agent.

## After green (M0 exit — see `plan/01-m0.md`)

`ARKE_UNPORTED=1` → native Linux build.rs, `sys.rs` (LANG/locale, /proc/mounts),
first `LinShell` 21 methods, first removals. That is the next agent's phase.

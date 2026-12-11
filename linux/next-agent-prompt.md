# Next agent prompt — continue the Arke → Linux (Omarchy) migration

## Your task

Make the Linux app test suite green, then continue M0. Portable tests were fixed in the
preceding session and passed on the source commits; verify them on the current branch.
The app suite ran for the first time and reported 188 failures. Do not start M0 until both
suites pass. The detailed test names and ordered work list are in `NEXT.md` and
`app-test-failures.md`.

## Read in this order

1. `AGENTS.md` — hard rules and scope.
2. `NEXT.md` — current state and immediate work.
3. `HISTORY.md` (latest entry) — what changed and what remains.
4. `MIGRATION.md`, `plan/00-roadmap.md`, `plan/01-m0.md`, `README.md`.

## Context

Arke is a GPU-accelerated Windows file explorer (Rust + GPUI). `linux/` is the isolated
Omarchy migration workspace; the repository root remains the Windows reference. Keep UI,
UX, and locale keys frozen. Prefer Linux equivalents to removals. All migration work stays
in `linux/`, except CI-only changes to `.github/workflows/linux-migration.yml`.

## Current branch and verification

Work only on `arena/a537230e-omafiles`; do not switch or push another branch. CI is the
compiler because this sandbox has no Rust toolchain. Push this branch, check `gh run list
--branch arena/a537230e-omafiles`, and read the `failure report` check run. The workflow
runs portable tests, then app tests, with an optional app-test filter for diagnosis. Always
finish with an unfiltered app suite. Never use `--workspace` or the `lint` alias.

## After both suites pass

Follow `plan/01-m0.md`: make `build.rs` accept Linux without `ARKE_UNPORTED`, implement
Linux locale and `/proc/mounts` roots in `sys`, and add the first `LinShell` implementation.
Log real removals in `removed-features.md`, append to `HISTORY.md`, keep all three
changelogs' version headings aligned if adding changelog entries, update the roadmap, and
rewrite `NEXT.md` for the next handoff. Do not claim M0 done until CI is green.

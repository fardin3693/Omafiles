# Next agent prompt — continue the Arke → Linux (Omarchy) migration

You are taking over an in-progress migration. Read this file first, then the
instruction files it points to. Do not re-discover the project from scratch.

## Your task this turn

**Goal: make the `linux/` workspace's test suite green on CI, then start M0.**

1. Get `test portable crates` to 0 failures (currently **26**, grouped with
   per-group diagnoses in `linux/NEXT.md` — work them in that table's order).
2. Then run/triage the **app tests** (they have never run yet — the step is
   gated behind portable). Expect a fresh batch; same fix loop.
3. When both are green, start **M0** per `linux/plan/01-m0.md`: drop
   `ARKE_UNPORTED`, native-Linux `build.rs`, `sys.rs` (LANG/locale,
   `/proc/mounts` roots), first `LinShell` 21 methods, log first removals.
4. Update `linux/HISTORY.md` (append), `linux/CHANGELOG.md` (version-style
   entries in **all three** changelogs or none), `linux/removed-features.md`,
   and rewrite `linux/NEXT.md` for the agent after you.

## Instruction files (read in this order)

| File | What it gives you |
|------|-------------------|
| `linux/AGENTS.md` | Hard rules: scope, `linux/`-only, UI frozen, doc line caps, safety/locale requirements |
| `linux/NEXT.md` | Current state + the 26-failure group table + "rules learned the hard way" — your working list |
| `linux/HISTORY.md` (last entries) | Root-cause categories, conversion/gating recipes, CI plumbing, past mistakes to not repeat |
| `linux/MIGRATION.md` | Master plan: M0–M4 scope, port surface, what's skipped vs replaced |
| `linux/plan/00-roadmap.md` | Milestone table with status column |
| `linux/plan/01-m0.md` | M0 phase spec (entry/exit, work items) |
| `linux/README.md` | Workspace layout and commands |

## Project context (one paragraph)

Arke is a GPU-accelerated **Windows** file explorer (Rust + GPUI, fork of
Koimsurai/Arke v0.12.3, AGPL-3.0). The user wants it running on **Omarchy
Linux**. All migration work happens in `linux/` (self-contained copy of the
workspace); the repo root stays a pristine Windows reference. UI/UX is frozen;
the inner core/platform layer is being replaced. Final acceptance is the
user's test on real Omarchy hardware — build and test as close to Omarchy as
possible in CI/sandbox along the way.

## How to verify (the sandbox has no Rust toolchain)

- GitHub Actions **is** the compiler: `git push origin arena/dd24b906-omafiles`
  triggers `.github/workflows/linux-migration.yml` (path-filtered to
  `linux/**`). Then `gh run watch <id>` / `gh run list`.
- Read failures from the **failure report** check run (raw logs are
  unreachable from the sandbox):
  `gh api /repos/fardin3693/Omafiles/commits/<sha>/check-runs --jq
  '.check_runs[] | select(.name=="failure report") | .output.summary'`
- Green means: check portable ✓ check app ✓ build app ✓ test portable ✓
  test app ✓. Never build/test with `--workspace` or the `lint` alias
  (indexd is Windows-only).

## State at handoff

- Branch `arena/dd24b906-omafiles`, based on `fee31a86d3b8536dde133b3450a63165eec6b056` of `main`.
- CI checks/builds green; **portable tests: 26 failures** (index 10,
  service 5, search 5, index_service 3, types 2, highlight 1).
- App tests not yet reached. M0 code work not started.
- Nextest `profile.ci` + failure-report check run are the debug loop —
  do not regress them.

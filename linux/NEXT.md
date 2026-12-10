# Next agent — finish the portable test suite (26 left), then app tests

> **Branch:** `arena/a07e12fd-omafiles` · **Repo:** fardin3693/Omafiles (PUBLIC)
> **Handoff:** 2026-12-10, agent 1 · Read `HISTORY.md` (last 4 entries) first.

## Where we are

- CI (GitHub Actions = this branch's compiler; sandbox has no Rust): **check
  portable ✓ check app ✓ build app ✓** green. Toolchain `1.100.0` pinned.
- **Portable tests: 26 failures** at `04588eb` (session started at 150+).
  App tests still gated behind the portable step — they will run for the first
  time once portable is green; expect their own batch.
- Read failures: `gh run watch <id>` then
  `gh api /repos/fardin3693/Omafiles/commits/<sha>/check-runs --jq
  '.check_runs[] | select(.name=="failure report") | .output.summary'`
  (names + first 30 messages; raw logs unreachable from the sandbox).

## Remaining 26 (group → action)

| count | group | next action |
|------:|-------|-------------|
| 10 | `core::index` (build/refresh/tree/search/overlay) | Escaped fixture strings (`"kept\\a.txt"`) may still be unconverted in `index/tests/build.rs` + `tree.rs` — extend the escaped-relative pattern there; `the_first_pass_over_names_finds_the_same` returns no hits (debug index build/search for `C:/proj13` fixture); `refresh_keeps…`/`refresh_lists…` walk-count off by one — read `at()` (`//nas/s` + rel) and the rewalk rules. |
| 5 | `core::service` (network) | `wait_for … ListFailed Offline` timeouts + `probe_trusted` — the Offline/probe flow differs on Linux (NetProbe is app-implemented; Reach handling may be Windows-shaped). Read `network_service` + `Reach`; fix or `cfg(windows)` with a note. |
| 5 | `core::search` | Read messages; likely fixture names or query-vs-path strings — convert only path-like ones (query syntax `docs\report` is NOT a path — see index_query lesson). |
| 3 | `core::index_service` | `exclusion_rules_compare_paths_loosely` (`is_inside_excluded("d:/media/a.mp4")` — trace `path_key`/`key_within` live, the static reading looked correct), `excluded_folders…` (Games not excluded — same root), `a_search_below_a_local_drive…`. |
| 2 | `platform::types` | Read messages; path composition in op names. |
| 1 | `formats::highlight` | Read messages; likely a path-literal leftover. |

## Rules learned the hard way (do not repeat)

- **Query/command/registry strings are not paths**: `docs\report` (index_query),
  `cmd …`, `Software\…` — converting them breaks tests. Path-only conversion,
  hive blacklist, skip files whose `\` is syntax.
- **`\\?\` verbatim stays untouched** (gate the test instead).
- **Never write a file with `open(f,"w").write(open(f).read())`** — truncates to
  0 bytes (once wiped 20+ files; commit `08c020a` was reverted as `5817d33`).
- Convert with line-count assertion; write once; commit message = root cause.
- `linux/CHANGELOG*.md` must keep version-heading parity across languages
  (`notes::the_changelogs_in_the_repo_match` reads `linux/CHANGELOG*.md`).
  Append version-style entries to **all three** or none — narrative lives in
  `HISTORY.md`.
- CI plumbing is in place: nextest `profile.ci` (process isolation), junit at
  `target/nextest/ci/junit.xml`, failure-report check run, check-step error
  annotations. Don't regress these.

## After green (M0 exit — `plan/01-m0.md`)

Drop `ARKE_UNPORTED` (native linux in build.rs), `sys.rs` (LANG/locale,
`/proc/mounts` roots), first `LinShell` 21 methods, first removals → the user
tests on real Omarchy hardware. Conventions unchanged: one agent = one phase,
UI/UX frozen, append-only docs, `linux/` only, never `--workspace`, no `lint`
alias, removals logged with UI entries.

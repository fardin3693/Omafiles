# Next agent — make the Linux app test suite green, then begin M0

> **Branch:** `arena/a537230e-omafiles` · **Handoff:** 2026-12-11 UTC
> Read `AGENTS.md`, `plan/01-m0.md`, and the latest `HISTORY.md` entry first.

## Current state

- The 26 portable failures were addressed: escaped index/tree fixtures, drive-root
  indexing, path exclusion/case semantics, network listing behavior, Rust highlighting,
  and file-operation placement. The equivalent CI run on the source commits passed
  all 590 portable tests. The current branch still needs its own CI run.
- App tests were enabled for the first full run. CI check/build passed, but **188 app
  tests failed** (report from run `48728442440`, commit `0b90df4`). See
  [`app-test-failures.md`](app-test-failures.md) for the names and
  `gh api /repos/fardin3693/Omafiles/commits/<sha>/check-runs --jq
  '.check_runs[] | select(.name=="failure report") | .output.summary'` for details.
- No M0 code is started. Do not begin it until the portable and app test suites both
  pass. No features have been removed.
- `.github/workflows/linux-migration.yml` now triggers on `arena/*` branches, checks
  formatting of changed Rust files, and accepts an optional app-test filter for
  debugging. A full app-test run remains the default.

## Next actions (in order)

1. Push this branch and confirm this branch's CI results; portable tests should be green.
2. Work the app failures in coherent groups. The first failure messages show several
   categories: Linux `Path::is_absolute` vs fake `C:/` paths in API tests; drive/UNC
   semantics in fake filesystem and volume tests; Windows case-insensitive identity;
   Windows-only command/pipeline protocol tests; and NTFS/Recycle Bin behaviors. Prefer
   native Linux fixtures or `#[cfg(windows)]` only when the behavior is truly Windows-only.
   Do not make Linux paths case-insensitive or weaken assertions to silence failures.
3. Use the workflow's `app_test_filter` input to debug a small test group, then run the
   unfiltered suite. Fix production behavior or port the tests; do not disable the app
   test job or leave a permanent filter.
4. Only after both suites are green, continue `plan/01-m0.md`: native Linux build guard,
   `sys` locale/mount roots, then the 21-method `LinShell`. Keep UI frozen and log any
   actual removals.

## Rules / verification

- Current branch is fixed: push only `arena/a537230e-omafiles`.
- Never build `--workspace` or use the `lint` alias (`indexd` is Windows-only).
- `\\?\` verbatim paths and query/command/registry strings are not filesystem path
  fixtures. Keep changelog version headings in parity across all three locales.
- CI is the compiler in this sandbox. Use `gh run list --branch arena/a537230e-omafiles`
  and the `failure report` check run; do not claim green based only on another branch.

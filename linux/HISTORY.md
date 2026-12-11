# HISTORY.md — chronological log (append-only)

Format: one entry per agent session — `## YYYY-MM-DD — <phase/task> — <chat label>` with
sections: **Did**, **Found**, **Decisions**. Newest at the bottom.

---

## 2026-12-10 — Framework setup — agent 1 (chat 1)

**Did:**
- Analyzed the original project (Arke 0.12.3, Rust/GPUI Windows file explorer, 8 crates).
- Created `linux/` as a self-contained workspace copy (crates, tools, third_party, lock,
  configs, changelogs needed by `build.rs` pack step). Root left pristine per user decision.
- Wrote the agent-memory framework: README, AGENTS, MIGRATION, plan/00-roadmap (M0–M4),
  plan/01-m0, NEXT, CHANGELOG, removed-features.
- Adjusted `linux/Cargo.toml` (`default-members = ["crates/app"]`) and
  `linux/rust-toolchain.toml` (dropped the Windows target).
- Added `.github/workflows/linux-migration.yml` (check + build + portable tests on push).

**Found:**
- Sandbox network allowlist blocks `static.rust-lang.org`, `index.crates.io`,
  `deb.debian.org` (TLS reset) and no Rust toolchain is installed → local compile is
  impossible; GitHub (`gh`, authed as repo owner) is reachable → CI is the compiler.
- `RealFs`/`arke-core` listing is already portable (std fallbacks) → read-only browsing
  works even with unported stand-ins; the port surface is the `Shell` trait (21 required
  methods), `sys`, and `crates/platform/src/windows` (43.5k lines).
- CI's existing `ci.yml` only triggers on `main`/PRs — our branch needs its own workflow.
- `build.rs` packs `CHANGELOG*.md` + `THIRD_PARTY_LICENSES.md` from the workspace root and
  `build_info.rs` includes `THIRD_PARTY_NOTICES.md` → these were copied into `linux/`.

**Decisions:**
- Verification = GitHub Actions + user's final Omarchy test (user-approved options).
- Windows-only features with no Linux meaning → remove and log in `removed-features.md`;
  migrate everything else (user instruction).
- indexd stays a workspace member (keeps `Cargo.lock` byte-stable for `--locked`) but is
  never built on Linux until M3.

## 2026-12-10 · agent 1 · continued — CI baseline iteration (runs 1–7)

GitHub Actions is the compiler for this branch (sandbox has no Rust toolchain and
cannot reach static.rust-lang.org / index.crates.io). The workflow
`.github/workflows/linux-migration.yml` (path-filtered to `linux/**`) ran 7 times;
each push produced a categorized failure report the sandbox can read through
`gh api /repos/<owner>/<repo>/commits/<sha>/check-runs` (check run name:
`failure report`; raw Actions logs are unreachable from the sandbox — allowlist).

State after run 7 (commit 671af02): **check portable / check app / build app GREEN**
(GPUI compiles on Ubuntu), **portable tests 67 failures** (was 150+), app tests not
yet reached (gated by portable step).

### Root causes found and fixed (all four categories)

1. **Backslash path literals in tests** — `PathBuf` joins with `/` on Linux, so
   fixtures written as `r"C:\a\b"` never split into components (and the Windows
   root `take(2)` logic sees one bogus component). Fixed by converting ~7,000 raw
   string literals to forward slashes: drive `r"C:\..."`/`r"d:\..."` (any letter),
   UNC `r"\\nas\..."` → `//nas/...`, root-relative `r"\parent\..."` → `/parent/...`,
   escaped `"C:\\..."`, relative chains `r"docs\a.txt"` → `docs/a.txt` (registry
   hives Software/Classes/CLSID/HK* must be EXCLUDED from relative conversion).
   Scope: pure test files, shared `tests.rs` fixtures, and `mod tests` regions
   inside production files (line-count asserted per block; verbatim `\\?\` left
   untouched — Windows-only semantics).
2. **Windows-semantics tests gated with `#[cfg(windows)]`** — folder_handler +
   machine (Windows registry/COM/registry command strings; subsystem replaced in
   M2), dirsize file-table tests (read the NTFS MFT through the journal — no Linux
   equivalent), frecency case-merge tests (`C:\fresh` == `C:\FRESH` is Windows
   identity; `path::key` is case-sensitive on Linux **by design** — see
   path.rs doc comment), failure::retry case-variant path (same-case instead).
3. **Static-state races** — `format::type_label` reads `WINDOWS_LANGUAGE` statics
   that the locale initializer flips; threaded `cargo test` raced it. Fixed by
   switching CI to **cargo-nextest** with the workspace's `ci` profile (process
   isolation — the same reason upstream runs nextest; retries + junit.xml come
   from `.config/nextest.toml`).
4. **CI plumbing bugs fixed en route** — rust-cache `workspaces: linux`; GitHub
   annotation 4 KB cap (names only, head-45); `$GITHUB_STEP_SUMMARY` not readable
   anonymously; nextest writes junit to `target/nextest/ci/junit.xml` (not CWD);
   failure report check-run via `checks:write` (64 KB, names + first 15 messages).

### Remaining 67 failures (grouped, for the next agent)

| count | group | diagnosis / next action |
|------:|-------|-------------------------|
| 17 | `core::takeover` | Explorer takeover classification — Windows semantics (CLSIDs, explorer args, drive roots). Read messages; gate the explorer-specific tests `cfg(windows)` (M2 replaces with XDG), keep generic bypass/selected-names logic portable. |
| 13 | `core::search` | Mixed: some fixtures still use backslash *names* (relative chains), content/pinyin tests may need `iconv`-free assumptions. Read messages, convert leftovers (registry blacklist), fix per test. |
| 6 | `core::index` | `D:\` fixtures still unconverted in some helpers; `refresh`/`overlay`/`tree` need per-test reading (one expects a `.cache\new.bin`-style name). |
| 5 | `core::service` | probe/watch timing + UNC-ish listings; read messages. |
| 4 | `core::watches` | Volume/verbatim (`\\?\`) semantics — likely `cfg(windows)` whole group (M3 inotify replaces the subsystem). |
| 4 | `core::net` | UNC/WSL path forms (`\\nas`, `\\wsl$`) + errno→button mapping (Windows code 5 vs Linux EIO). Gate UNC/WSL tests `cfg(windows)`; errno mapping is an M2 production task. |
| 3+2+1 | `platform::shell_new/types/paths` | registration reads + path composition; read messages (shell_new may need `cfg(windows)` — it reads Windows "New" registrations). |
| 3 | `core::index_service` | `d:\media` literal in build.rs (pure test file missed by region sweep) + exclusion/listing leftovers. |
| 2+2 | `verify`, `scrub` | read messages; likely path-literal leftovers. |
| 2 | `core::link` | `..\` relative target (convert) + `\\?\` verbatim target (gate `cfg(windows)`). |
| 1 each | `rank`, `formats::markdown`, `notes::changelogs` | read messages; notes test may want git/.changeset context absent in `linux/`. |

### Recipes (copy-paste for the next agent)

- **Convert literals** (python): patterns `r"(\\\\(?!\?)[^"]*)"` UNC,
  `r"(\\(?!\\)[^"]*)"` root, `r"([a-zA-Z]:[^"]*)"` drive, `"([a-zA-Z]:\\\\[^"]*)"`
  escaped, `r"([A-Za-z0-9_.\-]+(\\[A-Za-z0-9_.\-]+)+)"` relative chains —
  EXCLUDE registry hives; never touch `\\?\`; assert line counts; write files once
  (a truncating `open(w).write(open(f).read())` once emptied 20+ files — reverted).
- **Gate tests**: `#[cfg(all(test, windows))]` for whole modules,
  `#[cfg(windows)]` per test for single cases.
- **Read a run**: `gh run watch <id>`; report via
  `gh api /repos/fardin3693/Omafiles/commits/<sha>/check-runs --jq '.check_runs[] | select(.name=="failure report") | .output.summary'`.
- **Push trigger** only fires on `linux/**` + the workflow file paths.

### Also done in this stretch

- App test suite converted (4,426 literals, 107 files) — ready for its first run
  once portable is green; expect its own failure batch (fakes, gpui source checks).
- `removed-features.md`, `NEXT.md`, `CHANGELOG.md` kept current; next entry is
  "portable test suite green".

## 2026-12-10 · agent 1 · continued — 150 → 26 portable failures

Further CI iterations (runs on 671af02 … 04588eb): converted embedded test
regions twice more (relative chains, `%VAR%` starts, space segments, escaped
`"kept\\a.txt"` fixtures), gated whole Windows subsystems (`takeover`,
`watches`, `shell_new` test modules; net UNC/WSL/errno tests; link verbatim;
rank profile bonus), restored index_query **query-syntax** strings the sweep had
wrongly converted, and reset `linux/CHANGELOG.md` to mirror the root en
changelog (notes parity test reads `linux/CHANGELOG*.md`). Two process notes:
a truncating write once emptied 20+ files (reverted `5817d33`), and `gate()`
once emitted `#\[test\]` (fixed `ef8a5d8`) — both recipes now guard against it.
**State: 26 failures** (index 10, service 5, search 5, index_service 3, types 2,
highlight 1) with per-group next actions in `NEXT.md`.

## 2026-12-11 — Portable fixes and first app-test triage — arena/a537230e

**Did:**
- Continued the 26-failure repair using Linux-native fake-path and index/tree fixture
  corrections, exclusion/case behavior, service/network handling, and portable type and
  highlighting expectations.
- Improved Linux test infrastructure: CI now runs on `arena/*`, reports formatting
  diagnostics, and supports an optional app-test filter while retaining a full default run.
- Enabled previously gated app tests where their behavior is not Windows-only, and fixed
  Unix-specific fake icon/share path assumptions and test formatting.
- Rewrote `NEXT.md` and `next-agent-prompt.md` to hand off the newly exposed app-suite work.

**Found:**
- The source commits passed 590 portable tests in CI, but this branch still needs its own
  verification run.
- The first full app run (run `48728442440`, commit `0b90df4`) had 188 failures. Initial
  diagnostics cluster around Windows drive/UNC paths used as fake Linux `PathBuf`s, Windows
  case-insensitive identity, Windows command-pipe conventions, and NTFS/Recycle Bin tests.
  A few failures also expose Linux-specific contracts such as `Path::is_absolute`.
- No Linux native build, `sys`, or `LinShell` code has been started; no features were removed.

**Decisions:**
- Do not start M0 until both test suites pass, as required by the phase prompt.
- Do not weaken Linux path semantics or add broad Windows-only test gates just to obtain a
  green count. Prefer native Linux fixtures, real platform behavior, or narrow gates for
  behavior with no Linux meaning.
- No changelog entries yet: this session is test/CI groundwork, and version-style entries
  must keep all three locale changelogs aligned. `removed-features.md` remains unchanged.

## 2026-12-11 — Current-branch CI verification — arena/a537230e

**Did:** Ran `linux-migration.yml` on the active branch after fixing changed-file Rust
formatting caught by CI.

**Found:** Run `48744400095` (`88745da`) passed formatting, portable/app checks, app build,
and all 590 portable tests. The full app test job ran and failed with 188 failures; the
current failure report and names are saved in `app-test-failures.md`. This confirms the
portable suite is green on this branch, while the overall migration baseline remains red.

**Decisions:** M0 remains blocked by the app suite. Keep the full app test run enabled;
use filtering only while diagnosing groups, then return to an unfiltered run.

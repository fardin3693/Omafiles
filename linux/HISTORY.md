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

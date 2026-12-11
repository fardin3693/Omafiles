# Arke → Linux (Omarchy) migration workspace

This folder is a **self-contained copy of the Arke workspace** that is being ported to Linux.
The root of the repository is the untouched Windows original — read it for reference, never
modify it. All porting work happens here.

## File map (read in this order)

| File | What it is | Size rule |
|---|---|---|
| [`NEXT.md`](NEXT.md) | **Start here.** Handoff state + the prompt for the current phase | rewritten each handoff, ≤ 80 lines |
| [`plan/00-roadmap.md`](plan/00-roadmap.md) | All phases M0–M4, status column | edited in place, ≤ 100 lines |
| [`plan/01-m0.md`](plan/01-m0.md) | Task checklist of the active phase | one file per phase, ≤ 100 lines |
| [`MIGRATION.md`](MIGRATION.md) | Master instruction: goal, UI freeze, architecture rules | stable, ≤ 170 lines |
| [`AGENTS.md`](AGENTS.md) | Rules of engagement for every agent/chat | stable, ≤ 130 lines |
| [`HISTORY.md`](HISTORY.md) | Chronological log: what each agent did and found | append-only |
| [`CHANGELOG.md`](CHANGELOG.md) | Terse change entries (what changed, where) | append-only |
| [`removed-features.md`](removed-features.md) | Every removed Windows-only feature: name + one line | append-only |

One agent = one phase (or one sub-task). Never do a whole phase "in your head": check items
off in `plan/…`, log in `HISTORY.md`/`CHANGELOG.md`, rewrite `NEXT.md`, push, get CI green.

## Build (on your Omarchy machine)

```bash
cd linux
# system deps (Arch): sudo pacman -S --needed rustup wayland libxkbcommon libxkbcommon-x11 \
#   libx11 libx11-xcb libxcb fontconfig alsa-lib vulkan-icd-loader openssl zstd pkg-config
cargo build -p arke-app                    # dev build (toolchain 1.100.0 auto-pinned)
cargo run   -p arke-app                    # run it
cargo build -p arke-app --profile release-fast   # fast release (avoid --release: fat LTO, slow)
cargo test  -p arke-core -p arke-formats -p arke-remote -p arke-platform -p arke-notes
```

Do **not** run `cargo … --workspace` or the `lint` alias: `crates/indexd` is Windows-only
(NTFS) and will not compile on Linux until phase M3.

## Verification inside agent chats (this sandbox)

The agent sandbox blocks `static.rust-lang.org` and `index.crates.io`, so it cannot compile
Rust locally. Verification is done by **GitHub Actions**:

```bash
git push origin "$(git branch --show-current)"  # triggers .github/workflows/linux-migration.yml
gh run watch   # or inspect the `failure report` check run
```

CI runs formatting, portable/app checks, `cargo build -p arke-app`, portable-crate tests,
and the full app test suite on Ubuntu with `ARKE_UNPORTED=1` until M0. An optional app-test
filter is only for debugging; a phase is done only when the unfiltered run is green.
Final acceptance is tested by the user on a real Omarchy device (`HISTORY.md` records
feedback).

# removed-features.md — Windows-only features removed during the Linux port (append-only)

Every removal gets one entry. Also list the UI entries (settings rows, menu items, buttons)
that disappear with it, so the UI freeze audit in M4 can cross-check against this file.

**Format:**
```
### <feature name>
- Phase: M<0-4>
- Where it lived: <crate/module path>
- Why it has no meaning on Linux: <one line>
- UI affected: <locale key / settings row / menu item, or "none">
- Replacement (if any): <Linux equivalent or "none">
```

---

**Status: no features removed yet.** (M0 not started — see `plan/01-m0.md`.)

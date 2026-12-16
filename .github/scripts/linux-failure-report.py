#!/usr/bin/env python3
"""Turn a cargo-nextest junit.xml into agent-readable failure output.

Used by .github/workflows/linux-migration.yml: the agent sandbox cannot fetch raw logs,
so failed test names go into a ~4 KB annotation and the full failure messages (captured by
nextest's `store-failure-output`) into a check run the sandbox can read via api.github.com.

usage: parse-junit.py <junit.xml> <label> <annotation-out> <report-out>
exit:  0 always (the caller keeps cargo's exit code)
"""
import sys
import xml.etree.ElementTree as ET

xml_path, label, ann_out, report_out = sys.argv[1:5]

try:
    root = ET.parse(xml_path).getroot()
except Exception as exc:  # missing or malformed: say so in the annotation
    with open(ann_out, "w") as fh:
        fh.write(f"::error title={label} tests failed::junit.xml unreadable: {exc}\n")
    sys.exit(0)

failures = []
for case in root.iter("testcase"):
    for child in case:
        if child.tag in ("failure", "error"):
            name = f"{case.get('classname', '')}::{case.get('name', '')}"
            text = (child.get("message") or "") + "\n" + (child.text or "")
            # nextest repeats the panic header twice in a row; keep one copy so every message fits.
    kept = []
    for line in text.splitlines():
        if not line or (kept and line.strip() == kept[-1].strip()):
            continue
        kept.append(line)
    failures.append((name, "\n".join(kept)))

with open(report_out, "w") as fh:
    fh.write(f"# {label} test failures ({len(failures)})\n")
    fh.write("\n## all failed tests\n")
    for name, _ in failures:
        fh.write(f"- {name}\n")
    fh.write(f"\n## failure messages ({len(failures)})\n")
    for name, text in failures:
        fh.write(f"\n## {name}\n```\n{text[:450]}\n```\n")

# Annotation: names only (GitHub caps annotation messages near 4 KB).
names = " | ".join(name for name, _ in failures[:45])
if len(failures) > 45:
    names += f" | +{len(failures) - 45} more"
esc = names.replace("%", "%25").replace("\n", " ").replace("\r", "")
with open(ann_out, "w") as fh:
    fh.write(f"::error title={label} tests failed::{len(failures)} failed: {esc}\n")

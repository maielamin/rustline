#!/usr/bin/env python3
"""Check that a pull request description follows AGENTS.md."""
import json
import os
import re
import sys

IMAGE = re.compile(r"!\[[^\]]*\]\([^)\s]+\)|<img\s[^>]*src=", re.I)
CHECKS = ("Clear", "Intentional", "Tested", "Logged")


def problems(body):
    body = re.sub(r"<!--.*?-->", "", body or "", flags=re.S).replace("\r\n", "\n")
    main, _, playbook = body.partition("## Playbook check")
    parts = re.split(r"^### (\d+)\.[ \t]*(.*)$", main, flags=re.M)
    found = []
    if len(parts) == 1:
        found.append("no numbered change, such as '### 1. What the reader now sees'")
    for number, title, text in zip(parts[1::3], parts[2::3], parts[3::3]):
        lines = [x.strip() for x in text.splitlines() if x.strip()]
        rows = [x for x in lines if x.startswith("|")]
        prose = [x for x in lines if not x.startswith("|") and x != "No visual change."]
        if not title.strip():
            found.append(f"change {number} has no title")
        if not prose:
            found.append(f"change {number} has no explanation")
        if "No visual change." in lines:
            continue
        if not any(x.startswith("| Before | After |") for x in rows):
            found.append(f"change {number} needs a Before | After table, or 'No visual change.'")
        elif not any(
            len(cells) >= 2 and IMAGE.search(cells[0]) and IMAGE.search(cells[1])
            for cells in (x.strip("|").split("|") for x in rows)
        ):
            found.append(f"change {number} needs a picture in both Before and After")
    for name in CHECKS:
        if not re.search(rf"^- \*\*{name}:\*\*[ \t]*\S", playbook, re.M):
            found.append(f"Playbook check: '{name}' is missing or empty")
    return found


def selftest():
    end = "\n## Playbook check\n" + "".join(f"- **{c}:** yes\n" for c in CHECKS)
    table = "\n| Before | After |\n|---|---|\n| ![a](a.png) | ![b](b.png) |\n"
    visual = "### 1. The button has more room\n\nEasier to press.\n" + table + end
    template = open(os.path.join(os.path.dirname(__file__), "../.github/pull_request_template.md")).read()
    cases = [
        ("passes a visual change", visual, True),
        ("passes a change with no visuals", "### 1. Faster check\n\nIt skips old files.\n\nNo visual change.\n" + end, True),
        ("blocks an empty description", "", False),
        ("blocks the unfilled template", template, False),
        ("blocks a missing picture", visual.replace("![b](b.png)", "later"), False),
        ("blocks a missing table", visual.replace(table, ""), False),
        ("blocks a missing explanation", visual.replace("Easier to press.", ""), False),
        ("blocks a missing Playbook check", visual.replace(end, ""), False),
        ("blocks a second change with no pictures", visual.replace(end, "\n### 2. New colour\n\nCalmer.\n" + end), False),
    ]
    bad = 0
    for name, body, want in cases:
        ok = (not problems(body)) == want
        bad += not ok
        print(("ok    " if ok else "WRONG ") + name)
    return bad


def main():
    if "--selftest" in sys.argv:
        return 1 if selftest() else 0
    if "--event" in sys.argv:
        with open(os.environ["GITHUB_EVENT_PATH"]) as f:
            pr = json.load(f)["pull_request"]
        if pr["user"]["login"] == "dependabot[bot]":
            print("SKIPPED: automatic update, no description check")
            return 0
        body = pr["body"]
    else:
        body = sys.stdin.read()
    found = problems(body)
    print("FAIL\n" + "\n".join(found) if found else "PASS")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())

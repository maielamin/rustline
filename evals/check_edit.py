#!/usr/bin/env python3
"""Pass only if one number on one line changed and every other byte is the same."""
import argparse
import re
import sys
from pathlib import Path


def check(before, after, line, old, new):
    """Return None on a pass, or the reason it failed."""
    if old == new:
        return "old and new are the same number"
    a, b = before.splitlines(True), after.splitlines(True)
    if not 1 <= line <= len(a):
        return f"line {line} does not exist"
    if len(a) != len(b):
        return "lines were added or removed"
    for n, (x, y) in enumerate(zip(a, b), 1):
        if n != line and x != y:
            return f"line {n} also changed"
    source, result = a[line - 1], b[line - 1]
    if source == result:
        return "nothing changed"
    number = re.compile(rb"(?<![\w.])" + re.escape(old.encode()) + rb"(?![\w.])")
    for m in number.finditer(source):
        if source[: m.start()] + new.encode() + source[m.end():] == result:
            return None
    return f"line {line} is not a clean {old} to {new} change"


def selftest():
    src = b"div()\n    .px(px(8.))\n    .gap(px(8))\n"
    good = src.replace(b"px(8))", b"px(16))")
    cases = [
        ("clean change", good, 3, True),
        ("nothing changed", src, 3, False),
        ("another line changed", good.replace(b"div()", b"div( )"), 3, False),
        ("wrong number written", src.replace(b"px(8))", b"px(17))"), 3, False),
        ("extra text on the line", good.replace(b"16))", b"16)) "), 3, False),
        ("line added", good + b"\n", 3, False),
        ("line endings changed", good.replace(b"\n", b"\r\n"), 3, False),
        ("wrong line", good, 2, False),
    ]
    bad = 0
    for name, after, line, want in cases:
        ok = (check(src, after, line, "8", "16") is None) == want
        bad += not ok
        print(("ok    " if ok else "WRONG ") + name)
    return bad


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("before", nargs="?")
    p.add_argument("after", nargs="?")
    p.add_argument("--line", type=int)
    p.add_argument("--from", dest="old")
    p.add_argument("--to", dest="new")
    p.add_argument("--selftest", action="store_true")
    a = p.parse_args()
    if a.selftest:
        return 1 if selftest() else 0
    if None in (a.before, a.after, a.line, a.old, a.new):
        p.error("need before, after, --line, --from and --to")
    why = check(Path(a.before).read_bytes(), Path(a.after).read_bytes(), a.line, a.old, a.new)
    print(f"FAIL: {why}" if why else "PASS")
    return 1 if why else 0


if __name__ == "__main__":
    sys.exit(main())

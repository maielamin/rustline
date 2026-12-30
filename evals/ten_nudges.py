#!/usr/bin/env python3
"""Evals 1 and 2: nudge a copy of the example 10 times. Check each edit, then build it."""
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from check_edit import check

ROOT = Path(__file__).resolve().parent.parent
FILE = "examples/one-button/src/lib.rs"
VALUES = [9, 10, 12, 16, 100, 0, 7, 24, 31, 48]
# The copy builds into the project's own target folder, so it reuses the crates already built there.
ENV = {"CARGO_TARGET_DIR": str(ROOT / "target"), **os.environ}


def cargo(*args, cwd):
    return subprocess.run(["cargo", *args], cwd=cwd, env=ENV, capture_output=True, text=True)


def main():
    edits = builds = 0
    with tempfile.TemporaryDirectory() as folder:
        copy = Path(folder).resolve() / "rustline"
        shutil.copytree(ROOT, copy, ignore=shutil.ignore_patterns("target", ".git"))
        source = copy / FILE
        lines = source.read_text().splitlines()
        number = next(i for i, x in enumerate(lines) if ".px(px(" in x) + 1
        button = next(i for i in range(number, 0, -1) if "div()" in lines[i - 1])
        column = lines[button - 1].index("div()") + 1
        old = lines[number - 1].split("px(px(")[1].split(".")[0]
        for new in map(str, VALUES):
            before = source.read_bytes()
            run = cargo("run", "-q", "-p", "rustline", "--example", "set_side_padding", "--",
                        str(copy), FILE, str(button), str(column), new, cwd=copy)
            why = run.stderr.strip() or check(before, source.read_bytes(), number, f"{old}.", f"{new}.")
            build = cargo("build", "-q", "-p", "one-button", cwd=copy)
            edits += not why
            builds += build.returncode == 0
            print(f"{old:>3} to {new:>3} px: edit {'FAIL ' + why if why else 'ok'}, "
                  f"build {'ok' if build.returncode == 0 else 'FAIL'}")
            old = new
    total = len(VALUES)
    print(f"{edits} of {total} edits clean, {builds} of {total} builds passed")
    return 0 if edits == builds == total else 1


if __name__ == "__main__":
    sys.exit(main())

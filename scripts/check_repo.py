#!/usr/bin/env python3
"""Block secrets and personal details. Reads what Git has staged or tracked."""
import re
import subprocess
import sys

RULES = {
    "private key": r"-----BEGIN [A-Z ]*PRIVATE KEY-----",
    "AWS key": r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",
    "GitHub token": r"\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})",
    "API key": r"\bsk-[A-Za-z0-9_-]{20,}",
    "Google key": r"\bAIza[0-9A-Za-z_-]{35}",
    "Slack token": r"\bxox[abprs]-[A-Za-z0-9-]{10,}",
    "personal folder path": r"(?:/Users/|/home/|[A-Z]:\\Users\\)[A-Za-z0-9._-]+",
    "email address": r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}",
}
RULES = {name: re.compile(p) for name, p in RULES.items()}
OK_EMAIL = re.compile(r"(?:^git@github\.com|^noreply@.+|@users\.noreply\.github\.com|@example\.(?:com|org))$")
BAD_FILE = re.compile(r"(?:^|/)(?:\.env(?!\.example$)[^/]*|id_(?:rsa|ed25519)|[^/]+\.(?:pem|p12|pfx|key|mobileprovision))$")


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True).stdout


def scan(path, text):
    """Return (line, reason) pairs. Never returns the matched text."""
    found = [(0, "file type not allowed")] if BAD_FILE.search(path) else []
    for n, line in enumerate(text.splitlines(), 1):
        for name, rule in RULES.items():
            for m in rule.finditer(line):
                if name == "email address" and OK_EMAIL.search(m.group()):
                    continue
                found.append((n, name))
    return found


def selftest():
    # Joined at run time so this file does not trip its own rules.
    bad = {
        "private key": "-----BEGIN " + "PRIVATE KEY-----",
        "AWS key": "AKIA" + "A" * 16,
        "GitHub token": "ghp_" + "a" * 36,
        "API key": "sk-" + "a" * 24,
        "Google key": "AIza" + "a" * 35,
        "Slack token": "xoxb-" + "1" * 12,
        "personal folder path": "/Users/" + "someone/code",
        "email address": "someone" + "@" + "mail.com",
    }
    results = [(f"blocks {k}", k in [r for _, r in scan("a.txt", v)]) for k, v in bad.items()]
    results += [(f"blocks {f}", bool(scan(f, ""))) for f in (".env", "app/.env.local", "cert.pem")]
    results += [
        ("allows .env.example", not scan(".env.example", "")),
        ("allows normal code", not scan("a.rs", ".gap(px(16.))")),
        ("allows private GitHub email", not scan("a.txt", "x" + "@users.noreply.github.com")),
    ]
    for name, ok in results:
        print(("ok    " if ok else "WRONG ") + name)
    return sum(not ok for _, ok in results)


def main():
    if "--selftest" in sys.argv:
        return 1 if selftest() else 0
    problems = []
    paths = [p for p in git("ls-files", "--cached", "-z").decode().split("\0") if p]
    for path in paths:
        text = git("show", f":{path}").decode("utf-8", "replace")
        problems += [f"{path}:{n}: {why}" for n, why in scan(path, text)]
    if "--commit" in sys.argv:
        for who in ("GIT_AUTHOR_IDENT", "GIT_COMMITTER_IDENT"):
            email = git("var", who).decode().split("<")[1].split(">")[0]
            if not email.endswith("@users.noreply.github.com"):
                problems.append(f"{who}: use your GitHub private email address")
    if problems:
        print("FAIL\n" + "\n".join(problems))
        return 1
    print(f"PASS: {len(paths)} files checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())

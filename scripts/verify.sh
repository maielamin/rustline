#!/bin/sh
# Run every check. A change is not finished until this prints VERIFY PASS.
# --repo-only skips the app, for computers that can't build it.
set -e
cd "$(dirname "$0")/.."
python3 scripts/check_repo.py --selftest
python3 scripts/check_pr.py --selftest
python3 evals/check_edit.py --selftest
python3 scripts/check_repo.py
if [ "$1" = "--repo-only" ]; then
    echo "REPO CHECKS PASS. The app was NOT checked."
    exit 0
fi
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 evals/ten_nudges.py
echo "VERIFY PASS"

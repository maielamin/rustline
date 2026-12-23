#!/bin/sh
# Run every check. A change is not finished until this prints VERIFY PASS.
set -e
cd "$(dirname "$0")/.."
python3 scripts/check_repo.py --selftest
python3 scripts/check_pr.py --selftest
python3 evals/check_edit.py --selftest
python3 scripts/check_repo.py
echo "VERIFY PASS"

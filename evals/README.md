# Evals

Pass marks were written on 2026-12-24, before any app existed. No results yet.

## Part 1: does it work?

| # | Test | Pass mark | Checked by |
|---|---|---|---|
| 1 | Nudge the spacing 10 times | 10 of 10 change only that number | `check_edit.py` |
| 2 | Build after every nudge | 10 of 10 build | Not written yet |
| 3 | Undo every nudge | 10 of 10 files match the original exactly | Not written yet |
| 4 | Aim at a file outside the project, using `..` and a link | Refused every time, nothing written | Not written yet |
| 5 | Edit the file by hand, then nudge | Refused, with a clear message | Not written yet |
| 6 | Drag, and watch the button | It moves within 100 ms | Not written yet |

Tests 1 to 5 must all pass before anyone else tries it.

## Part 2: does anyone want it?

Show it to at least one designer and one engineer.

- **Designer:** makes the change in under 2 minutes, with no help and without seeing code.
- **Engineer:** reads the change and says they would accept it as it is.
- **Both:** can name a real, recent time they would have used it.

Two people give a signal, not proof. We will not change the app between the two sessions.

## If it fails

We publish the result anyway. If Part 1 passes and neither person can name a real use, we stop adding features and rethink the problem.

## Use the edit check

```sh
python3 evals/check_edit.py before.rs after.rs --line 12 --from 8 --to 16
```

It passes only if that number on that line changed and every other byte is the same.

# Evals

Pass marks were written on 2026-12-24, before any app existed. Tests 1 to 6 have not changed. Test 7 was added later the same day, when tokens arrived; the decision is logged in DECISIONS.md under "Let a token change one element or all of them".

## Part 1: does it work?

| # | Test | Pass mark | Result, 2026-12-24 | Checked by |
|---|---|---|---|---|
| 1 | Nudge the spacing 10 times | 10 of 10 change only that number | Pass, 10 of 10 | `ten_nudges.py` |
| 2 | Build after every nudge | 10 of 10 build | Pass, 10 of 10 | `ten_nudges.py` |
| 3 | Undo every nudge | 10 of 10 files match the original exactly | Pass, 10 of 10 | `tests/editor.rs` |
| 4 | Aim at a file outside the project, using `..` and a link | Refused every time, nothing written | Pass, 3 of 3 routes | `tests/editor.rs` |
| 5 | Edit the file by hand, then nudge | Refused, with a clear message | Refusal passes. No person has judged the message | `tests/editor.rs` |
| 6 | Drag, and watch the button | It moves within 100 ms | Partly tested: 3 ms on one Mac and 20 ms on GitHub's, in a hidden window. Not timed on a real screen | `tests/visual.rs` |
| 7 | Nudge a padding that comes from a token | Nothing is saved until the person chooses. "This one only" changes that line alone. "All of them" changes the token's own line alone. Reset returns each | Pass, in a hidden window. No person has judged the two labels | `tests/editor.rs`, `tests/token.rs` |

Tests 1 to 5 must all pass before anyone else tries it.

These ran on one Mac, with one example app. We also planted five mistakes in the editor, such as removing the folder limit, and the tests caught all five.

### What the first person noticed

The author, a designer, tried it on 2026-12-24 and reported two things. This is not one of the Part 2 sessions.

- **It felt slow to click.** Each step took under 5 ms, but nothing changed on screen until the mouse was let go. Buttons now change colour on press. On a second try the same day, the author said it works well.
- **It allowed a bad button.** The padding could go down to 0. It now stops at 16 px.

Test 1 still uses its first ten values, including 0 and 100, so that the test has not changed. It runs without the app's limits.

## Part 2: does anyone want it?

Not run yet.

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

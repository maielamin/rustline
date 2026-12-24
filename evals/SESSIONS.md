# Sessions

How we run Part 2 of [the evals](README.md). Written before the first session, so the questions cannot drift towards the answer we want.

## Before

- Find people through a role, not a name. Record them as "Designer 1" and "Engineer 1".
- Ask about the past first. Do not show the app until the questions in "Warm up" are done.
- One person runs the session. Nobody helps the designer during the task.

## Warm up (5 minutes)

1. Tell me about the last time you wanted a small change to spacing or size in an app you work on.
2. What happened next? Who changed it, and how long did it take?
3. What did you use to explain the change?

If they cannot name a real time, write that down. It counts against the idea.

## Designer task (2 minutes, timed)

"The button on the left looks cramped. Make it look right."

- Start the timer when they first touch the app. Stop it when they say they are done.
- Do not point at the panel or say "padding".
- Pass: done in under 2 minutes, with no help, without opening code.

## Engineer task

Show the diff and nothing else.

- "Would you accept this as it is? If not, what would you need?"
- Pass: they would accept it without changes.

## Close (3 minutes)

1. When would you have used this in the last month?
2. What would stop your team using it?
3. Who else should we talk to? (Roles only.)

## Record

| Person | Task time | Help given | Accept as is | Real recent use | Notes |
| --- | --- | --- | --- | --- | --- |
| Designer 1 | | | n/a | | |
| Engineer 1 | n/a | n/a | | | |

Keep raw notes private. Publish only this table and a short summary, with no names.

## Scoring the sessions

Version 1. Change the version number whenever a rule below changes.

### Pass or fail

- **Pass:** the designer changed the spacing, and the code diff changed that one number and nothing else, within 2 minutes.
- **Fail:** they gave up, asked for help, ran out of time, or the diff touched anything else.
- **Edge cases:** if the app crashed, mark it Fail and note "crash". If the designer was happy but the diff was wrong, mark it Fail.

### Find the failures first

After each session, write down every moment the designer got stuck, in their words. After three sessions, group the notes into a few types of failure. Fix the biggest group first.

### A second person marks the first sessions

A second person marks the first two sessions on their own, then you compare. If you disagree, the rules above are too vague. Tighten them and raise the version.

## Automated checks

The edit is ordinary code, not AI, so the same input always gives the same output. One run per case is enough.

- **Golden files.** Each case has a source file before and the expected file after. The test compares them exactly.
- **Only the number changes.** The diff touches one literal on one line. Formatting and comments stay as they were.
- **Refuse when unsure.** If the value is computed, or comes from a variable or a macro, Rustline makes no edit and says why. This case has its own test.
- **Round trip.** Dragging back to the original value gives back the original file.
- **Run in CI.** These run in `./scripts/verify.sh` once the app in PR #1 is merged.

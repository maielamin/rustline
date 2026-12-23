# AGENTS.md

Rules for anyone, person or AI agent, working on Rustline. Start with [README.md](README.md), then [DECISIONS.md](DECISIONS.md).

## Never

- Never commit a key, a password, a personal email address or a personal folder path.
- Never name a client, an employer or a research participant. Use a role, such as "a designer".
- Never skip a check to get a change in. Fix the cause.
- Never push to `main`. Open a pull request. A person merges it.
- Never change a pass mark in [evals/README.md](evals/README.md) without logging it in DECISIONS.md.

## Always

- **Keep it small.** One change per pull request. Do not stack pull requests.
- **Log decisions.** Add the entry in the same pull request, beside a related entry. Include what we chose to leave alone.
- **Keep the story going.** When the direction changes, add a step to "The story so far".
- **Label claims** verified, hypothesis or unknown, and link the source.
- **Prove a new check can fail.** Plant the mistake and watch the check catch it.
- **Verify before saying done.** Run `./scripts/verify.sh` and look for `VERIFY PASS`. If something was not tested, say so.
- **Write plainly.** British spelling, short sentences, no long dashes.

## Pull requests

`scripts/check_pr.py` checks the first four points on GitHub.

1. Number each change: `### 1. What the reader now sees`.
2. Follow it with one or two clear sentences.
3. If it can be seen, add a table that starts `| Before | After |`, with a picture in each. Any third picture goes in the same table, under its own heading.
4. If it cannot be seen, write `No visual change.` under that item. End with a `## Playbook check` section.
5. Crop pictures to the change. Take Before from `main`, not from memory.
6. Keep pictures on a separate `pr-assets` branch, so they stay out of the code.
7. Before handing over: bring in the latest `main`, rerun the checks, and confirm GitHub says it can merge.

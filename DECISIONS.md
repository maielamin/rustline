# Decisions

Each entry says what we chose and why. Claims are marked **verified** (we saw it at the source), **hypothesis** (we think so) or **unknown**.

Put a new entry beside the one it relates to, not always at the end. That keeps parallel changes from clashing.

## The story so far

We add to this as the project moves.

1. **The first prompt was about how to build.** It asked for a React prototype in the browser, with parts from 21st.dev and Figma, and a stand-in for the backend that could later be swapped for real Rust through Tauri. It did not yet say what the app was for.
2. **So we asked who was having a hard time.** iOS engineers were already asking AI to turn their Swift and React code into Rust. Designers had no easy way to join in.
3. **The problem got sharper.** Small design details slow things down, because a designer has to explain each one for someone else to change. What if they could make the change in the app itself?
4. **A hunch about timing.** Teams often chose the web because native apps cost too much to build. AI is changing that cost.
5. **We looked for proof, and it moved us.** We first leaned towards iPhone apps. The Rust interfaces we found were on desktop, so we went there.
6. **We tried to prove the idea wrong.** We found close neighbours, but nothing that does this for GPUI apps. We also found no designers asking for it, so that is the biggest open question.
7. **We made it small.** One app, one button, one spacing value, with the pass marks written first.

**Next:** build the button.

## 2026-12-24

### Call it Rustline

Rust is the material. The line is the designer's: where one thing ends, the next begins, and how much space sits between them.

**The designer draws the line. Rust holds it.**

### Start with one button

One app, one button, one spacing value. It is the smallest thing that shows whether the idea feels good.

### Use GPUI, not Tauri

The first plan was React inside Tauri. Tauri shows a web page, and web tools for designers already exist, so it would not test this idea. GPUI draws the interface in Rust.

- **Verified:** [a tracker of apps leaving Electron](https://areweoverelectronyet.com/) lists Unity Hub 4 as Rust and GPUI, and Discord as testing a move to it.
- **Verified:** the same tracker still counts 161 of 197 apps on Electron. This is early.

### Build it even though Zed could

- **Verified:** Zed's own [inspector](https://github.com/zed-industries/zed/blob/main/crates/inspector_ui/README.md) can change a style in a running app. Its README lists saving that change to the source as a future idea.
- **Hypothesis:** saving to the code is a feature others will add. Making it feel right for designers is the part worth owning.

### Test the need as well as the tool

- **Unknown:** whether designers feel this problem in Rust apps. Our searches found engineers complaining about slow changes, and no designers. Reddit could not be searched.

### Keep the research in the README

People should see the evidence, its strength and the gaps before they see the pitch. We reopened each source before writing it down and dropped one: a job advert suggesting Zed hires designers who learn Rust. The page no longer shows that role.

### Borrow what already worked

These come from the same author's earlier projects. Most are private, so there are no links.

| What we took | Where it came from |
|---|---|
| One rules file for people and agents, one `verify.sh` that must print a pass, and logging every decision | Notch Prompter |
| A "never" list at the top of the rules, and secrets kept out of every tracked file | Hubble |
| A README that states its hypothesis, its evidence and its limits | After the Whistle |
| Numbered pull requests with before and after pictures, pass marks set before the first run, and checks that are proven to fail | mai-playbook |

**Left out on purpose:** rules about particular hardware, design tokens and app builds. We will add what we need when there is an app.

### Make the pull request format a check

A written rule gets forgotten, so `scripts/check_pr.py` reads each description and fails if a part is missing. It cannot tell whether a picture is current or a sentence is clear. A person still judges that.

### Set the pass marks before the first run

They are in [evals/README.md](evals/README.md). If a mark changes after a result, we log it here and label later runs "changed after the fact".

### Use the Functional Source License

Rustline is the start of a business. MIT would let anyone, including a bigger rival, sell it from day one. The [Functional Source License](https://fsl.software/) lets anyone use, change and share it, except to sell a competing product. Each version becomes Apache 2.0 two years after release.

- **Verified:** the licence text comes from the FSL template for version 1.1 with an Apache 2.0 future licence.
- **Left as it is:** versions published before this change stay under MIT. That cannot be taken back.
- **Trade off:** strictly this is "fair source", not open source. Some companies will not use it.

### Ask contributors to agree before we merge

A contributor agreement keeps the right to change the licence later. It is in [CONTRIBUTING.md](CONTRIBUTING.md). It is plain wording for now and has not been checked by a lawyer.

### Keep an engineer in the loop

Rustline edits a local file. It never commits, pushes or merges.

## Still open

- **How to find the right number:** GPUI can point to the code that made an element. Whether that is exact enough to edit safely is unknown.

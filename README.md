# Rustline

**The designer draws the line. Rust holds it.**

Nudge a button in a real app, and the code changes to match.

> Status: an early experiment. It can change one thing, the side padding of a button, in one small example app on a Mac. One designer, the author, has tried it. Nobody else has yet.

## Try it

You need a Mac and [Rust](https://rustup.rs). Xcode's Command Line Tools are enough.

```sh
cargo run -p one-button
```

1. Click the **Save changes** button.
2. Drag the slider. The button changes as you drag, from 16 to 48 px.
3. Let go, then press **Save**. The number is saved in `examples/one-button/src/lib.rs`.
4. Run `git diff` to see the one line that changed.

`cargo run -p gallery` shows every component Rustline has tokens for, in every state, for review. There the playground has a row for its side padding and one for its height, both from design tokens, so Save asks: this one only, or all of them? The first writes a number into that line. The second changes the token in `crates/rustline-design`.

The panel shows a row for each property the element writes as a number: side padding, height, gap and corner radius. **Reset** puts the files back as they were when the app was built. The new size shows while the button is chosen. If you choose something else, the old size comes back until you run the app again.

## The problem

A designer spots that a button needs a little more space. Today they write it up, an engineer finds the right line, changes one number, and sends it back to be checked.

On the web, tools already let designers make that change themselves. Some desktop apps are now drawn entirely in Rust, and we have not found a tool that does the same for them.

## The idea

1. Open the real app, not a picture of it.
2. Click a button.
3. Drag its spacing until it looks right.
4. The number in the source code changes, and nothing else does.
5. An engineer reviews a one line change.

## Hypothesis

> If a designer can adjust a real Rust app directly, and the result is a small, safe code change, then fine details get fixed sooner and engineers spend less time on them.

We have not tested this.

## What we found

Desk research from 23 and 24 December 2026. No interviews yet. **Verified** means we opened the page. **Second hand** means another page reported it.

| Finding | Strength | Source |
|---|---|---|
| Shopify is moving its mobile apps back to native and says AI changed the cost. It uses Swift and Kotlin. The post does not mention Rust. | Verified, one company | [Shopify](https://shopify.engineering/back-to-native) |
| Some desktop apps now draw their interface in Rust, including Unity Hub 4 and OpenCode 2.6. Discord is testing it. | Verified on a tracker | [Are we over Electron yet?](https://areweoverelectronyet.com/) |
| It is early. 161 of 197 tracked apps are still on Electron. | Verified on the same tracker | [Are we over Electron yet?](https://areweoverelectronyet.com/) |
| 91% of developers and 92% of designers think handoff could be improved. This covers handoff in general, not Rust. | Second hand, from Figma's 2025 report | [OverlayQA](https://overlayqa.com/blog/what-is-design-qa/) |
| GPUI now has its own repository and crate. Apps such as Cap, Quiet.md and GitComet use it. | Verified on GPUI's site | [GPUI](https://gpui.rs/) |

### What already exists

| Tool | What it does | What is different here |
|---|---|---|
| [Mode Inspect](https://modeinspect.com/blog/designers-ship-frontend-pull-requests) | Designers change a running web app and open a pull request | Its page covers web frameworks only |
| [Swift Live Edit](https://github.com/danarocha-br/swift-live-edit) | Click a view in a running Mac app, change a value, and the Swift source changes | The closest match to this idea, for SwiftUI. It already suggests design tokens, shows where a value comes from, and lists every change with before and after pictures |
| [Zed's inspector](https://github.com/zed-industries/zed/blob/main/crates/inspector_ui/README.md) | Changes styles in a running GPUI app, temporarily | Editing the original code is listed as a future idea |
| [gpui-devtools](https://github.com/joris-gallot/gpui-devtools) | Click something in a running GPUI app, see its source line and try new styles | Edits are temporary. You copy them out by hand. Its roadmap lists live editing |
| [gpui-agentation](https://github.com/emmanuel-defreitas/gpui-agentation) | Adjust something in a running GPUI app and pass the change to an AI agent | The closest match for GPUI. Its sliders change padding and suggest the Rust code, but an agent makes the edit. Rustline changes the number itself |
| [Shitae](https://github.com/zeo-workspace/shitae) and [KitDesigner](https://github.com/antipro/KitDesigner) | Draw a GPUI screen in a separate design tool | They make new screens from their own files. They do not edit an app's existing code |
| [hot-ui](https://github.com/Jccorzo/hot-ui) | Shows code changes in a running GPUI app without a rebuild | Goes from code to app, not from app to code |
| [Slint](https://slint.dev/) | A Rust friendly UI kit with a Figma plugin and live preview | A different kit from GPUI |

### What we do not know

- **Whether designers want this.** We found engineers describing slow changes in Rust apps, and no designers.
- **Whether we missed a rival.** We searched the web for about a dozen phrases. That is not proof that nothing exists.
- **What Reddit says.** Our search tool could not read it.
- **Whether the gap will last.** Zed could add saving to its own inspector, and gpui-devtools lists live editing on its roadmap.

## The first test

One small Rust app, with one button and one spacing value. If that does not feel good, we stop or change direction before building more.

It uses [GPUI](https://gpui.rs/), the Rust UI kit made by the team behind the Zed editor.

## What this is not

- A replacement for Figma.
- A way to skip an engineer's review.
- A tool for web apps. Good ones exist.

## Find your way around

| Folder | What is in it |
|---|---|
| [crates/rustline](crates/rustline) | The tool: a safe editor and the panel |
| [crates/rustline-design](crates/rustline-design) | Design tokens that follow Material Design 3, with Google's names |
| [examples/gallery](examples/gallery) | Every component built from those tokens, in every state, for review |
| [examples/one-button](examples/one-button) | The small app to try the tool on |

| File | What it tells you |
|---|---|
| [DECISIONS.md](DECISIONS.md) | How the idea has changed, what we chose, and why |
| [SECURITY.md](SECURITY.md) | What Rustline may touch, and how this repo stays clean |
| [AGENTS.md](AGENTS.md) | How we work, for people and AI agents |
| [evals/README.md](evals/README.md) | The tests, with pass marks set before the first run |

## Run the checks

You need Python 3, Git and Rust. From this folder:

```sh
git config core.hooksPath .githooks
./scripts/verify.sh
```

The first line turns on the check that runs before every commit.

## Licence

[Functional Source License 1.1, Apache 2.0 future licence](LICENSE). You can use, change and share Rustline for anything except selling a competing product. Each version becomes Apache 2.0 two years after it is released. Versions published before this change stay under MIT.

Rustline is an independent project. It is not affiliated with or endorsed by the Rust Project or the Rust Foundation.

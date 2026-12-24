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

`cargo run -p gallery` shows every component Rustline has tokens for, in every state, for review. The library icon, top right, lists all 60 components in alphabetical order; those with a page open. There the playground has a row for its side padding and one for its height, both from design tokens, so Save asks: this one only, or all of them? The first writes a number into that line. The second changes the token in `crates/rustline-design`.

The panel shows a row for each property the element writes as a number: side padding, height, gap and corner radius. **Reset** puts the files back as they were when the app was built. The new size shows while the button is chosen. The crosshair, top right of the panel, chooses something else; then the old size comes back until you run the app again.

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

### What people say about the pain

Searched on 24 December 2026 for people describing the problem in their own words. We wanted Reddit, where designers talk to each other, and could not reach it from the tools we had: the search tool refuses the domain and the fetch tool refuses the site. What follows is from Hacker News, the Figma forum and tool documentation instead, and it is thin. **Read** means we opened the thread. **Snippet** means we saw only a search result. No person is named.

| What was said | Who | Strength | Source |
|---|---|---|---|
| Wrong or inconsistent padding and margins, and the back and forth over small fixes, are a common complaint when designers and developers work together. | Engineers and designers | Read, one thread, 2022 | [Hacker News](https://news.ycombinator.com/item?id=32125466) |
| Edits made in the browser's inspector are not written to the project, so they are redone by hand, slowly and with mistakes. | A web developer | Read, 2012 | [Hacker News](https://news.ycombinator.com/item?id=4606341) |
| Copying inspector edits back into source files is likely the biggest time sink, and a refresh can wipe them. | A web developer | Read, 2013 | [Hacker News](https://news.ycombinator.com/item?id=5325794) |
| Dev Mode's seat cost makes it hard to let developers check spacing. | A designer | Read, 2024 | [Figma forum](https://forum.figma.com/ask-the-community-7/design-to-dev-handoff-process-not-dev-mode-8500) |
| A padding value was shown under a corner radius variable's name because the numbers matched. | A designer | Read, 2023 | [Figma forum](https://forum.figma.com/ask-the-community-7/dev-mode-is-showing-variable-names-instead-of-absolute-values-where-variables-are-not-applied-28998) |
| Fixing spacing means switching between Dev Mode and design mode. | A designer | Snippet | [Figma forum](https://forum.figma.com/t/designers-need-inspect-mode-too/45769) |
| Spacer tokens often went unused in code, with 4px typed in directly. | Figma's own design system team | Snippet, vendor page | [Figma](https://www.figma.com/best-practices/how-figma-uses-dev-mode/) |
| Resizing padding or gap with the canvas handles breaks the variable binding without warning. | Figma's own guidance | Snippet, vendor page | [Figma](https://www.figma.com/resource-library/how-to-use-design-tokens-in-figma/) |
| Flutter's source-writing Property Editor handles strings, numbers, booleans and enums, and not padding, text style or colour. | Flutter's documentation | Read | [Flutter](https://github.com/flutter/website/blob/main/sites/docs/src/content/tools/property-editor.md) |

What this supports: small spacing mismatches cause real back and forth, and a tweak that does not get back into the source is a known pain for web developers. What it does not support: that designers ask to make the change in the running app themselves. We found no thread where one does. What it says about which properties matter: nothing reliable. Spacing and padding came up most, but those were the words we searched for.

### What we do not know

- **Whether designers want this.** We found engineers describing slow changes in Rust apps, and no designers. The search above found none either. Reddit, where designers talk among themselves, is still unread.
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

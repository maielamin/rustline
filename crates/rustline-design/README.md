# rustline-design

Rustline's design tokens. They copy Google's Material Design 3, including its names, so a designer who knows Material can find a value without reading the code.

## Three tiers

| Tier | What it holds | Example |
| --- | --- | --- |
| `reference` | Raw values with no meaning | `SPACE_200` is 16 px |
| `system` | What a value is for | `shape::CORNER_FULL`, `typescale::LABEL_LARGE` |
| `component` | The parts of one component | `button_small::LEADING_SPACE` |

A component token points to a system or reference token wherever Material does, so changing one place changes every part that uses it.

## Names

Each name is Material's name in Rust's style. `md-sys-shape-corner-full` becomes `system::shape::CORNER_FULL`. Component tokens use the part names from Material's anatomy, followed by the property, as in `CONTAINER_HEIGHT`. COMPONENTS.md lists every component and its parts.

## Where the values come from

Google's own token files for Jetpack Compose, version 41.1.19. Each constant's comment names the token it copies.

## Not here yet

- **Colour.** Rustline's colours are its own, not a Material theme.
- **Use in the app.** Rustline can only edit a number written in place, such as `.px(px(16.))`. It refuses named tokens, so the example still writes its numbers out.

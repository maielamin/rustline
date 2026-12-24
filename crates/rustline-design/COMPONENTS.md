# Components

Material Design 3 publishes tokens for the components below. Each row maps the name used by the Component Gallery to Material's name and the parts in Material's anatomy. Token names use those parts, as in `button_small::CONTAINER_HEIGHT`.

Status: **Done** means the tokens are in `src/component.rs` and tested. **Next** means the parts are named but the values are not checked yet. Each value is copied from Google's Jetpack Compose token file for that component before it is added.

| Component Gallery | Material 3 | Parts | Status |
| --- | --- | --- | --- |
| Button | Button (filled, tonal, elevated, outlined, text) | container, label text, icon, state layer | Done (small) |
| Button | Floating action button | container, icon, label text | Next |
| Button group | Button group | container, button | Next |
| Icon button | Icon button | container, icon, state layer | Next |
| Segmented control | Segmented button | container, segment, label text, icon, outline | Next |
| Badge | Badge | container, label text | Next |
| Card | Card (filled, elevated, outlined) | container, outline | Next |
| Carousel | Carousel | item, container | Next |
| Checkbox | Checkbox | container, icon, outline, state layer | Next |
| Radio button | Radio button | icon, state layer | Next |
| Toggle | Switch | track, handle, icon, outline | Next |
| Slider | Slider | active track, inactive track, handle, value indicator, stop indicator | Next |
| Chip | Chip (assist, filter, input, suggestion) | container, label text, leading icon, trailing icon, outline | Next |
| Text input | Text field (filled, outlined) | container, label text, input text, supporting text, leading icon, trailing icon, active indicator, outline | Next |
| Search input | Search bar | container, leading icon, supporting text, trailing icon | Next |
| Select | Menu | container, list item, label text, leading icon, trailing icon | Next |
| Dropdown menu | Menu | container, list item, label text, leading icon, trailing icon | Next |
| Combobox | Exposed dropdown menu | text field, menu | Next |
| Textarea | Text field, multi-line | container, label text, input text, supporting text, active indicator, outline | Next |
| Date picker | Date picker | container, headline, weekday label, date, selected date, today marker | Next |
| Date input | Date picker, input mode | text field, headline | Next |
| Time picker | Time picker | container, clock dial, selector, period selector, time input | Next |
| Modal | Dialog | container, icon, headline, supporting text, actions | Next |
| Drawer | Navigation drawer | container, headline, active indicator, label text, icon, badge | Next |
| Navigation | Navigation bar | container, active indicator, icon, label text, badge | Next |
| Navigation | Navigation rail | container, menu, active indicator, icon, label text, badge | Next |
| Header | Top app bar | container, navigation icon, headline, trailing icon | Next |
| Footer | Bottom app bar | container, icon, floating action button | Next |
| Tabs | Tabs (primary, secondary) | container, active indicator, label text, icon, divider | Next |
| List | List | container, leading item, headline, supporting text, trailing item | Next |
| Separator | Divider | line | Next |
| Progress bar | Linear progress indicator | active indicator, track, stop indicator | Next |
| Spinner | Circular progress indicator | active indicator, track | Next |
| Toast | Snackbar | container, supporting text, action, close icon | Next |
| Tooltip | Tooltip (plain, rich) | container, subhead, supporting text, action | Next |
| Drawer | Bottom sheet, side sheet | container, drag handle, scrim | Next |

## Not in Material 3

The Component Gallery lists these, but Material publishes no tokens for them: accordion, alert, avatar, breadcrumbs, color picker, empty state, fieldset, file, file upload, form, heading, hero, icon, image, label, link, pagination, popover, progress indicator (steps), quote, rating, rich text editor, skeleton, skip link, stack, stepper (counter), table, tree view, video and visually hidden. We won't invent names for them. Each one will get a decision in DECISIONS.md when Rustline needs it.

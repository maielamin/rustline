# Components

Each row maps a component from the [Component Gallery](https://component.gallery/components/) to Material Design 3's name and the parts in Material's anatomy. A row is added only after Google's Jetpack Compose token file for that component has been read, its parts confirmed, its values copied into `src/component.rs` with a comment per constant, a test added, and the component built in `examples/gallery` in every state Material defines, where a test measures it from the picture. Token names use those parts, as in `button_small::CONTAINER_HEIGHT`.

**Reviewed by** is filled in by a designer who has looked at the component on screen, with the date. Until then the row is not done, whatever the tests say. We work through the list below in alphabetical order.

| Component Gallery | Material 3 | Parts | Checked against | In the gallery | Reviewed by |
| --- | --- | --- | --- | --- | --- |
| Button | Button (filled, tonal, elevated, outlined, text) | container, label text, icon, outline, state layer | `ButtonSmallTokens`, `FilledButtonTokens`, version 41.1.19 | Small, filled: five fixed states, and a playground you can press, type into and drag the padding of | Designer, 2026-12-24 |

## Still to map

The Component Gallery lists 60 components. Those below have not been checked against Material yet, so they carry no Material name and no parts. Some will turn out to have no Material tokens at all. Each gets its row, or a decision in DECISIONS.md, when it is checked.

- Badge
- Breadcrumbs
- Button group
- Card
- Carousel
- Checkbox
- Color picker
- Combobox
- Date input
- Datepicker
- Drawer
- Dropdown menu
- Empty state
- Fieldset
- File
- File upload
- Footer
- Form
- Header
- Heading
- Hero
- Icon
- Image
- Label
- Link
- List
- Modal
- Navigation
- Pagination
- Popover
- Progress bar
- Progress indicator
- Quote
- Radio button
- Rating
- Rich text editor
- Search input
- Segmented control
- Separator
- Skeleton
- Skip link
- Slider
- Spinner
- Stack
- Stepper
- Table
- Tabs
- Text input
- Textarea
- Toast
- Toggle
- Tooltip
- Tree view
- Video
- Visually hidden

## Checked, no Material tokens

These have been looked for in Google's token files and are not there. Each has an entry in [DECISIONS.md](../../DECISIONS.md) saying what was checked.

- Accordion: a Material 2 expansion panel, dropped in Material 3. See "Accordion: Material has no tokens, so there is no row".
- Alert: a Material 2 banner, dropped in Material 3; Snackbar and Dialog are Toast and Modal in this list. See "Alert: Material has no tokens, so there is no row".
- Avatar: a part of List, Chips, Search and App bars in Material 3, not a component. See "Avatar: a part of other components, so there is no row".

## Checked, part of another component

These are parts of other Material components, not components of their own. Their tokens come into the crate with the parent component's row. Each has an entry in [DECISIONS.md](../../DECISIONS.md).
- Select: Material's exposed dropdown menu, which the Combobox row already reads. See "Select: the same Material component as Combobox, so there is no second row".

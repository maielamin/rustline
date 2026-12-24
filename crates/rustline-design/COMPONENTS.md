# Components

Each row maps a component from the [Component Gallery](https://component.gallery/components/) to Material Design 3's name and the parts in Material's anatomy. A row is added only after Google's Jetpack Compose token file for that component has been read, its parts confirmed, its values copied into `src/component.rs` with a comment per constant, and a test added. Token names use those parts, as in `button_small::CONTAINER_HEIGHT`.

| Component Gallery | Material 3 | Parts | Status |
| --- | --- | --- | --- |
| Button | Button (filled, tonal, elevated, outlined, text) | container, label text, icon, outline, state layer | Done (small), checked against `ButtonSmallTokens` version 41.1.19 |

## Still to map

The Component Gallery lists 60 components. The 59 below have not been checked against Material yet, so they carry no Material name and no parts. Some will turn out to have no Material tokens at all. Each gets its row, or a decision in DECISIONS.md, when it is checked.

- Accordion
- Alert
- Avatar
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
- Select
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

# Components

Each row maps a component from the [Component Gallery](https://component.gallery/components/) to Material Design 3's name and the parts in Material's anatomy. A row is added only after Google's Jetpack Compose token file for that component has been read, its parts confirmed, its values copied into `src/component.rs` with a comment per constant, a test added, and the component built in `examples/gallery` in every state Material defines, where a test measures it from the picture. Token names use those parts, as in `button_small::CONTAINER_HEIGHT`.

**Reviewed by** is filled in by a designer who has looked at the component on screen, with the date. Until then the row is not done, whatever the tests say. We work through the list below in alphabetical order.

| Component Gallery | Material 3 | Parts | Checked against | In the gallery | Reviewed by |
| --- | --- | --- | --- | --- | --- |
| Badge | Badge (small, large) | container, label text | `BadgeTokens`, version 41.1.19; padding and offsets from `Badge.kt` | Small dot; large with one, two and more digits; each on an icon | |
| Button | Button (filled, tonal, elevated, outlined, text) | container, label text, icon, outline, state layer | `ButtonSmallTokens`, `FilledButtonTokens`, version 41.1.19 | Small, filled: five fixed states, and a playground you can press, type into and drag the padding of | Designer, 2026-12-24 |
| Button group | Button group (standard, connected) | container, between space, inner corner | `StandardButtonGroupSmallTokens`, `ConnectedButtonGroupSmallTokens`, version 41.1.19; the pressed width rule from `ButtonGroup.kt` | Standard at rest and with the middle pressed; connected at rest, middle selected, middle pressed | |
| Card | Card (elevated, filled, outlined) | container, outline, shadow | `ElevatedCardTokens`, `FilledCardTokens`, `OutlinedCardTokens`, `ElevationTokens`, version 41.1.19; shadow shapes from Material Web's `_elevation.scss` | All three kinds in enabled, hovered, focused, pressed, dragged and disabled | |
| Checkbox | Checkbox | container, icon, outline, state layer | `CheckboxTokens`, version 41.1.19 | Unselected and selected in enabled, hovered, focused, pressed and disabled | |
| Combobox | Exposed dropdown menu, also called autocomplete (outlined) | container, outline, label text, input text, trailing icon, menu container | `OutlinedAutocompleteTokens`, version 41.1.19; field and menu sizes from `TextFieldDefaults.kt`, `Menu.kt`, `ExposedDropdownMenu.kt` | Outlined, with a value: enabled, hovered, focused, disabled, open | |
| Date input | Date picker, input mode (the modal) | container, header, headline, supporting text | `DateInputModalTokens`, version v0_161 | The dialog at full size with a date typed | |
| Datepicker | Date picker, calendar mode (the modal) | container, header, headline, supporting text, month row, weekday labels, date container, today's outline, year container, range selection | `DatePickerModalTokens`, version 41.1.19; cell, month row and side padding from `DatePicker.kt` | The dialog at full size with one date picked and today ringed | |
| Drawer | Navigation drawer (standard, modal) | container, active indicator, icon, label text, headline, large badge label | `NavigationDrawerTokens`, version v0_210; item paddings from `NavigationDrawer.kt` | Modal, the page's full height, one destination active | |
| Dropdown menu | Menu (dropdown) | container, list item, label text, leading icon, trailing icon | `MenuTokens`, version 41.1.19; item and padding sizes from `Menu.kt`, icon sizes from `ListTokens` | Three items, open: text only, with leading icons | |
| Header | Top app bar (small) | container, navigation icon, title, subtitle, action icons, avatar, search field | `AppBarTokens` and `AppBarSmallTokens`, version 41.1.19; end padding and title inset from `AppBar.kt` | Small, across the page: at rest, scrolled | |
| Icon | Icon (a Material Symbol) | the symbol | Material Web's `_md-comp-icon.scss`, two tokens; the size agrees with Compose's `Icon.kt` default | Four outlined symbols at 24 px, and Home at 18, 20, 24, 40 and 48 px | |
| List | List (one-line, two-line, three-line items) | container, item container, leading icon, avatar, image, video, overline, label text, supporting text, trailing icon, trailing supporting text, divider | `ListTokens`, version 41.1.19 | One list: a one-line, a two-line and a three-line item | |
| Modal | Dialog (basic) | container, icon, headline, supporting text, actions | `DialogTokens`, version 41.1.19; widths and paddings from `AlertDialog.kt` | The basic dialog at its 280 px minimum | |
| Navigation | Navigation bar | container, item, active indicator, icon, label text | `NavigationBarTokens` and `NavigationBarVerticalItemTokens`, version 41.1.19; item padding and indicator offset from `NavigationBar.kt` | The tall bar across the page, one of four destinations active | |
| Progress bar | Linear progress indicator | track, active indicator, stop indicator | `LinearProgressIndicatorTokens`, version 41.1.19; the 240 px width from `ProgressIndicator.kt` | Determinate at 60 per cent, 4 px and large 10 px | |
| Progress indicator | Circular progress indicator, and the loading indicator | active indicator, track, loading indicator's shape and container | `CircularProgressIndicatorTokens` and `LoadingIndicatorTokens`, version 41.1.19 | Determinate at 60 per cent, 40 px and large 48 px; the loading indicator as a ring that fades, 38 px | |
| Radio button | Radio button | icon (ring and dot), state layer | `RadioButtonTokens`, version 41.1.19; the line, dot and padding from `RadioButton.kt` | Selected and unselected, the state layer under the pointer | |
| Search input | Search bar | container, leading icon, input and supporting text, avatar, trailing actions | `SearchBarTokens`, version 41.1.19; widths, paddings and the default elevation from `SearchBar.kt` | The bar at rest at its minimum width, icon, hint and avatar | |
| Segmented control | Segmented button (outlined) | container, outline, segment, label text, icon | `OutlinedSegmentedButtonTokens`, version 41.1.19; paddings and icon spacing from `SegmentedButton.kt` | Three segments, the first selected, outlined and soft; no check | |
| Separator | Divider | line | `DividerTokens`, version 41.1.19; the hairline from `Divider.kt` | A horizontal divider and a vertical one | |
| Slider | Slider | active track, inactive track, handle, stop indicator, value indicator | `SliderTokens`, version 41.1.19; the inside corner and focus inset from `Slider.kt` | Continuous at 60 per cent, 240 px, with a thin track and a round knob in place of Material's tall handle | |
| Tabs | Tabs (primary and secondary) | container, tab, label text, icon, active indicator, divider | `PrimaryNavigationTabTokens` and `SecondaryNavigationTabTokens`, version 41.1.19; paddings and the large tab from `Tab.kt` and `TabRow.kt` | A primary row and a secondary row, three tabs each, first selected | |
| Text input | Text field (filled and outlined) | container, active indicator or outline, label, input, supporting text, leading and trailing icons | `FilledTextFieldTokens` and `OutlinedTextFieldTokens`, version 41.1.19; sizes and paddings from `TextFieldDefaults.kt`, `TextField.kt` and `TextFieldImpl.kt` | Required and optional at rest, a password hidden and shown, a selected field, and a phone field with a country code selector; no line at rest | |
| Toast | Snackbar | container, supporting text, action, icon | `SnackbarTokens`, version 41.1.19; widths and paddings from `Snackbar.kt` | One line with an action, 360 px, with 12 px corners | |
| Toggle | Switch | track, handle, icon, state layer | `SwitchTokens`, version 41.1.19; handle padding and travel from `Switch.kt` | On and off, 52 by 32 px, with a solid track when off in place of Material's outline | |
| Tooltip | Tooltip (plain and rich) | container, supporting text, subhead, action | `PlainTooltipTokens` and `RichTooltipTokens`, version 41.1.19; paddings and widths from `Tooltip.kt` | A plain tooltip over the icon it names, and a rich one, 240 px | |

## Still to map

The Component Gallery lists 60 components. Those below have not been checked against Material yet, so they carry no Material name and no parts. Some will turn out to have no Material tokens at all. Each gets its row, or a decision in DECISIONS.md, when it is checked.


## Checked, no Material tokens

These have been looked for in Google's token files and are not there. Each has an entry in [DECISIONS.md](../../DECISIONS.md) saying what was checked.

- Accordion: a Material 2 expansion panel, dropped in Material 3. See "Accordion: Material has no tokens, so there is no row".
- Alert: a Material 2 banner, dropped in Material 3; Snackbar and Dialog are Toast and Modal in this list. See "Alert: Material has no tokens, so there is no row".
- Breadcrumbs: never a Material component, in version 2 or 3. See "Breadcrumbs: Material has no tokens, so there is no row".
- Carousel: a Material 3 component whose sizes are in code and on the site, with no token file; see the open question. See "Carousel: a Material component with no token file".
- Color picker: no Material component; Material's pickers are for dates and times. See "Color picker: Material has no tokens, so there is no row".
- Empty state: a page or list with nothing in it yet; Material's guidance covers it but no component does. See "Empty state: Material has no tokens, so there is no row".
- Fieldset: an HTML grouping of fields; Material groups fields with a heading and space, not a component. See "Fieldset: Material has no tokens, so there is no row".
- File upload: a drop zone or picker; Material leaves picking files to the platform. See "File upload: Material has no tokens, so there is no row".
- File: a document shown as an item; Material shows files as list items or cards. See "File: Material has no tokens, so there is no row".
- Footer: a page's foot; Material's bottom app bar is a phone toolbar, not a page footer. See "Footer: Material has no tokens, so there is no row".
- Form: a layout of fields and buttons, each its own component. See "Form: Material has no tokens, so there is no row".
- Hero: a web page's opening banner; Material has nothing like it. See "Hero: Material has no tokens, so there is no row".
- Link: a word that opens a page; Material has no link, only the text button. See "Link: Material has no tokens, so there is no row".
- Pagination: page numbers under a long list; Material loads more instead, with no component. See "Pagination: Material has no tokens, so there is no row".
- Popover: a floating panel from a control; Material's rich tooltip and menu are the nearest. See "Popover: Material has no tokens, so there is no row".
- Quote: a pulled passage of text; the type scale, not a component. See "Quote: Material has no tokens, so there is no row".
- Rating: a row of stars; Material has no component for it. See "Rating: Material has no tokens, so there is no row".
- Rich text editor: a formatting toolbar over a text area; Material has no editor. See "Rich text editor: Material has no tokens, so there is no row".
- Skeleton: grey shapes while content loads; Material uses progress indicators instead. See "Skeleton: Material has no tokens, so there is no row".
- Skip link: a keyboard link to the main content; a web technique, not a component. See "Skip link: Material has no tokens, so there is no row".
- Stack: a layout primitive; Material's spacing is the reference layer. See "Stack: a layout, so there is no row".
- Stepper: numbered steps through a flow; dropped from Material 3. See "Stepper: Material has no tokens, so there is no row".
- Table: rows and columns of data; Material has a data table page on Android with no token file. See "Table: a Material component with no token file".
- Tree view: nested, collapsible items; Material has no tree. See "Tree view: Material has no tokens, so there is no row".
- Visually hidden: text for screen readers only; a web technique, not a component. See "Visually hidden: Material has no tokens, so there is no row".

## Checked, part of another component

These are parts of other Material components, not components of their own. Their tokens come into the crate with the parent component's row. Each has an entry in [DECISIONS.md](../../DECISIONS.md).
- Avatar: a part of List, Chips, Search and App bars in Material 3, not a component. See "Avatar: a part of other components, so there is no row".
- Heading: the type scale's Display, Headline and Title roles, already in the system layer. See "Heading: the type scale, so there is no row".
- Image: a picture inside cards and lists; List's file sizes it, so it is a part of that row. See "Image: a part of List and Card, so there is no row".
- Label: a part of text fields, chips and buttons, each in its own file. See "Label: a part of other components, so there is no row".
- Select: Material's exposed dropdown menu, which the Combobox row already reads. See "Select: the same Material component as Combobox, so there is no second row".
- Spinner: the indeterminate circular indicator; a part of Progress indicator's row. See "Spinner: a part of Progress indicator, so there is no row".
- Textarea: a text field that takes several lines; the same files as Text input. See "Textarea: a part of Text input, so there is no row".
- Video: a moving picture; List's file sizes it as a leading item, so it is a part of that row. See "Video: a part of List, so there is no row".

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

8. **The button works.** Click it, drag, let go, and one number changes in the code. We found a closer neighbour on the way: a tool that passes the same kind of change to an AI agent.

9. **The first try found two faults.** The button felt slow and could be squashed to nothing. A tool for fine details has to get its own details right, so we fixed both first. On the second try it worked well.

10. **We checked the neighbours again.** Two GPUI tools are moving towards editing, and Swift Live Edit already does much of what we planned. The edge has to be the designer's experience.

11. **We check components one at a time, with a designer's eyes.** A gallery app shows each component in every Material state, a test measures it from the picture, and a designer reviews it on screen before its row counts. Alphabetical order, so the list is easy to follow.

12. **A shared value asks before it changes.** Real apps keep a size in one named token. Drag one and the panel asks: this one only, or all of them? The first writes a number into that line, as a designer detaches one instance. The second changes the token, as they edit the main component. The engineer sees which in one changed line.

13. **The panel says less, the gallery has a library.** On the designer's review the panel lost its line of guidance and its Choose another button. A token's name now sits under its row, the question sits under the slider it is about, and a grid icon, top left, chooses something else. The gallery's Button page has the same grid icon, top right, that opens every component by name in alphabetical order, so a reviewer can work through them.

**Next:** work down the component list, and show the tool to one designer and one engineer.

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

### Build on GPUI's own hooks, not on gpui-devtools

We planned to build on [gpui-devtools](https://github.com/joris-gallot/gpui-devtools), which already lets people pick something and try new styles. Its panel is made for developers and its editing parts are private. GPUI offers the same picking and panel hooks to everyone, so we used those. gpui-devtools showed us how they fit together. We did not copy its code.

### Change the number directly, with no AI

[gpui-agentation](https://github.com/emmanuel-defreitas/gpui-agentation) hands the change to an AI agent. Rustline finds the exact number and replaces it, so the same drag always gives the same edit. The cost is that it refuses anything it does not recognise.

- **Tested:** a test with comments and uneven spacing drags 8 to 24 and back to 8, and the file must match the original exactly.

### Follow Material Design 3, and hold to its limits

The first button was made up. It now uses Google's values for a small button: 40 px tall, 16 px side padding, a 14 px label and fully round ends. The area you can press is 48 px tall.

Rustline refuses side padding outside the limits an app sets. The example allows 16 to 48 px. 16 is Material's value for this size. 48 is our own choice.

- **Verified:** the sizes come from Google's code for [small buttons](https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ButtonSmallTokens.kt), and the hover and press strengths from [Material Web](https://github.com/material-components/material-web/blob/main/tokens/versions/v0_192/_md-sys-state.scss).
- **Left as it is:** the colours are our own, not a Material theme.

### Keep Material's tokens and names in one crate

`crates/rustline-design` holds Material's spacing, corners, type scale, state strengths and the small button's parts. It keeps Material's three tiers and its names, so a designer can match a value to Google's documentation. COMPONENTS.md has one row, the small button, checked against Google's file. The other 59 Component Gallery components are listed by name only.

- **Verified:** the values come from Google's Jetpack Compose token files, version 41.1.19.
- **Tested:** the tests check that each space matches its name and that the small button matches the one-button example.
- **Unknown:** the example's press colour uses 12% from Material Web. The newer Compose files say 10%. We have not yet chosen which to follow.
- **Left as it is:** the example and the panel do not use the crate yet. Rustline refuses named values, so moving to tokens waits for the design token question under "Still open".
- **Left as it is:** no component gets a Material name or a parts list until its Google token file has been read. A first draft mapped all 60 from memory; we took that out, because an unchecked anatomy looks the same as a checked one.

### Review every component on screen, in alphabetical order

Tests can prove a value matches Google's file. Only a person can say the component looks right. `examples/gallery` builds each component from its tokens in every state Material defines: enabled, hovered, focused, pressed and disabled, and under them a playground: one live copy that reacts to the mouse and the keyboard, so a designer can feel the press and type a longer label to see how much copy fits, with the Rustline panel beside it to drag the padding, as in the one-button app. The page reads top down: the component's name, the states, the playground. The playground gives no instructions; it is there to be tried. A test draws it in a hidden window and measures height, side padding, corner shape and state colours from the picture, then hovers, presses and types into the live one.

- **Verified:** a Material 3 button really does change shape when pressed. Google's `ButtonSmallTokens` sets the pressed container shape to `CornerSmall`, 8 px, against fully round at rest, and Compose animates between them. COMPONENTS.md has a **Reviewed by** column that a designer fills in after looking, and the list is worked through in alphabetical order so the queue is obvious.

- **Verified:** the filled button's disabled strengths, 10% for the container and 38% for the label, come from Google's `FilledButtonTokens`, version 41.1.19.
- **Changed later that day:** the playground's side padding was first written as a plain `16.`, because the editor refused named values. It reads `button_small::LEADING_SPACE` now; see the next entry.
- **Left as it is:** the focused state shows only Material's 10% state layer. Material also draws a focus ring, whose tokens are not in the crate yet.
- **Left as it is:** letter spacing. The type scale carries it, and GPUI has no simple way to set it, so the label is drawn without it.

### Accordion: Material has no tokens, so there is no row

The first component in the Component Gallery's list is Accordion, a stack of headers that open to show their content. Material 3 does not have one. Google's Jetpack Compose token set at version 41.1.19 has 132 files and none is for an accordion, expansion panel or disclosure. Material Web's token set has none either, and the Material 3 site has no page for it. It was a Material 2 component, called an expansion panel, and was dropped. COMPONENTS.md moves it to a "Checked, no Material tokens" list, so a reader can tell a component we have looked at from one we have not. Rustline will not invent an anatomy for it.

- **Verified:** the Compose `tokens` directory listed on 2026-12-25 through GitHub's API; the Material Web `tokens` directory; a search of m3.material.io for expansion panel and accordion, which found only layout panes; and Material UI's accordion page, which says the component is no longer documented in the Material Design guidelines.
- **Left as it is:** the nearest Material file is `ExpandedListTokens`, an expanding list item in Material 3 Expressive. It carries colours and two shapes and no sizes, and it is a form of List, which has its own place in the queue. We will read it when List comes up, not before.
- **Left as it is:** an app that needs an accordion can build one from List and Card parts once those rows exist. Hypothesis: that is what designers using Material already do.
- **Left as it is:** the gallery's library still lists Accordion in grey with the other unchecked names. It will never get a page, and a mark for that would be a visual change for one name; it can come when a second name joins it.

### Alert: Material has no tokens, so there is no row

The Component Gallery's Alert is a message set into the page that tells the person something has happened, often coloured by how serious it is. Material 3 has no such component. Google's Jetpack Compose token set at version 41.1.19 has no file for an alert or a banner; Material Web's token set has none; and the Material 3 site has no component page for either, though its glossary still defines a banner and its States page names one. Material 2 had Banners, and they were dropped. Rustline will not invent an anatomy for it.

- **Verified:** the Compose `tokens` directory listed on 2026-12-25 through GitHub's API; the Material Web `tokens` directory; a search of m3.material.io for banner and alert, which found the glossary and the States page and no component page.
- **Left as it is:** Material's nearest components are the Snackbar, a brief message at the bottom of the screen, and the Dialog, which Compose builds with a function called `AlertDialog`. The Component Gallery lists those as Toast and Modal, so they get their rows under those names and not here.

### Avatar: a part of other components, so there is no row

The Component Gallery's Avatar is a small picture or pair of initials that stands for a person. Material 3 has no avatar component. Google's Jetpack Compose token set at version 41.1.19 has no `AvatarTokens` file; Material Web's token set has none; and the Material 3 site has no page for it. Material treats the avatar as a part of other components: a list item's leading avatar, a chip's avatar form, and a trailing avatar on the search bar and the top app bar. So its sizes live in those components' files, and they will come into the crate with those rows. Rustline will not give it an anatomy of its own.

- **Verified:** the Compose and Material Web `tokens` directories listed on 2026-12-25; a search of m3.material.io for avatar, which found it only inside Lists, Chips, Search, App bars, Cards and Bottom sheets. Google's `ListTokens`, version 41.1.19, holds `ItemLeadingAvatarSize` at 40 dp, `ItemLeadingAvatarShape` at `CornerFull`, `ItemLeadingAvatarLabelFont` at `TitleMedium` and the colours `PrimaryContainer` and `OnPrimaryContainer`.
- **Left as it is:** those list values are not copied into the crate yet. They belong to List's row, with that file read in full, so a reader finds them where Material keeps them.
- **Left as it is:** Material Web marks its list item's `leading-avatar` tokens unsupported. That is a web library's choice and does not change Google's token file.

### Badge: the second row, and the first with no states

Badge is the first component after Button with a Google token file. `BadgeTokens`, version 41.1.19, gives a small badge of 6 px and a large one of 16 px, both fully round, with the large label in Label Small; its colours are Material's error roles, which Rustline does not have. The padding inside a large badge, 4 px, and where a badge sits on its icon are not tokens. Google keeps them as plain values in `Badge.kt`, beside the tokens, so the crate copies them under that file's names and says so in each comment. The gallery's Badge page shows the dot, then the large badge with one, two and four characters, then each on a 24 px icon. Material defines no states for a badge, so the page has no state row and no playground.

- **Verified:** `tests/tokens.rs` checks the sizes, shapes and label against Google's file, and that Google's offsets put the dot inside the icon's corner and stand the large badge 2 px proud of it. The gallery test measures the dot at 6 px, the large badge at 16 px tall and 16 px wide with one digit, wider with more, round at the corners, and on the icon 24 px for the dot and 28 px for the large badge. We planted a wrong vertical offset and the test caught it.
- **Left as it is:** the badge is ink, not Material's red. The gallery's colours are its own, as the Button page says.
- **Left as it is:** the icon under the badge is a grey square, not a Material symbol. The offsets are what is under review; a symbol would add ink the test would have to see past.
- **Left as it is:** the large badge takes any label. Material's guidance caps it at four characters, such as 999+, and that is a writing rule, not a token.
- **Left as it is:** a 16 px pill's round ends are checked 1 px in from the corner, where a 40 px button's are checked 3 px in. At 16 px the 3 px point is inside the curve.

### Breadcrumbs: Material has no tokens, so there is no row

The Component Gallery's Breadcrumbs is the trail of links that shows where a page sits, each level a step back. Material has never had one, in version 2 or 3. Google's Jetpack Compose token set at version 41.1.19 has no file for it; Material Web's token set has none; and the Material 3 site has no page for it, only the navigation bar, rail and drawer, and the top app bar's back arrow. Rustline will not invent an anatomy for it.

- **Verified:** the Compose and Material Web `tokens` directories listed on 2026-12-25; a search of m3.material.io for breadcrumbs, which found only the navigation components.
- **Left as it is:** an app that wants a trail can set it in text with Material's type scale and the Link row, when that row exists. Hypothesis: that is how Material apps on the web do it today.

### Button group: two files, one row

Google gives the small button group two token files, `StandardButtonGroupSmallTokens` and `ConnectedButtonGroupSmallTokens`, version 41.1.19, and the crate keeps them as two modules under one row, because the Component Gallery has one name for both. Standard: 40 px tall, 12 px between buttons, and a pressed button grows by 15% of its width. Connected: 40 px tall, 2 px between, round at the outer ends, 8 px corners where buttons meet, 4 px when pressed, fully round when selected. How the 15% is paid for is not in the token file. Google's `ButtonGroup.kt` takes it from the neighbours, half from each side for a middle button, so the group keeps its width; the gallery does the same and the unit test spells it out. The gallery page shows the standard group at rest and with its middle button pressed, then the connected group at rest, with its middle selected, and with its middle pressed.

- **Verified:** the gallery test measures three buttons of 80 px at rest, then 74, 92 and 74 px with the middle pressed, 12 px apart; each connected group 244 px wide and round at its ends; and the paper that opens at the top of the 2 px gap between the first two buttons, wider when the middle is selected and narrower when it is pressed, which is the inner corners at work.
- **Left as it is:** the gallery fixes each group button at 80 px so the growth is a whole number and the page fits. Real groups size buttons by their labels.
- **Left as it is:** unselected buttons in the connected group are ink at 12% with ink text, so the selected one reads as filled. Material uses its tonal and primary colours; the gallery's colours are its own.
- **Left as it is:** Material animates the growth and the corner change. The gallery shows the end states; motion is not in a token file.
- **Left as it is:** only the small size. Google has token files for the other four sizes of button and the groups follow them; Button's row is small only too.
- **Changed with this row:** the gallery test opens a page by its name in the library, scrolling to the list's end when the name is past the first screen, and measures each component in its own block. Counting the names in ink stopped working once a second component had a page, and every later row would have had to edit the same lines.

### Card: three files, and the first shadows

Google gives cards three token files, `ElevatedCardTokens`, `FilledCardTokens` and `OutlinedCardTokens`, version 41.1.19, and the crate keeps them as three modules under one row. Each is a 12 px corner and a set of elevations per state: an elevated card stands at level 1, rises to level 2 when hovered and level 4 when dragged; a filled or outlined card lies flat, rises to level 1 when hovered and level 3 when dragged; focus and press change nothing. The levels themselves come from `ElevationTokens` and sit in a new `system::elevation` module. An elevation is a height, and Compose draws it with Android's shadow renderer, which is not a token. Material Web writes the shadow shapes down instead, two per level, a key shadow at 30% and an ambient one at 15%, as sums of clamped steps; `elevation::shadows` copies that arithmetic and a unit test checks every level against the values Material Web lists in its comments. The gallery's Card page is a column per state with the three kinds stacked, named down the left, so a reader compares shadows along a row and kinds down a column.

- **Verified:** the gallery test measures the filled and outlined cards at 96 px and the elevated one wider by its shadow; hovered wider than at rest and dragged wider still for all three; focus and press the same as at rest; a 1 px outline; rounded corners; and the disabled card paler than the enabled one.
- **Left as it is:** a card has no size token. The gallery draws them 96 by 56 px so six columns fit; a real card takes its content's size.
- **Left as it is:** white for the elevated card, a stronger grey for the filled, a rule-coloured outline for the outlined. Material uses its surface container roles; the gallery's colours are its own.
- **Left as it is:** the outlined card's outline changes colour by state in Google's file. Those are colour roles, so the gallery shows only the disabled outline at 12%.
- **Left as it is:** the shadows are Material Web's shapes drawn by GPUI's blur, which may not match a browser's pixel for pixel. Hypothesis: close enough for a designer to judge the levels against each other; the test checks the order, not the pixels.
- **Left as it is:** the focused state shows no focus ring, as on the Button page.

### Carousel: a Material component with no token file

Material 3 has a carousel: items that scroll on and off the screen in large, medium and small sizes. Google's Jetpack Compose token set at version 41.1.19 has no file for it, though Compose ships the component in its `carousel` folder, and Material Web has no carousel at all. Its sizes live on the Material 3 site and in Compose's code: 8 px between items, 16 px at the edges, a 28 px corner, and small items from 40 to 56 px wide. The rule for a row is that Google's token file has been read, and there is none, so Carousel goes to the checked list for now rather than getting a row built from code and a web page.

- **Verified:** the Compose `tokens` directory listed on 2026-12-25 through GitHub's API has no carousel file; the Compose `carousel` folder holds `Carousel.kt`, `Keylines.kt` and `Strategy.kt`; the Material 3 site has a carousel specs page with the values above.
- **Open:** Badge took its padding and offsets from `Badge.kt` beside its token file. Carousel would take everything from code. Whether that counts as a source is a call for the designer; if yes, this entry becomes a row.
- **Left as it is:** nothing of the carousel is in the crate.

### Checkbox: the first state layer you can see whole

Google's `CheckboxTokens`, version 41.1.19, is mostly colour roles. What is left is the shape of the thing: an 18 px box with 2 px corners, an 18 px check icon, a 2 px outline when unselected and none when selected, 38% when disabled, and a 40 px round state layer. On a button the state layer is the button's own shape and shows as a change of fill; here it is bigger than the box, so hover, focus and press each show as a disc behind it. The gallery page is two rows of five, unselected then selected. The check is Google's `check` symbol, kept beside the grid icon under the same licence.

- **Verified:** the gallery test measures the box at 18 px and the state layer at 40 px in both rows, a 2 px outline with paper inside when unselected, an ink box with a light check inside when selected, and the disabled one fading in both.
- **Left as it is:** the layer's strengths are the shared `StateLayerTokens`, 8%, 10% and 10%, as on the Button page. The checkbox file names no strengths of its own.
- **Left as it is:** no indeterminate state. Compose draws it with the same tokens and a dash; it can join the page when a designer asks for it.
- **Left as it is:** the layer is 40 px and Material's minimum target is 48. Compose wraps the checkbox in a 48 px touch area; the gallery shows the layer only, so what is drawn is what is measured.
- **Left as it is:** the five outline widths that Google lists for the unselected states are all 2 px, and the five for selected all 0. Each is kept under its own name so a later change in Google's file lands in one place.

### Color picker: Material has no tokens, so there is no row

The Component Gallery's Color picker lets a person choose a colour from a wheel, a grid or a set of sliders. Material 3 has no such component. Google's Jetpack Compose token set at version 41.1.19 has no file for it; Material Web's token set has none; and the Material 3 site mentions a colour picker only as a feature of its Theme Builder plug-in, not as a component. Rustline will not invent an anatomy for it.

- **Verified:** the Compose and Material Web `tokens` directories listed on 2026-12-25; a search of m3.material.io for colour picker, which found the colour system pages and the Theme Builder, and no component page.
- **Left as it is:** Material's pickers are the date picker and the time picker, which have their own files and their own places in the queue under Date input and Datepicker.

### Combobox: Material's exposed dropdown menu, outlined first

The Component Gallery's Combobox is a text field that opens a list. Material calls it an exposed dropdown menu, and Google's token files call it autocomplete: `FilledAutocompleteTokens` and `OutlinedAutocompleteTokens`, version 41.1.19. The crate takes the outlined one first, as Button took small first: a 4 px corner, Body Large for the input and the label, a 1 px outline that is 2 px when focused and 12% when disabled, 24 px icons, and a menu with a 4 px corner at elevation level 2. The field's 56 px height and 280 px minimum width, the menu's 48 px items and 8 px padding, and the 16 px item inset are not tokens; Google keeps them in `TextFieldDefaults.kt`, `Menu.kt` and `ExposedDropdownMenu.kt`, and they are copied under those names. The gallery page is one row: enabled, hovered, focused, disabled, and open with the menu under it. Each field has a value, so its label has floated into the outline, which is the state a designer sees most.

- **Verified:** the gallery test measures the outline at 1, 1, 2 and 1 px across the four closed states, fainter when disabled, a rounded corner, the field 56 px tall, and the open one at least a menu taller.
- **Named:** the field's 16 px padding, the 4 px the outline is cut either side of the label and the arrow's 12 px are constants read from `TextFieldImpl.kt` and `OutlinedTextField.kt`, not numbers in the gallery.
- **Left as it is:** the fields are 144 px wide, under Compose's 280 px minimum, so five fit the page. The minimum is a code value, not a token, and a real field takes its layout's width.
- **Left as it is:** the open field shows Google's `arrow_drop_up` symbol. Compose turns `arrow_drop_down` by 180 degrees, which GPUI's svg element cannot do; the two symbols are the same shape.
- **Left as it is:** the menu is white at level 2 and its items are Body Large in ink. Material's colours are roles; the gallery's are its own.
- **Left as it is:** the filled kind, the empty field with its label at rest, the leading icon and supporting text. They wait for the Text input row, which reads the text field files in full.
- **Left as it is:** the `elevation` module, which this branch shares with Card. The two branches add the same text; whichever merges second rebases onto it.

### Date input: the first dialog, and a taller gallery

Material's date picker has an input mode, a modal with a header and a field for typing the date, and Google gives it its own file, `DateInputModalTokens`. That file is marked v0_161 where the others are marked 41.1.19, and the entry says so. It holds the container, 328 by 512 px with a 28 px corner at elevation level 3, and the header, 120 px tall with a Headline Large headline and Label Large supporting text. Nothing else: the field inside is a text field and the actions are text buttons, which have their own files further down the queue, so the gallery draws them as plain stand-ins. A 512 px dialog does not fit a 520 px window with a margin, so the gallery grows to 672 px tall, enough for the 568 px date picker that comes next, and the dialog pages put the heading beside the dialog instead of above it. The rule under the header is the header's bottom border, inside the 120 px, so what follows lands where the token says.

- **Verified:** the gallery test measures the dialog at 328 by 512 px from its white against the paper, no surface 8 px into the corner and surface 32 px in, a rule closing the header at 120 px, and a shadow under the foot.
- **Named:** the header's paddings, 24 px at the start, 12 px at the end, 16 px above and 12 px below, are constants read from `DatePicker.kt`. The stand-in field's sizes and the gallery's own spaces round it are named in the gallery. `DateInput.kt` puts 10 px above the field where the gallery has 24, and that waits with the stand-in.
- **Left as it is:** the field and the two actions are stand-ins built from the Combobox and Button rows' values. They are not measured. Text input and Button's text kind will replace them when their files are read.
- **Left as it is:** the version mark. Google has not regenerated this file with the rest; the values are what Compose ships.
- **Left as it is:** the window height. GitHub's Mac has drawn a 520 px window so far; if it clamps the taller one, the test will say so.
- **Left as it is:** the `elevation` module, the same text as on the Card and Combobox branches.

### Datepicker: the calendar, and a grid the tokens do not size

Material's date picker in calendar mode has its own file, `DatePickerModalTokens`, version 41.1.19: a 360 by 568 px container with a 28 px corner at elevation level 3, a 120 px header with a Headline Large headline and Label Large supporting text, Body Large for weekdays, dates and years, a 40 px round container for a date with a 1 px outline for today, a 72 by 36 px container for a year, and the range selection's own header height, fonts and flat elevation. Google notes in the file that the 568 px height is outdated but kept, since changing it would change every app's picker. The grid itself has no tokens. Each day's cell is 48 px, the month row 56 px and the side padding 12 px, all in `DatePicker.kt`, and a month is always laid out on six weeks; those four are copied under the file's names. The arithmetic closes: seven 48 px cells and 12 px either side are the 360 px width, and header, month row, weekday row and six weeks leave 56 px for the actions. The gallery shows August 2026, which starts on a Saturday and needs all six rows, with the 17th picked and the 20th ringed as today. The gallery grows to 672 px tall so the dialog fits with the page's margin.

- **Verified:** the gallery test measures the dialog at 360 by 568 px, the corner, the rule closing the header at 120 px, the picked day as a 40 px circle 4 px into its cell with a light number on it, today's ring 40 px wide and 1 px thick, a plain day as only its number, and a shadow under the foot. The unit test checks the width and height arithmetic.
- **Named:** the header's paddings, 24 px at the start, 12 px at the end, 16 px above and 12 px below, are constants read from `DatePicker.kt`, not numbers in the gallery. The 32 px after the actions is the gallery's own.
- **Left as it is:** the header's rule is the header's bottom border, inside the 120 px, so the grid lands where the arithmetic says. Date input's rule sits the same way.
- **Left as it is:** the month row holds Google's `arrow_drop_down`, `chevron_left` and `chevron_right` symbols, kept beside the grid icon under the same licence. The year list, the range picker and the input mode toggle are not drawn.
- **Left as it is:** the actions borrow Button's label style, as Date input's do, until Button's text kind is read.
- **Left as it is:** the `elevation` module, the same text as on the Card, Combobox and Date input branches.

### Drawer: the first one-sided shape, named in the module

The Component Gallery's Drawer is Material's navigation drawer, and Google's file is `NavigationDrawerTokens`, marked v0_210 where most files say 41.1.19. It gives a 360 px container as tall as the window, at level 0 when standard and level 1 when modal, an active indicator 336 by 56 px and fully round, 24 px icons, Label Large labels, Title Small for a section headline, and the shape `CornerLargeEnd`: 16 px on the two end corners and square at the start, where the drawer meets the window's edge. The shape module has no one-sided shapes, so the module names the radius as `CONTAINER_END_CORNER` and its comment says which corners. The item's 12 px side padding, 16 px start and 24 px end padding and the 12 px between icon and label are not tokens; they are in `NavigationDrawer.kt` and are copied under that name. The gallery shows the modal drawer down the left of the page at the page's full height, as it would stand against a window's edge, with a headline and four destinations, the first active.

- **Verified:** the gallery test measures the drawer at 360 px wide and the page's height, starting at the page's top, square at the left corners and round at the right, the active pill 336 by 56 px and 12 px in with round ends and a light icon, the next item as only its icon and label, and a shadow off the right edge. The unit test checks that 336 and twice 12 make 360.
- **Changed on the designer's review:** an item's corners now match the drawer's. Material's active indicator is fully round, 28 px at this height, beside a container with 16 px corners, and the two curves disagreed. The gallery draws the item with the container's 16 px. `ACTIVE_INDICATOR_SHAPE` stays fully round in the module, since that is what Google's file says. The gallery test compares the two corners row by row; the fully round item was put back and the test caught it.
- **Changed on the designer's review:** an item now has a hover, Material's 8 per cent state layer in the item's own shape. The gallery test compares it with the active item row by row; a square hover was planted and the test caught it.
- **Left as it is:** GPUI's own square tint still shows on top while choosing an element. It is drawn inside GPUI for every element, with no setting for its corners, so it is not the drawer's to fix.
- **Left as it is:** the one-sided shapes. `CornerLargeEnd` and `CornerLargeTop` wait for a second component that needs them before the shape module grows a sided kind.
- **Left as it is:** the icons are Google's `inbox`, `send`, `favorite` and `delete` symbols, kept beside the grid icon under the same licence. The labels are the gallery's own.
- **Left as it is:** the standard drawer, the bottom drawer and the badge at the end of an item are not drawn. Their tokens are in the module.
- **Left as it is:** the `elevation` module, the same text as on the Card, Combobox, Date input and Datepicker branches.

### Dropdown menu: two tokens, and the rest from the code

The Component Gallery's Dropdown menu is Material's menu, and Google's `MenuTokens` file, version 41.1.19, holds only its colours, a 4 px corner and elevation level 2. Everything a designer would measure is in `Menu.kt`: 8 px above the first item and below the last, items 48 px tall and at least 112 px wide, at most 280, 12 px either side of an item's content and 12 px between an icon and its label with a precise pointer, 8 px with touch. The code sets the label in Label Large and sizes the icons by the list's tokens, 24 px. All of it is copied under the code's names, with the comment saying which file. The gallery shows the same three items twice, as text and with leading icons; both fit the 112 px minimum.

- **Verified:** the gallery test measures the text menu at 112 by 160 px with a 4 px corner, three labels 48 px apart, the first centred in its 48 px and starting 12 px in, and a shadow under it; then the icon menu at 112 px with the icon's ink inside its box at 12 px and the label after icon and gap at 48 px. The unit test checks that three items make 160 px.
- **Left as it is:** the trailing icon, the divider between groups and a disabled item are not drawn. Their sizes are in the module; a disabled item's opacity is a colour role and is not.
- **Left as it is:** Combobox's menu, on its own branch, sets its items in Body Large. The code's Label Large is the right one; Combobox will take it when the two are on one `main`.
- **Left as it is:** the icons are Google's `content_cut`, `content_copy` and `content_paste` symbols, kept beside the grid icon under the same licence.
- **Left as it is:** the `elevation` module, the same text as on the Card, Combobox, Date input, Datepicker and Drawer branches.

### Empty state: Material has no tokens, so there is no row

The Component Gallery's Empty state is what a list, a search or a page shows when it has nothing to show: a picture, a line, and often a button. Material 3 writes about it in its guidance for lists and search, but has no component for it. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no component page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for empty state, which found only guidance pages, under Lists and Search.
- **Left as it is:** an empty state in a Rustline app is a layout of an image, text in the type scale and a Button. Each part comes from its own row.

### Fieldset: Material has no tokens, so there is no row

The Component Gallery's Fieldset is HTML's group of related fields under one legend. Material has nothing like it: a form groups its fields with a heading from the type scale and space between them. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for fieldset, which found nothing.
- **Left as it is:** a group of fields in a Rustline app is a heading in the type scale over Text input rows, with the reference spacing between them.

### File: Material has no tokens, so there is no row

The Component Gallery's File is a document shown on screen, with its name, kind and size. Material has no component for it: a file is a list item with a leading icon, or a card. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for file, which found only Lists and Cards.
- **Left as it is:** a file in a Rustline app is a List row or a Card row, with the file's icon as its leading icon.

### File upload: Material has no tokens, so there is no row

The Component Gallery's File upload is the drop zone or button that takes a file from the person's machine. Material has no component for it; picking a file is the platform's dialog, and the button that opens it is a Button. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for file upload, which found nothing.
- **Left as it is:** an upload in a Rustline app is a Button that opens the system's file dialog, and a Progress bar while the file goes up.

### Footer: Material has no tokens, so there is no row

The Component Gallery's Footer is the strip at the foot of a page with its links and small print. Material has no component for it. Its bottom app bar is the nearest in name, but it is a toolbar of icon buttons and a floating action button for a phone, and Google's `BottomAppBarTokens` describes that, not a page footer. Google's Jetpack Compose token set has no footer file; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for footer, which found only the bottom app bar.
- **Open:** whether the designer wants Footer read as the bottom app bar. If so, `BottomAppBarTokens` becomes a row under this name, with its 80 px height and 16 px padding.
- **Left as it is:** a footer in a Rustline app is text in the type scale with the reference spacing.

### Form: Material has no tokens, so there is no row

The Component Gallery's Form is a page or panel of fields with a button that sends them. Material has no component for it; a form is Text inputs, Selects, Checkboxes and Buttons laid out with the reference spacing. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for form, which found only the text field and selection pages.
- **Left as it is:** a form in a Rustline app is its parts' rows and the spacing between them.

### Heading: the type scale, so there is no row

The Component Gallery's Heading is a title over a section of text. In Material that is not a component but the type scale: Display, Headline and Title at Large, Medium and Small, which the crate already holds in `system::typescale` from Google's `TypeScaleTokens` file. Google's Jetpack Compose token set has no heading file; Material Web's token set has none; and the Material 3 site covers it under Typography. Rustline will not add a component for what the system layer has.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for heading, which found only the Typography pages.
- **Left as it is:** the gallery's page titles are set in Title Large, and its section titles in Title Small, from that module.

### Hero: Material has no tokens, so there is no row

The Component Gallery's Hero is the large opening band of a web page, with a headline, a line and a call to action over a picture. Material has nothing like it. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for hero, which found nothing.
- **Left as it is:** a hero in a Rustline app is Display or Headline type over an image, with a Button, each from its own row.

### Image: a part of List and Card, so there is no row

The Component Gallery's Image is a picture on the page, with its fit and its corner. Material treats a picture as content: a card's media, a list item's leading image, a carousel's item. Google's Jetpack Compose token set has no image file; Material Web's token set has none; and the Material 3 site has no page for it. Its sizes come into the crate with List's row, 56 px square as a list item's leading image, so Rustline will not give it a row of its own.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for image, which found only Cards, Lists and Carousel.
- **Left as it is:** Google's `ListTokens` holds `ItemLeadingImageWidth` and `ItemLeadingImageHeight` at 56 dp. They come in with List's row, where Material keeps them.

### Label: a part of other components, so there is no row

The Component Gallery's Label is the word or two that names a field or a control. Material has no label component; the label is a part of the text field, the chip, the button, the checkbox row and the switch row, and each of those files sizes its own, such as `OutlinedTextFieldTokens.LabelTextFont` at Body Large. Google's Jetpack Compose token set has no label file; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not give it an anatomy of its own.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for label, which found it only inside Text fields, Chips, Buttons and the selection controls.
- **Left as it is:** each component's label values come in with its row. Combobox's row already holds the outlined field's, and Text input's will hold the rest.

### Link: Material has no tokens, so there is no row

The Component Gallery's Link is a word or phrase in running text that opens another page. Material has no link component, in version 2 or 3. The nearest is the text button, which is a button with no container, and Google keeps that in `TextButtonTokens`, which Button's row will read. Google's Jetpack Compose token set has no link file; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-25; a search of m3.material.io for link, which found only the Buttons page, for the text button.
- **Open:** whether the designer wants Link read as the text button. If so, it becomes part of Button's row rather than a row of its own.
- **Left as it is:** a link inside running text in a Rustline app is text in the type scale with an underline, which is HTML's custom, not Material's. The Breadcrumbs entry pointed here; its trail is set the same way.

### Header: Material's top app bar, small first

The Component Gallery's Header is the strip along the top of a page with its title and controls. In Material that is the top app bar, and Google splits it across files: `AppBarTokens` for what every size shares, then `AppBarSmallTokens`, `AppBarMediumTokens`, `AppBarLargeTokens` and their flexible kinds, all version 41.1.19. The crate takes the shared file and the small one, as Button took small first: a square container at level 0 that lifts to level 2 when content scrolls under it, 24 px icons, a 32 px avatar, 4 px before the first icon button and after the last with none between, a 64 px height, Title Large for the title and Label Medium for a subtitle, and a 56 px fully round search field that can stand in for the title. The 4 px end padding and the 12 px title inset are not tokens; `AppBar.kt` keeps them so a title starts 16 px in without a navigation icon and 64 px in with one. The gallery shows the bar across the page twice, at rest and scrolled, with a menu icon, the title and two actions.

- **Verified:** the gallery test measures each bar at the page's width and 64 px tall with square corners, four runs of ink across it: the menu glyph inside a 48 px target 4 px in, the title at 64 px, and the two action glyphs inside targets that touch at the end; no shadow under the bar at rest and one under the scrolled bar. The unit tests check the files' values and that padding, target and inset make 64.
- **Hover:** an icon button takes Material's 8 per cent state layer as a 40 px circle in the middle of its 48 px target, the size `IconButtonSmallTokens` gives and the shape `IconButton.kt` clips to. The gallery test hovers a corner of the target and measures the circle; a square hover was planted and the test caught it.
- **Left as it is:** the medium and large bars and the flexible kinds. Each has its own file and waits for a reader who wants it; the module's name says which one it is.
- **Left as it is:** the icon buttons are 24 px symbols centred in 48 px targets. Their own files, `IconButtonTokens` and its sizes, are read under Button.
- **Left as it is:** the bar is white on the paper so the test can find it. Material's bar is the surface colour, the same as the page, until it scrolls.
- **Left as it is:** the icons are Google's `menu`, `search` and `more_vert` symbols, kept beside the grid icon under the same licence.
- **Left as it is:** the `elevation` module, the same text as on the Card, Combobox, Date input, Datepicker, Drawer and Dropdown menu branches.

### Icon: a row from Material Web's two tokens

The Component Gallery's Icon is one symbol on its own. Google's Jetpack Compose token set has no file for it; Compose's `Icon` takes its default size from the small icon button's 24 dp. Material Web does have a token file, `_md-comp-icon.scss`, with two tokens: the size, 24 px, and the font, Material Symbols Outlined, since the symbols are a font on the web. That is a token file from Google, so by the queue's rule Icon gets a row, the smallest so far. The module holds the two values and says that Rustline draws the same symbols from their SVG files rather than a font. The gallery shows four outlined symbols at 24 px with their names beneath, then Home at 18 px, the size inside the checkbox, and at each size Google draws: 20, 24, 40 and 48 px, with 24 marked as the default.

- **Verified:** the gallery test finds the four symbols in ink, and measures each one's ink inside a 24 px box centred on it and filling at least 14 px of it, left to right. The unit test checks the size, the font's name, and that two icons make one 48 px target.
- **Changed on the designer's review:** the page showed 24 px alone, as if it were the only size. [Google's symbols](https://github.com/google/material-design-icons) come drawn for 20, 24, 40 and 48 px, 24 by default, and each size has its own file with its own line thickness. The sizes row uses those files. The designer then asked for the checkbox's 18 px too. Google draws no 18 px file, so it is the 24 px file scaled down, as the checkbox's tick is, and its label says where it is used. The gallery test measures each one's width and wall; the 24 px file stretched to 48 was planted and the test caught it.
- **Left as it is:** the sizes are not tokens. Each component's own file says which it uses, such as 20 px in the small button and 18 px in the checkbox.
- **Left as it is:** the symbols' weight, fill, grade and optical size, which the font's axes set on the web, are not tokens in that file and are not here. The SVG files are the outlined set at weight 400 and optical size 24, apart from the three other sizes of Home.
- **Left as it is:** a web library's token file counts as Google's. Material Web is Google's, and the Carousel entry's question, whether code-only sources count, is a different one: this is a token file, not code.
- **Left as it is:** the icons are Google's `home`, `settings`, `favorite` and `notifications` symbols, kept beside the grid icon under the same licence.

### List: the biggest file so far, and three heights

Google's `ListTokens`, version 41.1.19, is the largest token file the queue has met: the list's 16 px corner, a square item that rounds to 16 px when selected, the expressive list's shapes for each state, items 56, 72 and 88 px tall for one, two and three lines, 16 px at either end, 12 px between the parts, 10 px above and below, Body Large for the label, Body Medium for supporting text, Label Small for the overline and trailing text, a 24 px icon, a 40 px round avatar with a Title Medium initial, a 56 px picture, two video sizes, a divider inset 16 px, level 0 at rest and level 4 when dragged, and the disabled opacities. `ListItem.kt` adds no sizes; its paddings read these tokens. All of it is in the module. The gallery shows one list with one item of each height: an icon and a label; an avatar, a label and supporting text with a time at the end; a picture, an overline, a label and supporting text.

- **Verified:** the gallery test measures the list at 360 by 216 px with a 16 px corner, dividers at 55 and 127 px running 16 px in from each side, the leading icon's ink inside its box at 16 px, the label at 52 px, the avatar a 40 px circle 16 px in and 16 px down, and the picture a 56 px square 16 px in. The unit tests check the file and that each line adds 16 px.
- **Hover:** each item takes Material's 8 per cent state layer. An item is square, as `ItemContainerShape` says, so the first and last take the list's 16 px corners at their outer ends. The gallery test hovers all three and checks that nothing is drawn outside the list; square ends were planted and the test caught it.
- **Left as it is:** each divider is its item's bottom edge inside the item's height, as Header's and Datepicker's rules are, so the three heights add up to the list. Material's divider is 1 px with no space above or below, which is the same thing.
- **Left as it is:** the three-line item's picture is centred. Material aligns a three-line item's leading content to the top with the 10 px top space when the supporting text runs to two lines; this one's does not.
- **Left as it is:** the selected item, the expressive shapes, the video and the dragged elevation are tokens only. The avatar is ink with a white initial and the picture a grey square; a real list would show a face and a photograph.
- **Left as it is:** the Avatar and Image entries pointed here. Their values are now in this module, where Material keeps them.
- **Left as it is:** the icons are Google's `inbox` and `chevron_right` symbols, kept beside the grid icon under the same licence.
- **Left as it is:** the `elevation` module, the same text as on the other component branches.

### Modal: Material's dialog, and its paddings from the code

The Component Gallery's Modal is Material's dialog, and Google's `DialogTokens`, version 41.1.19, gives it a 28 px corner at elevation level 3, Headline Small, Body Medium for the supporting text, Label Large for the actions and a 24 px icon. Its widths and paddings are in `AlertDialog.kt`: 280 px at least and 560 at most, 24 px all round and under the supporting text with touch, 20 and 16 with a precise pointer, 16 px under the icon and under the headline, and 8 px between the actions. All of it is in the module under the code's names, with the touch values first since they are Material's defaults. The gallery shows the basic dialog at its narrowest: headline, one line of supporting text, Cancel and Discard.

- **Verified:** the gallery test measures the dialog at 280 by 180 px with a 28 px corner, the headline's ink at the 24 px padding and inside its 32 px line, the two actions in the last row with the second ending 12 px inside the padding and 32 px between them, and a shadow under the dialog. The unit tests check the files and that the parts add to 180 px.
- **Hover:** each action takes Material's 8 per cent state layer in the text button's own shape, 40 px tall and fully round. The gallery test hovers both and measures the pill; a square hover was planted and the test caught it.
- **Left as it is:** the actions are text buttons drawn as 40 px rows with 12 px of side padding, the values `TextButtonTokens` and Button's small file hold; Button's row will replace them.
- **Left as it is:** the icon above the headline, the full-screen dialog and the 560 px width are tokens only. Date input and Datepicker are dialogs too, with their own files and rows.
- **Left as it is:** the `elevation` module, the same text as on the other component branches.

### Navigation: the bar first, the rail later

The Component Gallery's Navigation is a general name; Material has three navigation components, the bar, the rail and the drawer, and Google gives each its own files. Drawer already has its row under its own name. This row takes the bar, the one on every phone, and the rail waits for a reader who wants it: it has four files of its own. `NavigationBarTokens` and `NavigationBarVerticalItemTokens`, version 41.1.19, give a square bar at level 2, 64 px tall in the short form and 80 px in the tall one that Compose draws, 24 px icons with nothing between the items, a fully round 56 by 32 px active indicator with 4 px to the Label Medium label under it, and 6 px between item containers. `NavigationBar.kt` adds 8 px of item padding, the indicator's 12 px offset from the top, a 44 px minimum from the item's edge to its icon, and the padding inside the indicator, which it derives from the tokens: 16 px either side of the icon and 4 px above and below. The gallery shows the tall bar across the page with four destinations and the first active.

- **Verified:** the gallery test measures the bar at the page's width and 80 px tall with square corners and a shadow under it; the active pill 56 by 32 px, 12 px down, centred in its quarter with round ends and a light icon; the label's ink just under the 4 px gap; and the second destination as only its icon. The unit tests check both files and that offset, pill, gap and label line leave 16 px at the foot.
- **Hover:** Material's 8 per cent state layer sits on the 56 by 32 px pill, wherever in the item the pointer is, so a hover has the pill's own round ends. The gallery test hovers a label and compares the pill with the active one row by row; a square hover was planted and the test caught it. GPUI's square tint still shows on top while choosing an element.
- **Left as it is:** the rail and its four files, `NavigationRailCollapsedTokens`, `NavigationRailExpandedTokens` and the two item files. They are a row of their own when wanted, under this name or Drawer's pattern.
- **Left as it is:** the short 64 px bar is a token only. Compose draws the tall one, so the gallery does.
- **Left as it is:** the bar is white on the paper so the test can find it, as Header's is.
- **Left as it is:** the icons are Google's `home`, `search`, `favorite` and `settings` symbols, kept beside the grid icon under the same licence.
- **Left as it is:** the `elevation` module, the same text as on the other component branches.

### Pagination: Material has no tokens, so there is no row

The Component Gallery's Pagination is the row of page numbers and arrows under a long list. Material has never had one; its lists load more as you scroll, and its data table on Android pages with plain icon buttons. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for pagination, which found nothing.
- **Left as it is:** a paged list in a Rustline app is icon buttons from Button's row either side of a number in the type scale.

### Popover: Material has no tokens, so there is no row

The Component Gallery's Popover is a floating panel that opens from a control and holds more than a line: text, a title, an action. Material has no popover. Its rich tooltip is the nearest, a floating card with a title, text and an action, and its menu is the other, and both have their own files and rows, Tooltip and Dropdown menu. Google's Jetpack Compose token set has no popover file; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for popover, which found only Tooltips and Menus.
- **Open:** whether the designer wants Popover read as the rich tooltip. If so, `RichTooltipTokens` is read under Tooltip's row and this entry points there.

### Quote: Material has no tokens, so there is no row

The Component Gallery's Quote is a passage pulled out of the text and set apart. Material has no component for it; it is the type scale, perhaps with a rule beside it. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for quote, which found nothing.
- **Left as it is:** a quote in a Rustline app is Body or Title type from the system layer, and a Separator if it wants a rule.

### Rating: Material has no tokens, so there is no row

The Component Gallery's Rating is the row of stars that shows or takes a score. Material has never had one, in version 2 or 3. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for rating, which found nothing.
- **Left as it is:** a rating in a Rustline app is five Icons in a row, filled or not, each in its 48 px target when it can be pressed.

### Rich text editor: Material has no tokens, so there is no row

The Component Gallery's Rich text editor is a text area with a toolbar of formatting controls over it. Material has no editor. Its text field takes plain text, and its toolbar component holds icon buttons, and each has its own file. Google's Jetpack Compose token set has no editor file; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for rich text editor, which found only Text fields and Toolbars.
- **Left as it is:** an editor in a Rustline app is a Text input under a row of icon buttons. Material's `StandardToolbarTokens` and `FloatingToolbarTokens` exist and are not in the Component Gallery's queue; they wait for a reader who wants them.

### Select: the same Material component as Combobox, so there is no second row

The Component Gallery's Select is a field that opens a list to choose one value. In Material that is the exposed dropdown menu, and the Combobox row already reads its file, `OutlinedAutocompleteTokens`; Google's Jetpack Compose token set has no second file for a select. Material Web does have `_md-comp-filled-select.scss` and `_md-comp-outlined-select.scss`, and they repeat the text field's tokens with the menu's. Two rows for one component would put the same values in the crate twice under two names, so Select points to Combobox.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for select, which found only the Menus page, under exposed dropdown menu.
- **Open:** whether the designer wants the Material Web select files read as well, as Icon's web file was. If so, a Select row would hold what differs from Combobox, which may be nothing.
- **Left as it is:** the Combobox row's values stand for both names. The Component Gallery keeps them apart because HTML does: a select is native and a combobox is built.

### Skeleton: Material has no tokens, so there is no row

The Component Gallery's Skeleton is the grey shapes that stand where content will be while it loads. Material has no skeleton; its guidance is to show a progress indicator or a loading indicator, and both have files and rows. Google's Jetpack Compose token set has no skeleton file; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for skeleton, which found only Progress indicators.
- **Left as it is:** a Rustline app that wants placeholders draws them in the reference greys with the shapes of the components they stand for.

### Skip link: Material has no tokens, so there is no row

The Component Gallery's Skip link is the hidden link at the top of a web page that lets a keyboard reach the main content without tabbing through the header. It is a web accessibility technique, not a component, and Material has nothing for it; a desktop app's focus order does the same job. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for skip link, which found nothing.
- **Left as it is:** focus order is the app's concern, and GPUI's focus handles carry it.

### Spinner: a part of Progress indicator, so there is no row

The Component Gallery's Spinner is the small turning circle that says something is happening. In Material that is the circular progress indicator in its indeterminate form, and Google's `CircularProgressIndicatorTokens` and `LoadingIndicatorTokens` are read under the Progress indicator row. Google's Jetpack Compose token set has no spinner file; Material Web's token set has none; and the Material 3 site covers it under Progress indicators. Rustline will not give it a row of its own.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for spinner, which found only Progress indicators and Loading indicator.
- **Left as it is:** the sizes, 40 and 48 px at 4 px thick, are in Progress indicator's module, where Material keeps them.

### Stack: a layout, so there is no row

The Component Gallery's Stack is a layout primitive: things in a column or a row with even space between. It is not a component in Material; its spacing scale is the reference layer, which the crate holds in `reference::SPACE_*` from Google's `MeasurementTokens`. Google's Jetpack Compose token set has no stack file; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not add a component for what the reference layer has.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for stack, which found nothing.
- **Left as it is:** the gallery's own rows and columns use GPUI's flex with the reference spaces, which is a stack.

### Stepper: Material has no tokens, so there is no row

The Component Gallery's Stepper is the row of numbered steps that shows where a person is in a flow. Material 2 had one; Material 3 does not. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for stepper, which found nothing.
- **Left as it is:** a Rustline app that wants steps sets them in the type scale with Icons for the done ones, as the Accordion entry did for its Material 2 ancestor.

### Table: a Material component with no token file

The Component Gallery's Table is rows and columns of data. Material 3 has a data table on Android, with its own documentation page, but Google's token set has no file for it: the Compose token directory has none, and Material Web's `_md-comp-test-table.scss` is a test helper, not the component. By the rule in "Review every component on screen, in alphabetical order" it gets this entry for now, as Carousel did, with the same question.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; the Android components documentation lists `DataTable.md`; a search of m3.material.io for data table, which found no component page.
- **Open:** whether a component with documentation and code but no token file gets a row. The answer to Carousel's question answers this one too.
- **Left as it is:** a table in a Rustline app is rows of the type scale with Separators between, until that answer comes.

### Textarea: a part of Text input, so there is no row

The Component Gallery's Textarea is a text field that takes several lines. In Material that is the text field with more than one line, and its files, `FilledTextFieldTokens` and `OutlinedTextFieldTokens`, are read under the Text input row; nothing in them changes with the line count. Google's Jetpack Compose token set has no textarea file; Material Web's token set has none; and the Material 3 site covers it under Text fields. Rustline will not give it a row of its own.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for textarea, which found only Text fields.
- **Left as it is:** the Component Gallery keeps the two apart because HTML does. Text input's row stands for both.

### Tree view: Material has no tokens, so there is no row

The Component Gallery's Tree view is a list whose items open to show items inside them, as a file browser does. Material has no tree, in version 2 or 3. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for tree view, which found nothing.
- **Left as it is:** a tree in a Rustline app is List items indented by the reference spaces, with a chevron Icon that turns.

### Video: a part of List, so there is no row

The Component Gallery's Video is a moving picture with its controls. Material has no video component; it sizes a video only as a list item's leading content, and those values, 100 by 56 and 114 by 64 px, are in List's module. Google's Jetpack Compose token set has no video file; Material Web's token set has none; and the Material 3 site has no page for it. Those sizes come into the crate with List's row, so Rustline will not give it a row of its own.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for video, which found only Lists.
- **Left as it is:** playback controls in a Rustline app are icon buttons from Button's row and a Slider.

### Visually hidden: Material has no tokens, so there is no row

The Component Gallery's Visually hidden is text that a screen reader speaks and a sighted person never sees. It is a web technique, not a component, and Material has nothing for it; a desktop app gives its controls accessible names instead. Google's Jetpack Compose token set has no file for it; Material Web's token set has none; and the Material 3 site has no page for it. Rustline will not invent an anatomy for it.

- **Verified:** the Compose token directory, 132 files at version 41.1.19, and Material Web's `tokens` directory listed through GitHub's API on 2026-12-26; a search of m3.material.io for visually hidden, which found nothing.
- **Left as it is:** accessible names are the app's concern, through the platform's accessibility tree.

### Progress bar: Material's linear indicator, with the stop dot on the track

The Component Gallery's Progress bar is Material's linear progress indicator. Google's `LinearProgressIndicatorTokens`, version 41.1.19, gives two heights, 4 px and a large 10 px, an active part and a track each 4 px thick, a 4 px gap between them, a 4 px stop dot with no space after it, and the wavy form's amplitude and wavelengths, 3 px rising over 40 px, or 20 px when indeterminate. The file gives no width; `ProgressIndicator.kt` draws it 240 px wide when nothing else sets one, so the module keeps that too. The gallery shows the determinate form at 60 per cent in both heights, side by side with their bottoms level: 144 px of ink, the gap, and 92 px of track to the end, with the dot on top of the track, all with round ends. The dot's place is from `drawStopIndicator` in `ProgressIndicator.kt`: as far from the end as from the top and bottom, up to 6 px, so flush on the 4 px bar and 3 px in on the 10 px bar.

- **Verified:** the gallery test measures both bars at 240 px across their own middle rows: the active part 144 px, the track from 148 px up to the dot, the dot 4 px at 236 px on the thin bar and 233 px on the large; the heights 4 px and 10 px; their bottoms on the same row. The unit tests check the file and the arithmetic at 60 per cent, and at 0 and 100 per cent, where the track is the whole width and then has none; the gallery draws from the same function.
- **Left as it is:** Google's code lets a round end run half the bar's height past the progress point. Here the active part ends exactly at 60 per cent, and the gap stays 4 px.
- **Left as it is:** the wavy and indeterminate forms are tokens only. They move, and the gallery's pictures do not.
- **Left as it is:** the track is the reference grey and the active part is ink. Material's colours are roles, which Rustline does not have.
- **Left as it is:** the thin bar's own rows are found inside the large bar's, since the row is bottom-aligned. A top-aligned row would need the test to change.

### Progress indicator: the ring, and the loading indicator beside it

The Component Gallery's Progress indicator is the round one; the bar has its own row. Material has two round indicators now. `CircularProgressIndicatorTokens`, version 41.1.19, gives a ring 40 px across, or 48 px large, with an active arc and a track each 4 px thick and a 4 px gap between them along the ring, and the wavy form's amplitude and wavelength. `LoadingIndicatorTokens`, the same version, gives the newer indicator that morphs between shapes while something loads: a 38 px shape in a fully round 48 by 48 px container. Both come in under this row, as two modules, since the Component Gallery has no separate name for the second. The gallery draws the ring at 60 per cent in both sizes with GPUI's path builder, the first arcs in the gallery, and the loading indicator as an open line.

The designer asked for the three to read as one set, and for the loading indicator to show loading by its gradient alone. So it is a plain ring in the rings' own 4 px line, 38 px across, that fades clockwise from ink at the top to nothing. Three drawings were tried and dropped: a solid disc in a pale circle, which looked like a ring filled in by mistake; Google's scalloped `cookie9` outline in flat ink; and the same outline fading to grey.

- **Verified:** the gallery test finds each item by its drawn run, since a captioned item is centred over its caption; measures each ring at its diameter; samples the ring every degree and counts the degrees of ink, track and gap against 216 degrees plus the round ends; checks the arcs are 4 px thick along the centre row with paper between; and measures the loading indicator at 38 px, open inside, a plain circle in a 4 px line, each step paler than the one before until it is gone. The play allowed on the arcs follows the picture's sharpness, since GitHub's Mac draws at 1x. The unit tests check both files, the 32 px clear inside the ring, and that the large ring and the container are the minimum target.
- **Changed from Material:** Google draws a solid shape that morphs. Here it is a ring that fades, on the designer's review. The container's sizes stay in the module, for an app that wants it.
- **Left as it is:** the ring is still. In an app it would turn; the gallery's pictures do not move.
- **Left as it is:** the round ends run 2 px past each end of an arc, so 60 per cent looks slightly longer than 60. Google's `CircularProgressIndicator` does the same, and widens the space between the arcs by one thickness to keep a gap; `gap_degrees` is its sum.
- **Left as it is:** the wavy and indeterminate forms are tokens only, as the bar's are.
- **Left as it is:** the ring is ink and reference grey. Material's colours are roles, which Rustline does not have.

### Radio button: two tokens, three sizes from the code, and a hover to measure the layer

Google's `RadioButtonTokens`, version 41.1.19, is a short file: a 20 px icon, a 40 px state layer, and the disabled opacities. Everything that makes the icon a radio button is in `RadioButton.kt`: a 2 px line, a 12 px dot, and 2 px of padding round the layer. The code takes half the line's width off the dot's radius as it draws, so the dot on screen is 10 px, and the module keeps both numbers. The module keeps all of it, each constant named for its source. The gallery shows one chosen and one not. The state layer shows nothing at rest, so the page could not prove it is 40 px until the test moved the pointer onto the first ring; the layer tints at the hover opacity and the test measures it, round, 10 px out from the ring on every side.

- **Verified:** the gallery test measures both rings at 20 px, the lines 2 px each side across the middle, the dot 10 px with 3 px clear of the line, the unselected ring clear inside, and the hovered state layer 40 px round and centred. The unit tests check the file and the code, the 3 px clear, and that layer plus padding is 44 px, 4 px short of the target the code pads out to.
- **Left as it is:** the items sit where their captions put them. A captioned item is centred over its caption, so the test finds each ring by its drawn run rather than a predicted place.
- **Left as it is:** the disabled form is two opacities in the module and not on the page; the Checkbox row made the same call.
- **Left as it is:** the ring is ink. Material's colours are roles, which Rustline does not have.

### Search input: Material's search bar, and a token the code overrides

The Component Gallery's Search input is Material's search bar. Google's `SearchBarTokens`, version 41.1.19, gives a fully round 56 px container at level 3, 24 px icons, 16 px from the start to the icon, from the icon to the text, from the text to a trailing icon and from the last thing to the end, Body Large for the input and its hint, a 30 px round avatar, and a second set of spaces for the contained form, where the bar sits in a 24 px margin and its actions have 4 px about them. `SearchBar.kt` adds what the file leaves out: a 360 px minimum width, a 720 px maximum, 8 px above and below as it expands, 8 px round it as a top app bar, a 4 px nudge for the icon, and 240 px for the docked results at least. It also sets the shadow to level 0 by default, so the bar Compose draws is flat though the token says level 3; the module keeps both, each named for its source, and the gallery draws it flat.

- **Verified:** the gallery test measures the bar at 360 by 56 px from the box round its white, since the hint and the avatar break any one row across the middle; checks the ends are round; finds the icon's ink near 16 px in and within 24 px; the hint's ink about 16 px after the icon; the avatar 30 px, 13 px from the top, ending 16 px before the bar's end, round; and no shadow under the bar. The unit tests check the file and the code, the 56 px to the text, and the 13 and 16 px that centre the avatar and the icon.
- **Left as it is:** the expanded view, `SearchViewTokens`, with its docked and full screen shapes and a 72 px header. It belongs to a page that opens, which this gallery does not do yet.
- **Left as it is:** the bar is drawn at the code's level 0, not the token's level 3, since Compose is the reference for what a Material app shows. The token stays in the module for a reader who wants it.
- **Left as it is:** the hint starts 16 px after the icon, as the token says. By our reading of `SearchBar.kt` and `TextFieldImpl.kt`, Compose's own bar starts it at 12 px. The token is the design; the 12 px falls out of how the text field is built.
- **Left as it is:** nothing changes under the pointer. Neither `SearchBarTokens` nor `SearchBar.kt` has a hover tint for the bar.
- **Left as it is:** the avatar is a grey disc, as List's is. A picture in it would be the row's business, not the bar's.

### Segmented control: outlined and soft, no tick, and no underline

The Component Gallery's Segmented control is Material's segmented button, and Google has one token file for it, `OutlinedSegmentedButtonTokens`, version 41.1.19: a fully round 40 px container, a 1 px outline, 18 px icons, Label Large, and three disabled opacities. `SegmentedButton.kt` adds 12 px of padding at each end of a segment, the button's 8 px above and below, and 8 px from the check or icon to the label. The gallery shows three segments in one pill with the first selected and filled. Neighbouring segments share one line; Compose overlaps the outlines by their width, and the gallery pulls each segment after the first back 1 px to the same effect.

The designer asked for no tick on the selected segment, though Material draws one. The selected label is ink and the others are grey, since a pale fill alone is a weak sign once the tick is gone.

For a while the page also showed an underlined form, asked for as the more modern look. Seeing Tabs, the designer said the two had been confused: a line under the chosen label is what Tabs look like. So the underlined form is gone, and the Tabs entry below says how to tell them apart.

The modern form is now a soft one, beside the outlined one: a grey track with no outline, and the selected segment a white pill raised on it, 4 px inside. It keeps Material's height, padding and labels. The track, the pill, the inset and the shadow are ours. Material's level 1 shadow was tried first; it is too heavy here and spills past the track, so the pill has a fainter one. The labels not selected are a darker grey than the outlined form's, 5.3 to 1 on the track and 4.5 to 1 under the pointer, because the usual grey is only 4.0 to 1 there.

- **Verified:** the gallery test measures the outlined row at 40 px tall at the margin with round ends, counts four 1 px lines, measures the first segment's fill 38 px tall inside its line, finds 12 px clear on both sides of the label, and finds no tick. On the soft form it measures the round track, the round white pill 4 px inside it and the width, and finds no ink but the labels, so no line and no outline; a line under the chosen segment was planted and the test caught it. The unit tests check the file and the code, the 38 px before a selected label, the 11 and 10 px that centre the check and the label, and that the row is 8 px short of the target.
- **Hover:** Material's 8 per cent state layer is the segment's own fill, so the first and last segments keep their round ends under the pointer. The gallery test hovers both ends and checks row by row that nothing is drawn outside the outline; a square hover was planted and the test caught it. GPUI's square tint still shows on top while choosing an element.
- **Hover, soft:** the state layer is a pill the size of the raised one, 4 px inside the track. A square one was planted and the test caught it.
- **Left as it is:** the tick's 18 px and its 8 px of spacing stay in the module, for a segment with its own icon.
- **Left as it is:** the segment widths follow their labels. Material sizes segments by content, or equally in a row that fills its width; the gallery takes the first.
- **Left as it is:** the disabled form is three opacities in the module and not on the page, as Radio button's and Checkbox's are.
- **Left as it is:** the selected fill is a reference grey. Material's is the secondary container role, which Rustline does not have.

### Separator: Material's divider, one token

The Component Gallery's Separator is Material's divider, and Google's `DividerTokens`, version 41.1.19, is the shortest file in the set: a colour role and a 1 px thickness. `Divider.kt` draws it across or down and offers a hairline, one device pixel, as the one thickness below the token. The module keeps the thickness, and the hairline as a function of the screen's scale, one device pixel being 1 px at 1x and 0.5 px at 2x, and the gallery shows a horizontal divider 360 px across and a vertical one 56 px tall, the height of a list item. The List row already draws dividers at this thickness between its items; this row is where the thickness lives.

- **Verified:** the gallery test finds two grey patches on the page and measures them at 360 by 1 px and 1 by 56 px, the first at the margin, their bottoms level, with paper above and below the line. The unit test checks the token and the hairline at 1x, 2x and 3x.
- **Left as it is:** the inset divider, 16 px in from the start, is the list's business and is measured on List's page.
- **Left as it is:** the line is the reference grey. Material's colour is the outline variant role, which Rustline does not have.

### Slider: a thin track and a round knob, not Material's tall handle

Google's `SliderTokens`, version 41.1.19, describes the newer slider: tracks 16 px tall in two parts, both fully round at their far ends, a 4 by 44 px handle that is also round, 6 px clear either side of it, a 4 px stop dot 4 px from the inactive end, Label Large for the value shown while the handle is held, and the handle's widths when hovered, focused, pressed or disabled, 4, 2, 2 and 4 px. `Slider.kt` adds the 2 px corners where the tracks meet the handle and a 4 px inset for the focus ring. The file gives no width, and neither does the code: a slider fills what it is given.

The designer turned that drawing down: a thick bar cut in two by a tall upright line is not what a slider looks like in a modern interface. So the gallery draws its own: a 4 px track, ink up to a 20 px round knob and grey after it, 240 px wide like the progress bar. The knob stays inside the track's ends. Under the pointer it gains the 40 px round state layer that Radio button has. The sizes of the knob and the track are the gallery's, and Material's stay in the module as Google's file gives them.

- **Verified:** the gallery test finds nothing taller than the 20 px knob; across its middle, ink from the start through the knob and grey from there to the end, both unbroken; the track 4 px thick on both sides; the knob round, its centre at 142 px; and under the pointer a 40 px round layer with the track showing through. The unit tests check Google's file and code.
- **Left as it is:** one continuous slider. The stepped slider's ticks, the range slider's two handles and the vertical slider share these tokens and wait for a reader who wants them.
- **Left as it is:** the value indicator is a type token only; it shows while the handle is held, which the gallery's pictures do not do.
- **Left as it is:** the slider is a still. Dragging the knob is for a slider that works.
- **Left as it is:** the tracks are ink and the reference grey. Material's colours are roles, which Rustline does not have.

### Tabs: two files, one module, and an indicator the file calls outdated

Material's tabs come in a primary form and a secondary one, and Google gives each its own file, `PrimaryNavigationTabTokens` and `SecondaryNavigationTabTokens`, version 41.1.19. They share almost everything: a square container at level 0, 48 px tall, 24 px icons, Title Small for the label. They differ in the active indicator, 3 px rounded and as wide as the label for primary, 2 px and as wide as the tab for secondary, and primary alone has a 64 px large container for a tab with an icon over its label. One module holds both, with the two indicator values named for their file. The primary file carries a note that its indicator shape is outdated and kept because changing it would move things; the module keeps the value and the note. `Tab.kt` adds 16 px either side of the label, 8 px from a leading icon, the baseline distances under an icon, and a 72 px large tab, 8 px taller than the token; `TabRow.kt` adds the 52 px before the first tab of a row that scrolls. The gallery shows a primary row and a secondary row, 360 px each with three tabs, the first selected, each over the 1 px divider the row draws.

Tabs and Segmented control are easy to mix up: both are a short row of labels with one chosen. The gallery keeps them apart in three ways.

| | Tabs | Segmented control |
|---|---|---|
| What it does | Moves between pages of content | Changes a setting on the same page |
| How the chosen one shows | A line under its label | A filled segment inside a pill |
| How wide it is | The full width it is given | Only as wide as its labels |

Each page says the first row under its title. No person outside the project has tried telling them apart yet.

- **Verified:** the gallery test finds each row's divider and measures it 1 px and 360 px long; the row 48 px from the content's top; the first label in ink, centred, with 16 px clear either side; the second label not ink; the indicator 3 px as wide as the label with round top corners, or 2 px as wide as the tab, sitting on the row's foot. The unit tests check both files and the code, that a tab is the minimum target, and the 14 px above and below the label's line.
- **Hover:** a lighter version of selected. The label turns ink and the selected tab's own line appears in grey, the same width, thickness and place, so choosing the tab only darkens the line. Material fills the whole tab with its 8 per cent state layer. That was drawn first and the designer turned it down, because a grey box does not lead into a line. The grey is the gallery's. The gallery test hovers a tab in each row and checks the label, the line and that nothing is drawn behind the label; the grey box and a label that stays grey were planted and the test caught both.
- **How the label changes:** GPUI settles a text's colour before it knows where the pointer is, so an ink label lies over the grey one and the hover swaps which of them shows.
- **Left as it is:** the tabs are stills, so a click does not choose one, and the hover appears at once with no fade.
- **Left as it is:** tabs with icons, the large tab, and the row that scrolls are tokens only. The gallery shows the common case, labels in a row that fits.
- **Left as it is:** the primary indicator's corners are the file's 3 px even though the file says the value is outdated. The gallery follows what Compose draws.
- **Left as it is:** the unselected label is a reference grey. Material's is the on-surface variant role, which Rustline does not have.

### Text input: no line at rest, a label that says required or optional, and a password's eye

The Component Gallery's Text input is Material's text field, which Google gives two files, `FilledTextFieldTokens` and `OutlinedTextFieldTokens`, version 41.1.19. Most of each file is colour roles, which Rustline does not have. What is left is shared, Body Large for the input and the label, Body Small for the supporting line, 24 px icons, and a 0.38 disabled opacity, or belongs to one form: the filled field's top corners at 4 px with a 1 px indicator along its foot, 2 px when focused, and the outlined field's 4 px corners with a 1 px outline, 3 px when focused. The code keeps the rest: `TextFieldDefaults.kt` sets 280 by 56 px as the minimum and draws the focused indicator and outline at 2 px, so the outlined token's 3 px is never drawn; `TextField.kt` and `TextFieldImpl.kt` keep 16 px round the content, 8 px above and below when a label floats, 4 px to the supporting line, and the line heights, 24 px for the input and 16 px for a floated label. Those stack to 56 px exactly: 8, 16, 24, 8. One module holds both forms, shared constants named once and the rest carrying their form.

The gallery first showed Material's two forms at rest. The designer asked for a field that does not start with an outline, as with Tabs' hover, and for four things a real form needs. So the gallery draws its own field and keeps Material's sizes.

- **The line:** none at rest, only a soft fill with 12 px corners. The pointer brings a 2 px grey line, and selecting the field turns that same line ink. Its 2 px are always kept, so nothing moves.
- **Required or optional:** the label says which, "Email *" or "Phone (optional)", and the page says what the star means. The label stands above the field, a place `TextFieldImpl.kt` also allows, so it stays in view while someone types.
- **Password:** dots with an open eye, or letters with a crossed-out eye. The icon shows what pressing it would do.
- **Phone:** the number needs its country, so a selector stands first in the field: "GB +44", an arrow, then a short line before the number. The letters are there because countries can share a code, as the United States and Canada share +1. Open, it lists each country with its code, using Combobox's row height, padding and shadow.

The fill, the corners and the line under the pointer are the gallery's. The placeholder is a darker grey than other quiet text, 5.3 to 1 on the fill, because the usual grey is only 4.0 to 1 there.

- **Verified:** the gallery test measures the fill of the four fields at rest at 280 by 56 px with round corners and no line on any side at rest; finds the star in ink and "(optional)" in grey; counts ten dots for ten letters; finds an eye 24 px from the end of each password, the second one crossed out; measures the selected field's line at 2 px and its caret; and checks that the pointer brings a grey line, moves nothing, and tints a 40 px round behind the eye. On the phone field it finds the code, the arrow, the 24 px line and the number in that order; when open, the arrow turned and three countries with the chosen one filled; and under the pointer a tint on the code alone. An arrow that does not turn and the wrong country filled were planted and the test caught both. An outline at rest, a missing star and the same eye twice were planted and the test caught each. The unit tests check both files and the code.
- **Left as it is:** the fields are stills. The eye does not switch, the list does not open or close, and a click does not select a field.
- **Left as it is:** the list has three countries as an example. A real one has every country and needs a search.
- **Left as it is:** error and disabled forms, other icons, prefixes, suffixes and the supporting line are tokens only.
- **Left as it is:** Combobox and Date input still start with an outline, as Material draws them.
- **Left as it is:** the outlined focus width stays 3 px in the module, with a note that the code draws 2 px, as the search bar's elevation did. The token is the record; the code is what a Material app shows.

### Toast: Material's snackbar with round corners, and the first dark surface

The Component Gallery's Toast is Material's snackbar, the short message along the foot of the screen. Google's `SnackbarTokens`, version 41.1.19, gives a 4 px container at level 3, 48 px tall for one line and 68 px for two, a 24 px dismiss icon, Body Medium for the message and Label Large for the action. `Snackbar.kt` adds a 600 px maximum width, 16 px from the start to the text, 8 px after the text and 8 px from the action to the end, 14 px above and below the text, 30 px to the first baseline, the offsets for an action on its own line, and the 12 px margin round the whole bar. One line of Body Medium with 14 px above and below is the 48 px bar exactly. Material draws the snackbar in its inverse roles, dark on a light screen, so the gallery's is ink with paper text, the first dark surface on a page; its width is 360 px, the gallery's own, since the code gives only a maximum.

The corners are 12 px, the gallery's own, not Material's 4 px. The designer has asked for a more modern look on several pages, and 12 px is what the text field has, so the two match. Material's 4 px stays in the module.

- **Verified:** the gallery test measures the ink bar at 360 by 48 px at the margin with corners rounder than 4 px and a shadow under it; the message's light text about 16 px in and on the centre line; and the action's light text ending 20 px before the end, the text button's 12 px, from `button_text`, and the bar's 8. Under the pointer it finds a round pill behind the action, 8 px inside the bar. Corners at 4 px and a square hover were planted and the test caught both. The unit tests check the file and the code, that one line stacks to 48 px, that the bar is the minimum target, and that the large bar adds one line of Body Medium.
- **Hover:** the action gains Material's 8 per cent state layer as a light pill, 32 px tall, so it looks like something to press.
- **Left as it is:** the two-line form, the action on its own line, and the dismiss icon are tokens only.
- **Left as it is:** the action is a label with a text button's 12 px padding, not a button of its own. The padding is `button_text::HORIZONTAL_PADDING`, read from `Button.kt`, so the snackbar and the rich tooltip quote one value; Button's row owns the rest of the text button when it comes. Every gallery sample is a still, and so is this one: the label does not press.
- **Left as it is:** 360 px is the gallery's width, as the slider's is 240. The module keeps only the 600 px maximum the code has.

### Toggle: Material's switch, with a solid track when off

The Component Gallery's Toggle is Material's switch. Google's `SwitchTokens`, version 41.1.19, gives a 52 by 32 px pill track with a 2 px outline, a round handle that is 16 px off, 24 px on and 28 px pressed, a 16 px icon inside it, a 40 px state layer, and the disabled opacities, the handle staying solid when on. The file notes its state layer shape is outdated and kept so nothing moves. `Switch.kt` takes every size from the token file and derives the rest: the handle's padding from the track's edge, 4 px on and 8 px off, and its travel, the track's width less its height, 20 px, so the handle's centre moves from 16 px to 36 px.

Material outlines the off track and shrinks its handle to 16 px. The gallery does not. The designer has turned down outlines at rest on Text input and asked for a more modern look elsewhere, so off is a solid grey track with the same 24 px white handle as on, 4 px from the start. The grey is the gallery's: 3.2 to 1 against the page and 3.4 to 1 against the handle, so the switch can be seen when off. Material's sizes for off stay in the module.

- **Verified:** the gallery test measures both tracks at 52 by 32 px with round ends and one colour to the edge, so no outline; both handles at 24 px, 4 px from the end when on and from the start when off; and under the pointer the off track darker, the on track lighter and both handles unmoved. An outline on the off track and an off track that ignores the pointer were planted and the test caught both. The unit tests check the file and the derived sizes, the handle's travel from 16 px to 36 px, the 2 px the pressed handle clears the track by, and the 8 px the state layer falls short of the 48 px target.
- **Hover:** off darkens, a step towards on, and on gains Material's 8 per cent state layer. Material draws a 40 px round layer behind the handle instead, which would stand outside the 32 px track.
- **Left as it is:** the pressed handle, the icons and the disabled forms are tokens only. The switch is a still, so a click does not turn it.
- **Left as it is:** the handle is white, not the page's paper, so the test can tell it from the page; Material's is the on primary role, which Rustline does not have.

### Tooltip: two files, a width the code caps, and the last code row

The Component Gallery's Tooltip is two Material components, the plain tooltip and the rich tooltip, each with a file, version 41.1.19. The plain file gives a 4 px box, Body Small, 8 px either side and 4 px above and below, 40 to 320 px wide and 24 to 56 px tall, and a 4 px gap to the thing it names. One line of Body Small with 4 px above and below is the 24 px box exactly. The rich file gives a 12 px box at level 2, Title Small for the subhead, Body Medium for the paragraph and Label Large for the action; its sizes are in `Tooltip.kt`: 320 px at most, 16 px in at the sides, 28 px to the subhead's baseline, 24 px from that to the paragraph's, 16 px under the paragraph when there is no action, and an action row 36 px tall with 8 px under it. The code also caps the plain tooltip at 200 px, where the token says 320; both are in the module, the token as the record and the cap as what is drawn. One module holds both, with the file named in each constant; the action's 12 px either side is `button_text::HORIZONTAL_PADDING`, the same value the snackbar quotes. The gallery shows one of each, the rich one 240 px wide, the gallery's own width, since the code gives only a maximum. With this row every name in the queue that has a Google token file has been read.

The gallery differs from Material in three small ways, for the more modern look the designer has asked for on other pages. The plain tooltip has 8 px corners, not 4 px. It stands 4 px above a settings icon, since a tooltip with nothing under it does not say what it is for. The rich one is white, like the phone field's list, with its paragraph in grey so the subhead reads first.

- **Verified:** the gallery test measures the plain tooltip at 24 px tall and at least 40 px wide at the margin, with round corners, its word about 8 px from either end and on the centre line; the rich tooltip's surface at 240 px wide with 12 px corners and a shadow under it, its ink starting about 16 px in and 8 to 16 px down; and the icon's 40 px round tint 4 px under the plain tooltip, ending level with the rich one. Under the pointer it finds a round pill behind the action, only as wide as its words. A pill as wide as the tooltip and an icon 10 px away were planted and the test caught both. The unit tests check both files and the code, that one line stacks to 24 px, and the 24 px by which the tooltip falls short of a 48 px target, since it is not one.
- **Hover:** the action gains Material's 8 per cent state layer as a 36 px pill. The icon is drawn as it looks under the pointer, since that is when its tooltip shows.
- **Left as it is:** both tooltips are stills. They are always shown, and do not wait for the pointer.
- **Left as it is:** the rich tooltip's lines are stacked with 8 px above the subhead and 4 px between, not placed by baseline as the code does. GPUI lays out boxes, not baselines; the subhead's baseline lands about 28 px down all the same, and the decision notes the difference rather than hiding it.
- **Left as it is:** the plain tooltip's 320 px token and the code's 200 px cap are both kept, as the outlined text field's 3 px and 2 px are.
- **Left as it is:** the plain tooltip is ink with paper text and the rich one white with ink text, standing in for Material's inverse surface and surface container roles.

### Let a token change one element or all of them

A real app does not write `16.` in a button. It writes a name, such as `button_small::LEADING_SPACE`, and every small button reads it. Until now Rustline refused a name, because changing it would move every button, and nobody had asked for that. Now the editor follows the name to its definition inside the project, and the panel shows the value and the name. Press Save and the panel asks: **This one only** writes the number in place of the name on that line, so one element changes. **All of them** writes the number into the token's own line, so everything that reads it changes. Reset returns either. Pass mark 7 in evals/README.md covers this; it was added after the first six passed, so it is logged here.

- **Verified:** `tests/editor.rs` proves both choices change one line and leave the other file alone, and `examples/one-button/tests/token.rs` drives the panel in a hidden window. We planted the likely mistake, "All of them" changing the spacing token the button's token points to, and both tests caught it.
- **Left as it is:** "All of them" changes the token's own line, `LEADING_SPACE`, never the `SPACE_200` it points to. That spacing step is shared by every component; a button's padding is not the place to change it.
- **Left as it is:** the other buttons move only when the app is rebuilt, because the running app was built from the old value. The panel says so.
- **Left as it is:** a name is refused when it is defined nowhere in the project folder, not as a plain number, or when a short name could mean two definitions. Each refusal says why.
- **Left as it is:** the two labels say "this one" and "all of them", not "this button" and "all small buttons", because the panel does not know what the element is. The sentence above them names the token. No person has judged the labels yet.

### Show a press straight away

The controls acted on release and showed nothing on press, which felt like a delay. Every button now has a hover colour and a darker press colour.

### Save when the person lets go

Dragging only previews. One drag makes one save and one undo step.

### Save with a button, and Reset instead of Undo

Changed the same day, on the designer's review. Letting go saved silently, and Less, More and Undo made three small buttons that each did a little. Now letting go leaves the new size on screen, marked "Not saved yet", and one primary **Save** writes it. **Reset** puts the file back as it was when the app was built, and the token's file with it. "Choose something else" became a quiet **Choose another** at the bottom, because it is a way out, not the next step. "Saved in lib.rs" appears only after a save.

- **Verified:** `examples/one-button/tests/visual.rs` checks that letting go writes nothing, Save writes one number, a second Save writes the next, and Reset returns the file byte for byte. `tests/editor.rs` checks Reset returns both files after a detach and a token change.
- **Left as it is:** the editor keeps `undo`, one step at a time, for pass mark 3 and for a later keyboard shortcut. The panel does not show it.
- **Changed later that day:** more than padding. See the next entry.

### Fewer words in the panel, and a library in the gallery

Changed on the designer's review of the rows. The line under the buttons said what the rows already showed, and Choose another was a third button for a rare act. Now the panel shows text only when it has news: a limit reached, a refusal, or Saved. A token's name sits in small type under its row, and when Save stops at a token the two answers sit under that row's slider. Choosing something else is a grid icon, top left of the panel so it does not sit beside the app's own top right corner. The panel runs inside other people's apps and cannot count on an icon file being served, so it embeds the SVG's bytes and GPUI draws them as an image. The gallery's Button page has a library icon, top right, also 48 px, that opens a list of all 60 components in alphabetical order; the one with a page is in ink and opens, the rest are grey so the queue is visible. Both icons are Google's `grid_view` symbol, a grid of four squares as the designer asked, Apache 2.0, kept with the licence beside each file.

- **Verified:** `examples/gallery/tests/visual.rs` clicks the icon, sees the states row gone and one name in ink, clicks that name and sees Button's page again. `examples/one-button/tests/visual.rs` and `tests/token.rs` find the sliders and buttons in the picture, since the rows move as captions and questions come and go.
- **Left as it is:** the panel's pick control and the gallery's library use the same grid symbol, the designer's choice. They sit in different corners of different surfaces. Hypothesis: that is enough to tell them apart; a designer session will say.

### A row per property, as in Figma's panel

A designer does not only change side padding. Figma gives each property its own field: padding, gap, corner radius, size. The panel now shows one row per property the element actually writes with a number: `.px(px(…))` is side padding, `.h(px(…))` height, `.gap(px(…))` gap and `.rounded(px(…))` corner radius, in that order. Each row has its own slider and its own limits. One Save writes every row let go of, asking at each token in turn; one Reset puts every file back. The gallery's playground gains a Height row at once, because it already reads `CONTAINER_HEIGHT`.

- **Verified:** `tests/editor.rs` lists an element's properties in reading order, changes each on its own line within its own limits, and leaves out a fully round element's radius and a property set twice. `examples/one-button/tests/token.rs` drives two rows: Save asks about padding first, then height.
- **Left as it is:** a Material button has no vertical padding token; its height is the token. So the second row is height, not vertical padding.
- **Left as it is:** the limits for height, gap and corner radius are defaults from Material's scales, 32 to 56, 0 to 24 and 0 to 28 px, until an app sets its own with `with_limits`. Hypothesis.
- **Left as it is:** a token read through a module alias, as the one-button app reads `m3::HEIGHT`, cannot be followed, so that row does not appear. The alias is the app's choice; the fix is to read the token by its module's name.
- **Left as it is:** a fully round element, `.rounded_full()`, shows no corner row. There is no number to change, and turning round into a radius is a different edit.

### Left for later

- **Keyboard and screen reader use.** The panel needs a mouse today. This gets its own pass.
- **Keeping the new size on screen.** The saved size disappears from the app when something else is chosen, until the app is run again.
- **Other styles.** Only side padding written as `.px(px(8.))` works.

### Build it even though Zed could

- **Verified:** Zed's own [inspector](https://github.com/zed-industries/zed/blob/main/crates/inspector_ui/README.md) can change a style in a running app. Its README lists saving that change to the source as a future idea.
- **Hypothesis:** saving to the code is a feature others will add. Making it feel right for designers is the part worth owning.
- **Verified:** [gpui-devtools](https://github.com/joris-gallot/gpui-devtools) lists live editing on its roadmap. [Swift Live Edit](https://github.com/danarocha-br/swift-live-edit) already suggests design tokens and shows where a value comes from. Those features are the bar, not the edge.

### Look for the need where designers talk

The hypothesis says designers want to adjust the real app themselves, and the research so far found engineers, not designers. On the designer's ask we searched for people describing the pain in their own words before building more. Reddit was the target and could not be reached from the tools we had, so the README's "What people say about the pain" carries Hacker News, Figma forum and tool documentation instead, each labelled read or snippet. The honest result is that the need is still open: spacing mismatches cause real back and forth, lost inspector tweaks are a known pain, and nobody we found asks to nudge the running app. We build the next rows anyway, because the first two sessions in evals/SESSIONS.md are the real test, and the gallery needs more than padding before a designer can try it properly.

- **Verified:** the nine sources in the README, 2026-12-24.
- **Unknown:** what designers say on Reddit. It needs a person's browser.
- **Left as it is:** no claim in the README or in the story rests on the Reddit gap. The "no designers asking" line stays.

### Test the need as well as the tool

- **Unknown:** whether designers feel this problem in Rust apps. Our searches found engineers complaining about slow changes, and no designers. Reddit could not be searched.
- **Hypothesis:** the founder is a designer and has felt this problem. That is one person, and the person building the tool, so it does not count as a Part 2 session.

### Write the session script before the sessions

- **Unknown:** whether designers want this is still the biggest gap. A fixed script stops us leading people towards a yes.
- We ask about a real past change before showing the app, so the answer is not shaped by the demo.
- **Left alone:** recruiting, payment and recording tools. We will choose them when we book the first session.

### Score sessions with written rules

Pass and fail are written down before the first session, with a version number. A second person marks the first sessions, so the result does not rest on one opinion. Automated checks compare files exactly, because the edit is deterministic.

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

### Run the checks once per push

GitHub ran the workflow twice for every change, once for the push and once for the description edit, and its Mac queue gives up on a job that waits fifteen minutes. Two Mac jobs per change doubled the wait and left cancelled runs that blocked the merge button. Now a new push cancels the run it replaces, and a description edit runs only the Ubuntu checks, because it changes no code.

- **Verified:** the cancelled jobs had zero steps and were dropped after fifteen minutes in the queue, on pull request 7, 2026-12-24.
- **Corrected the same day:** skipping the Mac job on a description edit opened a hole. GitHub counts a skipped required check as passed, and the newest run wins, so editing a description while the real build was still running turned the merge button green. We saw it on pull request 9. The Mac check now lives in its own workflow, `app.yml`, which does not fire on a description edit, so an edit never creates an `app` check run at all. The required check keeps its name.

### Build on GitHub's Intel Macs

GitHub's annotation on the dropped jobs said it: "The job was not acquired by Runner of type hosted even after multiple attempts. Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue times." Every Apple silicon job that afternoon waited fifteen minutes and was dropped, reruns included, and two pull requests sat ready and unmergeable. The Intel pool is a separate queue, so the Mac check runs there now. The tests measure from pictures at whatever scale the window gives, so the machine's chip does not change what they prove.

- **Verified:** the annotations on runs 51624035662 and 51626375163, 2026-12-24.
- **Left as it is:** the app is built and used on Apple silicon. Only the check moves. When the Apple silicon pool is reliable again, one line moves it back.

### Keep the compiled crates between Mac jobs

The Mac job took about 16 minutes and its tests about 12 seconds. The rest was compiling. Every job starts on an empty Mac, and it built GPUI three times: for clippy, for the tests, and in a folder of its own for the ten edits. Now GitHub keeps the compiled crates for each Rust version and `Cargo.lock`, and the ten edits build in the same folder as the tests. Every check still runs, and our own code is rebuilt every time.

- **Verified:** on pull request 56, 2026-12-30, clippy's build took 4 min 28 s, the tests' 4 min 22 s and the ten edits 6 min 43 s. A line that does not compile was planted in the example, and all ten builds failed.
- **Verified:** 295 of the 307 crates in the app are built the same way by the tests. GPUI is not, because the tests turn on its `test-support` feature.
- **Hypothesis:** a job that finds the cache saves several minutes. The first job after a new Rust version or a changed `Cargo.lock` still builds everything.
- **Left as it is:** the ten edits still build the app without `test-support`, as a person's own build does. Nothing else in the job builds it that way.
- **Left as it is:** the wait for a Mac. The cache cannot shorten GitHub's queue.
- **Left as it is:** the job still runs for changes to notes only. Skipping it would make a required check pass without a build.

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

### Help people and AI tools find Rustline

Search engines and AI assistants mostly find a GitHub project through its description and topics. The repo now has the topics gpui, rust, zed, design-tools and design-to-code. A short llms.txt at the root gives AI tools a plain summary and links to the main docs. It has no keyword list, because that reads as search spam.

## Still open

- **Design tokens, the rest of it:** a size kept in one named place can now be changed for one element or for all of them, when the name is a plain `const` inside the project. Still refused: a token that is a sum or a call, a token from a published crate outside the project, and GPUI's own spacing methods such as `.px_3()`, which already form a scale and may deserve the same two choices.
- **More than four properties:** height, gap and corner radius joined side padding. Figma also offers padding per side, width, position, colour, type and shadow. Each is a line in one list in the editor, once someone wants it; colour and type are not single numbers and need their own design.
- **How well this works in a real app:** GPUI points to the exact line and column that made an element, and that was enough here. Bigger apps often build buttons from shared parts, where one number changes many buttons. That is unknown.

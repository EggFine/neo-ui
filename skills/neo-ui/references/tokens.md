# neo-look tokens

Controls take their sizes, corners, durations and colours from `neo_look`, never as numbers written where they are used: the values follow the chosen `Look` (its size, roundness and motion). Colours come from the theme (`cx.theme().border`, with `gpui_kit::component::ActiveTheme` or `neo_ui::prelude::*`) or from neo-look's functions below.

## sizes

| name | type | value | what it is |
|---|---|---|---|
| `TITLE_BAR` | `Rems` | `Rems(2.625)` | How tall the window's title bar is. Whatever slides in over the page (a sheet at the side) starts under it. |
| `CONTROL_XS` | `Rems` | `Rems(1.75)` | How tall a control is (a button, a field, one choice of several), in the web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`. |
| `CONTROL_SM` | `Rems` | `Rems(2.)` | How tall a control is (a button, a field, one choice of several), in the web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`. |
| `CONTROL` | `Rems` | `Rems(2.25)` | How tall a control is (a button, a field, one choice of several), in the web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`. |
| `CONTROL_LG` | `Rems` | `Rems(2.5)` | How tall a control is (a button, a field, one choice of several), in the web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`. |
| `CONTROL_2XS` | `Rems` | `Rems(1.5)` | A control a little shorter than `h-7`, for rows stacked three high, as a ribbon group stacks its small buttons. |
| `FIELD_ICON` | `Rems` | `Rems(0.9375)` | How big the icon at the start of a field is, a search field's magnifier above all, so that every search box shows the same one. |
| `RIBBON_TAB` | `Rems` | `Rems(2.)` | A ribbon, the band of commands across the top of a document window: its row of tabs; one row of a group's small controls (a `2xs` control's height); a group's body, three such rows high, which a larg… |
| `RIBBON_ROW` | `Rems` | `CONTROL_2XS` | A ribbon, the band of commands across the top of a document window: its row of tabs; one row of a group's small controls (a `2xs` control's height); a group's body, three such rows high, which a larg… |
| `RIBBON_BODY` | `Rems` | `Rems(4.5)` | A ribbon, the band of commands across the top of a document window: its row of tabs; one row of a group's small controls (a `2xs` control's height); a group's body, three such rows high, which a larg… |
| `RIBBON_LABEL` | `Rems` | `Rems(1.25)` | A ribbon, the band of commands across the top of a document window: its row of tabs; one row of a group's small controls (a `2xs` control's height); a group's body, three such rows high, which a larg… |
| `RIBBON_ICON` | `Rems` | `Rems(1.5)` | A large ribbon button's icon, and how narrow such a button gets. |
| `RIBBON_LARGE_MIN` | `Rems` | `Rems(3.)` | A large ribbon button's icon, and how narrow such a button gets. |
| `RIBBON_TILE` | `Rems` | `Rems(4.5)` | How wide one choice of a ribbon gallery is. |
| `RIBBON_ARROW` | `Rems` | `Rems(0.875)` | How wide an arrow beside a button is (a split button's, a gallery's "more"), and how large the launcher at the end of a group's name is. |
| `RIBBON_LAUNCHER` | `Rems` | `Rems(1.)` | How wide an arrow beside a button is (a split button's, a gallery's "more"), and how large the launcher at the end of a group's name is. |
| `BACKSTAGE_NAV` | `Rems` | `Rems(10.)` | A backstage, the page a ribbon's application tab opens: how wide its column of commands is, and how large the name over the page it shows. |
| `PAGE_TITLE` | `Rems` | `Rems(1.75)` | A backstage, the page a ribbon's application tab opens: how wide its column of commands is, and how large the name over the page it shows. |
| `ZOOM_SLIDER` | `Rems` | `Rems(6.)` | How wide the zoom slider in a status bar is, between its minus and plus buttons, as Word and Excel draw theirs. |
| `LIST_MENU_MAX` | `Rems` | `Rems(20.)` | How tall a list that drops down from a select or a combo box grows before it scrolls: about ten rows. |
| `SWATCH` | `Rems` | `Rems(1.125)` | One swatch of a palette of colours, as Word's and Excel's colour menus draw theirs, and the space between two of them. |
| `SWATCH_GAP` | `Rems` | `Rems(0.25)` | One swatch of a palette of colours, as Word's and Excel's colour menus draw theirs, and the space between two of them. |
| `COLOUR_PICKER_MIN` | `Rems` | `Rems(14.)` | How narrow a colour picker gets: its plane, strips, swatches and fields keep their shape at this width however little room the row it sits in gives it. |
| `SHEET_TAB` | `Rems` | `Rems(1.75)` | How tall the row of a workbook's sheet tabs is, at the foot of its window, and how narrow a tab gets. |
| `SHEET_TAB_MIN` | `Rems` | `Rems(3.5)` | How tall the row of a workbook's sheet tabs is, at the foot of its window, and how narrow a tab gets. |
| `THUMB_GAP` | `Rems` | `Rems(0.5)` | The space round each thumbnail of a list of slides or pages, and how wide the column of their numbers is. |
| `THUMB_NUMBER` | `Rems` | `Rems(1.75)` | The space round each thumbnail of a list of slides or pages, and how wide the column of their numbers is. |
| `SPLIT_GRIP` | `Rems` | `Rems(0.5)` | A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer, while dragged or with the keyboard's fo… |
| `SPLIT_BAR` | `Rems` | `Rems(0.1875)` | A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer, while dragged or with the keyboard's fo… |
| `SPLIT_STEP` | `Rems` | `Rems(0.625)` | A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer, while dragged or with the keyboard's fo… |
| `SPLIT_STEP_LARGE` | `Rems` | `Rems(3.125)` | A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer, while dragged or with the keyboard's fo… |
| `SPLIT_PANE_MIN` | `Rems` | `Rems(3.)` | A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer, while dragged or with the keyboard's fo… |
| `CHECKER` | `Rems` | `Rems(0.25)` | One square of the chequered ground an opacity is shown over. |
| `GRID_HEADER` | `Rems` | `Rems(1.25)` | How tall a spreadsheet's column headers are at 100%, as Excel's: the grid scales them with its zoom. |
| `GRID_BUTTON` | `Rems` | `Rems(0.9375)` | How large the button a spreadsheet's cell may carry is at 100% (Excel's filter button on a header row): the grid scales it with its zoom. |
| `NAME_BOX` | `Rems` | `Rems(7.)` | How wide a formula bar's name box is, and how tall its formula field grows to when the bar is expanded, in lines. |
| `ATTACHMENT_CHIP` | `Rems` | `Rems(15.)` | The box a prompt to an AI is written in: how many lines its text grows to before it scrolls inside, and how wide the chip of a file attached to it gets. |
| `PROMPT_SUGGESTIONS_WIDTH` | `Rems` | `Rems(20.)` | The list of suggestions a prompt box opens under `/` or `@`: how many rows it shows before it scrolls, and how wide it is at most. |
| `CAPTION` | `Rems` | `Rems(0.8125)` | The small type size (the web interface's `--text-xs`): second lines and counts. |
| `BODY` | `Rems` | `Rems(0.8824)` | The type size controls and labels are written in (`--text-sm`). |
| `HEADING` | `Rems` | `Rems(1.)` | The type size of a heading over a group of fields or a section (`--text-base`); `neo_ui::chrome::SectionHeader` writes its title in it. |

## durations

| name | type | value | what it is |
|---|---|---|---|
| `TYPEAHEAD_RESET` | `Duration` | `Duration::from_secs(1)` | How long a pause between keys starts typing a choice's name afresh, in a select that is not searched (the web's and Windows' one second). |
| `FAST` | `Duration` | `Duration::from_millis(120)` | The web interface's four speeds (`--motion-fast`, `--motion-base`, `--motion-slow`, `--motion-slower`): a colour under the pointer; something small that moves; something that slides in or fills; a la… |
| `BASE` | `Duration` | `Duration::from_millis(180)` | The web interface's four speeds (`--motion-fast`, `--motion-base`, `--motion-slow`, `--motion-slower`): a colour under the pointer; something small that moves; something that slides in or fills; a la… |
| `SLOW` | `Duration` | `Duration::from_millis(260)` | The web interface's four speeds (`--motion-fast`, `--motion-base`, `--motion-slow`, `--motion-slower`): a colour under the pointer; something small that moves; something that slides in or fills; a la… |
| `SLOWER` | `Duration` | `Duration::from_millis(400)` | The web interface's four speeds (`--motion-fast`, `--motion-base`, `--motion-slow`, `--motion-slower`): a colour under the pointer; something small that moves; something that slides in or fills; a la… |

## radii

| name | type | value | what it is |
|---|---|---|---|
| `radius_sm` | `Pixels` | `radius_sm(cx)` | The web interface's steps of roundness (`--radius-sm` to `--radius-xl`), each a part of the one radius the theme holds. Change that one and every corner follows, so a corner is always one of these an… |
| `radius_md` | `Pixels` | `radius_md(cx)` |  |
| `radius_lg` | `Pixels` | `radius_lg(cx)` |  |
| `radius_xl` | `Pixels` | `radius_xl(cx)` |  |
| `radius_control_sm` | `Pixels` | `radius_control_sm(cx)` | The corner of a small control, the size a toolbar's are (`min(--radius-md, 12px)`): capped, so that the roundest setting does not make a pill of something this low. |
| `radius_control_xs` | `Pixels` | `radius_control_xs(cx)` | The same for the smallest controls (`min(--radius-md, 10px)`). |

## colours

| name | type | value | what it is |
|---|---|---|---|
| `generated_cover_tint` | `Hex` | `generated_cover_tint(..)` | Dominant vivid colour of the generated cover for `seed`, matching `generatedCoverTint` in `src/lib/generated-cover.ts`. |
| `sample_picture_tint` | `Option<Hex>` | `sample_picture_tint(..)` | Samples the dominant hue-binned vivid colour from an image file on disk (`32×18` thumbnail, 12 hue bins weighted by `weight²`, deepened to `>= 0.45` saturation), matching `samplePictureTint` in `src/… |
| `light_primary` | `Hsla` | `light_primary(cx)` | The chosen look's primary colour as its light mode has it, whatever the mode now: an accent made to read on white, for what stays white in a dark interface too, such as a spreadsheet's paper. |
| `accent_dot` | `Background` | `accent_dot(cx)` | What fills the dot that stands for an accent in the settings: the colour its buttons take in the mode that is on; for Neo the mark's own run of colours, and for Mono its two sides, the dark and the l… |
| `tone_dot` | `Option<Hsla>` | `tone_dot(..)` | A ready-made tone's own colour, for its dot. `Auto` has none. |
| `picked` | `Hsla` | `picked(..)` | A picked colour, as it is. |
| `fitted_accent` | `(Hsla, bool)` | `fitted_accent(cx)` | A picked colour as the accent would use it in the mode that is on, and whether that is visibly darker or lighter than the pick: an accent has to read as a button under text and as text on the page. |
| `picker_inks` | `(Hsla, Hsla)` | `picker_inks(..)` | White and black, as a colour picker lays them over a hue and rings its knobs with them. |
| `hue_stops` | `[Hsla; 7]` | `hue_stops(..)` | Once round the wheel in six even steps, ending where it began: the strip a hue is picked from. |
| `quick_picks` | `[Hex; 10]` | `quick_picks(..)` | Ready picks under a colour picker: the web interface's ten. |
| `checker_inks` | `(Hsla, Hsla)` | `checker_inks(..)` | The light and the dark squares of the chequered ground an opacity is shown over. |
| `standard_colours` | `[Hex; 10]` | `standard_colours(..)` | The ten standard colours of Office's colour menus, in their order: dark red, red, orange, yellow, light green, green, light blue, blue, dark blue and purple. |
| `theme_colours` | `[Hex; 10]` | `theme_colours(..)` | The ten colours of Office's default theme, as its colour menus' first row shows them: background 1 and text 1, background 2 and text 2, then the six accents. |
| `any_colour` | `[Hsla; 4]` | `any_colour(..)` | Four colours round the wheel, for the dot that stands for "any colour". |
| `mark_on` | `Hsla` | `mark_on(..)` | White or near-black, whichever reads better on a picked colour: for a mark drawn on a swatch of it. |
| `mix` | `Hsla` | `mix(..)` | `amount` of one colour over the rest of another, as CSS `color-mix` in sRGB does it. |
| `card` | `Hsla` | `card(cx)` | What a card is filled with: a surface lifted off the page. |
| `warning` | `Hsla` | `warning(cx)` | Needs attention, but fixable (`--warning` in `index.css`). |
| `group_swatches` | `[(&'static str, Hex, Hsla); 6]` | `group_swatches(..)` | The six group colour swatches (`GROUP_COLOR_SWATCHES` in `InstanceLifecycleModals.tsx`), each as `("#rrggbb", Hex, Hsla)`. |
| `aurora_stops` | `[Hsla; 3]` | `aurora_stops(cx)` | The three ambient aurora colours for the Home hero (`HomeHeroAurora` in `index.css`). |
| `mica_chrome_fill` | `Hsla` | `mica_chrome_fill(cx)` | Chrome tint over Windows 11 Mica, preserving a subtle [`Tone`]-aware tint floor when a non-neutral surface tone is active and staying crystal clear under [`Tone::Neutral`] or [`Mode::Black`]. |
| `backdrop_chrome_fill` | `Hsla` | `backdrop_chrome_fill(cx)` | Chrome tint (`titlebar` + `sidebar`) over `kind` at `strength` (`10..=80`), preserving a subtle [`Tone`]-aware tint floor when `Tone != Tone::Neutral` while keeping pure native Mica/Acrylic crystal c… |
| `backdrop_page_fill` | `Hsla` | `backdrop_page_fill(cx)` | Main content page surface fill harmonized with `kind` at `strength` (`10..=80`). Returns clean opaque `theme.background` for [`BackdropKind::None`], and a calibrated WCAG AA-safe harmonious surface f… |
| `chrome_hover` | `Hsla` | `chrome_hover(cx)` | What the chrome (title bar, sidebar) shows under the pointer: its accent, let through at 70%. |
| `server_message` | `(Hsla, Hsla)` | `server_message(..)` | The plate a server's own message (its MOTD) is shown on, and the colour of what the message does not colour itself. The message is written for the game's dark screen, in the game's colours, so the pl… |
| `colour_named` | `Option<Hsla>` | `colour_named(..)` | A colour that comes with what is shown rather than from the theme, such as one a server's message asks for: `#rrggbb`. |
| `scrim` | `Hsla` | `scrim(..)` | What dims the window behind something laid over it, such as a drawer. |
| `picture_shade` | `[(Hsla, f32); 3]` | `picture_shade(..)` | The shade laid over a picture that text sits on: a little at the top, none a third of the way down, most at the foot. Each with where it stands, from 0 at the top to 1 at the foot. |
| `brand_run` | `[(Hsla, f32); 4]` | `brand_run(..)` | The brand's own colours, from sky blue to green, as the logo and a picture drawn for an instance that has none run through them: each with where it stands along the way. |

## easing

| name | type | value | what it is |
|---|---|---|---|
| `ease_out_quint` | `f32` | `ease_out_quint(along)` | How entering or settling elements move (`--ease-out-quint`): off quickly, then settling. |
| `ease_out_expo` | `f32` | `ease_out_expo(along)` | Exponential ease-out (`--ease-out-expo`), used for card backdrop/scale reveals. |
| `ease_in_quad` | `f32` | `ease_in_quad(along)` | Quadratic ease-in (`--ease-in` / `power2.in`), used for brisk exits. |

## look

| name | type | value | what it is |
|---|---|---|---|
| `Mode` | `enum` | `Light \| Dark \| Black` | Light, dark, or the dark that is black itself (for OLED screens). |
| `Accent` | `enum` | `Neo \| Mono \| Emerald \| Sky \| Violet \| Amber \| Rose \| Custom` | The colour of what is pressed and what is chosen. |
| `Tone` | `enum` | `Auto \| Neutral \| Warm \| Navy \| Custom` | The colour the surfaces lean to. `Auto` leaves that to the accent. |
| `Roundness` | `enum` | `Sharp \| Standard \| Round` | How round corners are. |
| `Scale` | `enum` | `Compact \| Small \| Standard \| Large` | How large the whole interface is: everything in it is measured in rems, and this is the size of one. (The stored names are older than what the settings call them: "comfortable" is the standard size,… |
| `Motion` | `enum` | `Full \| Reduced \| Off` | How much moves. `Full` still gives way to the system's own setting. |
| `Density` | `enum` | `Compact \| Standard \| Roomy` | How close the rows of a list are. |
| `BackdropKind` | `enum` | `None \| Image \| Mica \| MicaAlt \| Acrylic` | What shows behind the window's chrome (title bar and sidebar). |
| `Typeface` | `enum` | `Bundled \| System \| Named` | What the interface is written in. |
| `Look::with_accent` | `Look` | `pub fn with_accent(mut self, accent: Accent) -> Self` |  |
| `Look::with_backdrop_blur` | `Look` | `pub fn with_backdrop_blur(mut self, blur: u8) -> Self` |  |
| `Look::with_backdrop_kind` | `Look` | `pub fn with_backdrop_kind(mut self, kind: BackdropKind) -> Self` |  |
| `Look::with_backdrop_path` | `Look` | `pub fn with_backdrop_path(mut self, path: impl Into<SharedString>) -> Self` |  |
| `Look::with_backdrop_strength` | `Look` | `pub fn with_backdrop_strength(mut self, strength: u8) -> Self` |  |
| `Look::with_custom_accent` | `Look` | `pub fn with_custom_accent(mut self, colour: Hex) -> Self` | A colour of the user's own for the accent, and on. |
| `Look::with_custom_tone` | `Look` | `pub fn with_custom_tone(mut self, colour: Hex) -> Self` | A colour of the user's own for the surfaces to lean to, and on. |
| `Look::with_density` | `Look` | `pub fn with_density(mut self, density: Density) -> Self` |  |
| `Look::with_mode` | `Look` | `pub fn with_mode(mut self, mode: Mode) -> Self` |  |
| `Look::with_motion` | `Look` | `pub fn with_motion(mut self, motion: Motion) -> Self` |  |
| `Look::with_roundness` | `Look` | `pub fn with_roundness(mut self, roundness: Roundness) -> Self` |  |
| `Look::with_scale` | `Look` | `pub fn with_scale(mut self, scale: Scale) -> Self` |  |
| `Look::with_tone` | `Look` | `pub fn with_tone(mut self, tone: Tone) -> Self` |  |
| `Look::with_typeface` | `Look` | `pub fn with_typeface(mut self, typeface: Typeface) -> Self` |  |

## limits

| name | type | value | what it is |
|---|---|---|---|
| `BACKDROP_STRENGTH_MIN` | `u8` | `10` |  |
| `BACKDROP_STRENGTH_MAX` | `u8` | `80` |  |
| `BACKDROP_STRENGTH_DEFAULT` | `u8` | `40` |  |
| `BACKDROP_BLUR_MIN` | `u8` | `0` |  |
| `BACKDROP_BLUR_MAX` | `u8` | `32` |  |
| `BACKDROP_BLUR_DEFAULT` | `u8` | `8` |  |
| `FOCUS_EDGE` | `Pixels` | `px(2.)` | How thick the edge of a field (a text field, a search field, a select) is while it has the focus: its border turns the accent and grows inward to this, so that nothing inside it moves. A field wears… |
| `FOCUS_GAP` | `Pixels` | `px(2.)` | How far the focus line round a control without a border of its own stands off its edge: what the control sits on shows between the two, so that the line is told apart from a fill of the same colour,… |
| `CJK_FALLBACKS` | `&[&str]` | `&["DengXian", "Microsoft YaHei", "PingFang SC", "Noto Sans CJK SC", "Source Han Sans SC", "Noto Sans SC", "WenQuanYi Mi…` | The fonts that Chinese text falls back on, in order, where the font a text is set in has no glyph for a character: so that Han characters take their Simplified Chinese forms whatever the system's lan… |
| `FORMULA_BAR_LINES` | `usize` | `4` | How wide a formula bar's name box is, and how tall its formula field grows to when the bar is expanded, in lines. |
| `PROMPT_LINES` | `usize` | `8` | The box a prompt to an AI is written in: how many lines its text grows to before it scrolls inside, and how wide the chip of a file attached to it gets. |
| `PROMPT_SUGGESTIONS` | `usize` | `6` | The list of suggestions a prompt box opens under `/` or `@`: how many rows it shows before it scrolls, and how wide it is at most. |
| `THEME_PRESET_NEO_DAWN` | `&str` | `"neo-dawn"` | Canonical preset identifier for the default Neo Dawn theme. |
| `THEME_PRESET_NEO_NIGHT` | `&str` | `"neo-night"` | Canonical preset identifier for the Neo Night theme. |
| `THEME_PRESET_GRAPHITE` | `&str` | `"graphite"` | Canonical preset identifier for the Graphite theme. |
| `THEME_PRESET_PARCHMENT` | `&str` | `"parchment"` | Canonical preset identifier for the Parchment theme. |
| `THEME_PRESET_NIGHT_FLIGHT` | `&str` | `"night-flight"` | Canonical preset identifier for the Night Flight theme. |
| `THEME_PRESET_CUSTOM` | `&str` | `"custom"` | Canonical preset identifier for a custom theme combination. |
| `NEOTHEME_FILE_EXTENSION` | `&str` | `".neotheme.json"` | File extension for portable theme files. |
| `NEOTHEME_FORMAT_ID` | `&str` | `"neocraft-theme"` | Wire `format` discriminator inside `.neotheme.json`. The value is the one the first theme files were written with; it stays as it is so that those files, and the apps that read them, keep working. |
| `NEOTHEME_FORMAT_VERSION` | `u64` | `1` | Wire schema version supported for `.neotheme.json`. |
| `THEME_NAME_MAX_CHARS` | `usize` | `24` | Maximum character length for a saved custom theme's display caption. |
| `DEFAULT_THEME_PRESETS` | `[ThemePreset; 6]` | `[ThemePreset::new(THEME_PRESET_NEO_DAWN, "common.appearance.themes.builtin.neo_dawn", Mode::Light, Accent::Neo, Tone::A…` | The framework's default catalog in display order: `Neo Dawn`, `Neo Night`, `Graphite`, `Parchment`, `Night Flight`, then the `"custom"` card (always last). |

## Theme colours

The kit's theme colours neo-ui's controls read (`cx.theme().<name>`), most used first:

`foreground` (74), `muted_foreground` (60), `primary` (47), `background` (35), `border` (35), `danger` (30), `muted` (24), `ring` (17), `input` (15), `primary_foreground` (8), `sidebar` (8), `popover` (7), `secondary` (6), `transparent` (6), `accent_foreground` (5), `sidebar_foreground` (5), `switch` (5), `accent` (4), `danger_foreground` (4), `popover_foreground` (4), `primary_hover` (4), `sidebar_accent` (3), `sidebar_accent_foreground` (3), `skeleton` (3), `warning` (3), `highlight_theme` (2), `list_active` (2), `list_hover` (2), `secondary_foreground` (2), `success` (2)

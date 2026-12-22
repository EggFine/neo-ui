# neo-ui components

Every public item of the workspace's library crates (version 0.2.0), at the path an app imports it by, generated from the source. Kinds: `element` is an element builder (`.child(Button::new(..))`), `entity` lives in an `Entity` (`cx.new(..)`). Ask the MCP server's `get_component` for one item in full.

## `neo_ui` (neo-ui)

neo-ui's controls, window chrome and shell motion.

### `neo_ui`

- `neo_ui::AlphaPicked` (struct) — How opaque the colour is was changed, to this, from 0 (not at all) to 1 (wholly): told by a picker [with a strip for it](ColourPicker::with_alpha).
- `neo_ui::BACKDROP_SETTLE` (const) — How long a native backdrop takes to ease back to its translucency after a reveal.
- `neo_ui::Button` (element) — A button. Filled and quiet looks, four sizes, a label, an icon before it, or an icon alone.
- `neo_ui::ChatAvatar` (struct) — The picture beside a message: initials, a picture, or an icon, in a circle.
- `neo_ui::ChatList` (element) — A conversation with an AI, scrolled: thousands of messages, of any height and growing as they are written, cost only the few in view.
- `neo_ui::ChatListState` (struct) — A conversation's list, as the app keeps it: how many messages it has, where it is scrolled to, and whether it follows the newest one.
- `neo_ui::ChatMessage` (element) — One message of a conversation with an AI: a person's words, a reply, a note about the conversation, or an error.
- `neo_ui::ChatRole` (enum) — Who a message is from, which decides how it is drawn.
- `neo_ui::Checkbox` (element)
- `neo_ui::CheckboxState` (reexport)
- `neo_ui::Choice` (element) — One standalone choice drawn like an `Apart` [`Segmented`] item (can act as a Popover trigger).
- `neo_ui::ClearFiltersButton` (element) — Standard outline small button for clearing filters or search text (`ClearFiltersButton` in `states.tsx`).
- `neo_ui::CollapsibleSection` (element)
- `neo_ui::ColourMenu` (element) — The panel of an Office colour button: parts given by its owner, in this order, each left out until given.
- `neo_ui::ColourPicked` (struct) — The colour was changed, to this.
- `neo_ui::ColourPicker` (entity)
- `neo_ui::ColourSwatches` (element) — A grid of colours, `columns` to a row, one of which may be chosen.
- `neo_ui::ComboBox` (element) — A field that takes a value of its own or one of its suggestions.
- `neo_ui::ComboFilter` (enum) — Which suggestions the list shows as the user types.
- `neo_ui::Confirm` (struct) — What to ask, and under which names the two answers go.
- `neo_ui::ContextMenuArea` (element) — An element with the menu it opens on a right click, made by [`ContextMenuExt::context_menu`]. The styles, children and handlers given to it are the element's o…
- `neo_ui::ContextMenuExt` (trait) — An element that opens a [`Menu`] where it is right-clicked, or under its corner on Shift+F10 while the focus is in it.
- `neo_ui::Copied` (struct) — What a copy button of a page put on the clipboard: which button (its id, such as a contact's) and what it copied. The About page and the channel popover hand i…
- `neo_ui::CopyButton` (element) — A button that copies `value` to the clipboard. For a moment after ([`FEEDBACK_DEBOUNCE`]) it shows a check and "Copied" in the accent colour, as the About page…
- `neo_ui::Dialog` (struct) — A dialog as [`Dialog::open`] hands it to be filled in.
- `neo_ui::DialogFooter` (element) — The buttons along the bottom of a dialog. The way out comes first, then the answers, the one most worth giving last; all of them sit at the end, and [`Self::st…
- `neo_ui::DialogHandle` (struct) — The dialog [`Dialog::open`] opened, kept to close it later.
- `neo_ui::DropdownMenu` (trait) — An element that drops a [`Menu`] when pressed: a [`Button`], a [`crate::ribbon::RibbonButton`], or anything else that is styled, takes presses and shows when i…
- `neo_ui::DropdownMenuPopover` (element) — A trigger with the menu it drops; see [`DropdownMenu`].
- `neo_ui::EmptyState` (element) — Shared empty-list placeholder (`EmptyState` in `src/components/states.tsx`).
- `neo_ui::ErrorState` (element) — Shared first-load failure state (`LoadErrorState` in `src/components/states.tsx`).
- `neo_ui::FEEDBACK_DEBOUNCE` (const) — Unified [`Duration`] equivalent of [`FEEDBACK_DEBOUNCE_MS`].
- `neo_ui::FEEDBACK_DEBOUNCE_MS` (const) — Unified duration (in milliseconds) that transient UI feedback banners and copy/saved confirmations remain visible before resetting.
- `neo_ui::Field` (element) — A control with its label and what is said about it.
- `neo_ui::FieldControl` (trait) — A control a field's label can name to a screen reader, as a label names the control in it on the web: neo-ui's [`crate::Input`], [`crate::Textarea`], [`crate::…
- `neo_ui::FieldSet` (element) — Fields under one heading.
- `neo_ui::InlineErrorAlert` (element) — Inline destructive alert shown above preserved rows when a refresh fails (`InlineErrorAlert` in `src/components/states.tsx`).
- `neo_ui::Input` (element) — A field for one line of text.
- `neo_ui::LoadErrorState` (type) — Type alias matching the exact Web component name in `src/components/states.tsx`. **[deprecated since 0.2.0: use `ErrorState`]**
- `neo_ui::Markdown` (element) — Markdown text, drawn in the look's body size and colours.
- `neo_ui::MarkdownState` (struct) — A Markdown text that grows as it is written, such as a reply that comes in a few words at a time.
- `neo_ui::Menu` (struct) — What a menu holds, from the top down, and how wide it is.
- `neo_ui::MenuItem` (struct) — One item of a [`Menu`]: a command with its label, something drawn of its own, or a submenu.
- `neo_ui::MotionDirection` (enum) — Travel axis for [`MotionStage`], matching `MotionStageProps["direction"]` in `src/lib/motion.tsx`.
- `neo_ui::MotionStage` (element) — Keyed stage container replicating `MotionStage` from `src/lib/motion.tsx`.
- `neo_ui::OverlayMotion` (struct) — A value from `0` (gone) to `1` (in), eased out (`ease_out_quint`) over a duration shortened for a part-way trip.
- `neo_ui::OverlayPhase` (enum) — Where an overlay is in its life.
- `neo_ui::PageTab` (struct) — One tab item inside [`PageTabs`].
- `neo_ui::PageTabs` (element) — Unified horizontal page tab bar replicating `src/components/page-tabs.tsx`.
- `neo_ui::PageTabsVariant` (enum) — Visual density tier of [`PageTabs`], matching `PageTabsVariant` in `src/components/page-tabs.tsx`.
- `neo_ui::PointMenu` (struct) — A [`Menu`] open at a point of the window that its owner chooses, rather than where the pointer was right-clicked or under an element's corner: at the text curs…
- `neo_ui::Popover` (element) — A panel that opens from its trigger: a button, a badge, anything that can show it is open.
- `neo_ui::PopoverPanel` (struct) — The panel of an open [`Popover`], handed to [`Popover::content`]: kept by what the panel holds to close it.
- `neo_ui::Progress` (element)
- `neo_ui::PromptAttachment` (struct) — Something that goes with a prompt besides its words: a file, a picture, or a long text that was pasted in. It is drawn as a chip above the text, with its name,…
- `neo_ui::PromptInput` (element) — The box a prompt to an AI is written in, at the foot of a conversation: the words, growing from one line to a few and then scrolling; what is attached, as chip…
- `neo_ui::PromptInputEvent` (enum) — What the person did in the box.
- `neo_ui::PromptInputState` (entity) — The state of a [`PromptInput`]: the words, what is attached, whether a reply is being written, and what the box takes. The app makes it once, keeps it, and hea…
- `neo_ui::Question` (struct) — What to ask, the lines under it and the answers, as [`Question::ask`] puts it up.
- `neo_ui::RAPID_KEY_CHANGE_WINDOW` (const) — Rapid key-change window (`RAPID_KEY_CHANGE_MS` in `src/lib/motion.tsx`): key switches closer together than 250ms do not restart from `opacity: 0`.
- `neo_ui::RevealOrigin` (enum) — Where the circle opens from.
- `neo_ui::SaveBar` (element) — Floating bottom bar for pages with unsaved drafts (`settings`, `instance-settings`, `instance` notes, `accounts` wardrobe). Place inside a `.relative()` contai…
- `neo_ui::ScrollWheelObserver` (element)
- `neo_ui::SearchField` (element) — Shared search box for toolbars, lists, and filter panels (`SearchField` in `src/components/search-field.tsx`).
- `neo_ui::Segmented` (element)
- `neo_ui::Select` (element) — One out of a list that drops down: the select of a form, a toolbar or a ribbon.
- `neo_ui::SelectOption` (struct) — One choice of a [`Select`]: the value it stands for and the name it is shown and read by.
- `neo_ui::SelectSize` (enum) — How tall a select or a combo box stands.
- `neo_ui::Selectable` (reexport) — What a popover or a menu needs of the thing that opens it: to show that it is open. [`Button`], [`ribbon::RibbonButton`], [`Choice`] and [`chrome::ChannelPill`…
- `neo_ui::SheetTab` (struct) — One sheet's tab: the owner's key for the sheet, its name and its colour.
- `neo_ui::SheetTabs` (element) — A workbook's sheet tabs; see the [module](self).
- `neo_ui::SidebarFold` (struct) — The fold of one sidebar, between its open width and its rail.
- `neo_ui::SidebarFoldSample` (struct) — How the sidebar is to be drawn on this frame.
- `neo_ui::Skeleton` (element) — One shape: a full-width line of text's height until it is sized.
- `neo_ui::SkeletonGroup` (element) — The part of a page that is loading, made of [`Skeleton`]s: a column unless styled otherwise, which a screen reader calls "Loading".
- `neo_ui::Slider` (element) — A slider of one value, from the least to the most.
- `neo_ui::SmoothColor` (struct) — Premultiplied sRGB wrapper implementing [`Interpolate`] so fading to/from transparent colors (`a == 0`) preserves target chromaticity without muddy flashes.
- `neo_ui::SmoothScroll` (struct) — Retained smooth vertical scroll controller wrapping GPUI's [`ScrollHandle`].
- `neo_ui::SmoothScrollExt` (trait) — Ergonomic extension trait adding `.smooth_y_scrollbar()` and `.smooth_y_scrollbar_with(&scroll)` to `Div` and `Stateful<Div>`, mirroring `.overflow_y_scrollbar…
- `neo_ui::SmoothScrollable` (element) — Drop-in smooth replacement for `gpui_kit::component::scroll::Scrollable`: preserves flex shrinking & outer bounds, tracks a [`SmoothScroll`], and overlays GPUI…
- `neo_ui::SmoothUniformListExt` (trait) — Ergonomic extension trait adding `.smooth_scroll(...)` and `.smooth_scrollbar(...)` to [`UniformList`].
- `neo_ui::SmoothUniformScroll` (struct) — Retained smooth vertical scroll controller wrapping GPUI's [`UniformListScrollHandle`].
- `neo_ui::SmoothWheel` (element) — Low-level element wrapper that drives smooth `ScrollDelta::Lines` and `Pages` interpolation and 1:1 `ScrollDelta::Pixels` touchpad scrolling on a [`ScrollHandl…
- `neo_ui::Spinner` (element) — A spinner, alone or before a label.
- `neo_ui::StateVariant` (enum) — Layout variant matching `StateVariant` in `src/components/states.tsx`.
- `neo_ui::Switch` (element)
- `neo_ui::TAB_STAGE_DISTANCE` (const) — Default travel distance for tab stages (`TAB_STAGE_MOTION.distance = 10`).
- `neo_ui::THEME_REVEAL` (const) — How long the circle takes to cover the window.
- `neo_ui::Tag` (element)
- `neo_ui::Textarea` (element) — A field for several lines of text.
- `neo_ui::ThemeReveal` (struct) — One window's reveal, running or not, and the backdrop settle after it.
- `neo_ui::ThumbnailAxis` (enum) — Which way the list runs: down a pane, or along a strip.
- `neo_ui::ThumbnailDelegate` (trait) — What a [`ThumbnailList`] asks of its owner.
- `neo_ui::ThumbnailEvent` (enum) — What the user asks of the owner of a [`ThumbnailList`].
- `neo_ui::ThumbnailList` (entity) — A list of thumbnails; see the [module](self).
- `neo_ui::Toast` (struct) — A toast, shown with [`Toast::show`].
- `neo_ui::ToastKind` (enum) — What a toast is about.
- `neo_ui::Tooltip` (entity) — A tooltip: a line of text, or something richer drawn by [`Tooltip::element`], and the keys that do the same.
- `neo_ui::ZoomControl` (element) — Zoom out, the slider, zoom in and the level, in a row.
- `neo_ui::field` (fn) — A field, to be given a label and a control.
- `neo_ui::field_grid` (fn) — Fields side by side in two columns, or one under another where there is not the room. A field that should take both columns says `.col_span_full()`.
- `neo_ui::field_set` (fn) — A set of fields, under what they are together.
- `neo_ui::fields` (fn) — Fields one under another, as far apart as fields are.
- `neo_ui::floating` (fn) — What floats over the page: a bar of what is not saved yet, a notice.
- `neo_ui::format_shortcut_chord` (fn) — Formats a shortcut display chord (e.g. `"Ctrl+K"`, `"Alt+←"`, `"Ctrl+Shift+M"`) for the current host platform (`⌘`/`⌥`/`⇧`/`⌃` on macOS).
- `neo_ui::format_shortcut_chord_for` (fn) — Pure testable platform formatter for shortcut chords.
- `neo_ui::fraction_to_zoom` (fn) — The zoom at `fraction` along the slider: the inverse of [`zoom_to_fraction`].
- `neo_ui::inset` (fn) — A box set into a form: a switch with what it does, a few fields that belong to it, a short note.
- `neo_ui::kbd` (fn) — A key cap saying `keys`: "Ctrl+K", "Esc", "↑".
- `neo_ui::keyboard_focus` (fn) — The focus a control keeps under its id, and whether it should wear the ring: it has the focus, and the keyboard is what moved it there (the web's `focus-visibl…
- `neo_ui::localize_backend_error` (fn) — Cleans internal backend prefixes (`[CODE]`, `IoError:`, etc.) and translates common raw OS / network / TLS / DNS / HTTP errors into natural localized text.
- `neo_ui::menu_picker` (fn) — A button saying what is `picked` out of a few, with the arrow that says there are others: the trigger of a menu that picks one, whose items are [checked](MenuI…
- `neo_ui::more_button` (fn) — The quiet "…" button at the end of a row or a toolbar that drops the rest of what can be done there: drop its menu with `.dropdown_menu_with_anchor(Anchor::Top…
- `neo_ui::observe_scroll_wheel` (fn) — Capture-phase wheel observer for ancestor surfaces (such as `InstanceHeader` collapse-on-scroll) that need to observe wheel deltas inside descendant `SmoothScr…
- `neo_ui::primary_shortcut` (fn) — Builds a cross-platform primary-modifier [`KeyBinding`] (`Cmd` on macOS, `Ctrl` on Windows/Linux) using `cx.platform_info().is_mac()`.
- `neo_ui::reveal_backdrop_alpha` (fn) — How opaque a surface over a native backdrop is: its own `target_alpha` at rest, fully opaque while the reveal runs (so the glass never shows through the old wi…
- `neo_ui::reveal_centre` (fn) — The centre of the circle for `origin`, kept inside the window. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**
- `neo_ui::reveal_clip_bounds` (fn) — The square the circle fills at `progress`. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**
- `neo_ui::reveal_should_run` (fn) — Whether changing from `was` to `next` plays the reveal: only under full motion, with somewhere to open from, and for a change of theme (light or dark, accent,…
- `neo_ui::select` (fn) — A select as tall as a field: for a form. **[deprecated since 0.2.0: use neo_ui::Select::new(id, options)]**
- `neo_ui::select_compact` (fn) — A select as tall as a ribbon's row of compact controls, such as Word's font and font size lists. **[deprecated since 0.2.0: use neo_ui::Select::new(id, options).size(SelectSize::Compact)]**
- `neo_ui::select_small` (fn) — A select as tall as the small controls: for a toolbar. **[deprecated since 0.2.0: use neo_ui::Select::new(id, options).size(SelectSize::Small)]**
- `neo_ui::separator` (fn) — A line across, between one part of a page and the next.
- `neo_ui::slider` (fn) — The kit's slider over a state of the caller's, taking the room [`Slider`] takes. **[deprecated since 0.2.0: use neo_ui::Slider::new(id, value)]**
- `neo_ui::theme_shades` (fn) — A theme's colours (Office's ten: two backgrounds, two texts and six accents) with five shades of each under them, as Office's colour menus make them: a very li…
- `neo_ui::tooltip` (fn) — What `.tooltip(...)` takes for a tooltip saying `text`.
- `neo_ui::track_open_row` (fn) — Keeps `open` naming the row whose menu, or popover, is open, as the one of the row `key` opens or closes.
- `neo_ui::transition_color` (fn) — Smoothly transitions an [`Hsla`] color in premultiplied sRGB space over `duration` with `ease_out_quint`, honoring `neo_look::motion(cx)` (`Motion::Reduced` an…
- `neo_ui::with_shortcut` (fn) — `label` with its shortcut after it, the way a tooltip shows it: "Save (Ctrl+S)", "保存（⌘S）". The chord is written as [`format_shortcut_chord`] takes it, and come…
- `neo_ui::with_shortcut_for` (fn) — [`with_shortcut`] for a given platform.
- `neo_ui::zoom_to_fraction` (fn) — Where a zoom of `percent` sits along a slider from `least` to `most` with `centre` in its middle: each half of the slider covers its side of the range evenly,…

### `neo_ui::chat`

A conversation with an AI, a message at a time: [`ChatMessage`] draws one, from the person ([`ChatRole::User`]), the AI ([`ChatRole::Assistant`]), the app ([`ChatRole::System`]) or a reply that failed ([`ChatRole::Error`]), with who said it ([`ChatAvatar`], a name, a time) and what can be done with it (copy, retry, edit, and the app's own [`ChatAction`]s, such as undoing what a reply changed).

- `neo_ui::chat::ApprovalCard` (element) — A question in the conversation before the AI does something that needs the person's say, such as sending part of a document to another service's tool: what wil…
- `neo_ui::chat::ApprovalChoice` (enum) — What the person chose on an [`ApprovalCard`].
- `neo_ui::chat::AttachmentContent` (enum) — Where an attachment's content is.
- `neo_ui::chat::AttachmentId` (struct) — Which attachment is which, from frame to frame and to the app: given once, when the attachment is made, and never given to another.
- `neo_ui::chat::AttachmentKind` (enum) — What an attachment holds, which decides its icon.
- `neo_ui::chat::AttachmentOrigin` (enum) — How an attachment came to be in the box.
- `neo_ui::chat::AttachmentStatus` (enum) — Where an attachment is on its way to the model, as the app says ([`PromptInputState::set_attachment_status`](super::PromptInputState::set_attachment_status)).
- `neo_ui::chat::ChatAction` (struct) — One of the app's own actions on a [`ChatMessage`](super::ChatMessage), such as "Undo this change" under a reply that edited a document: an icon and what it doe…
- `neo_ui::chat::LONG_PASTE_CHARS` (const) — How long a pasted text is, in characters, before it becomes an attachment, when the box is asked to make it one ([`PromptInputState::long_paste_as_attachment`]…
- `neo_ui::chat::PromptCommand` (struct) — A command the person took that [runs](PromptSuggestion::runs).
- `neo_ui::chat::PromptMention` (struct) — A mention in the words: who or what, and where.
- `neo_ui::chat::PromptSubmission` (struct) — What the person sent: the words, with what was attached.
- `neo_ui::chat::PromptSuggestion` (struct) — One thing a list of suggestions offers: a command, a person or a file.
- `neo_ui::chat::PromptTrigger` (struct) — A character that opens a list of suggestions as it is typed in a prompt box, given to the box with [`PromptInputState::trigger`].
- `neo_ui::chat::RefusalReason` (enum) — Why something the person offered was not attached.
- `neo_ui::chat::RefusedAttachment` (struct) — Something the person pasted, dropped or chose that was not attached, and why: the app tells them.
- `neo_ui::chat::SuggestionQuery` (struct) — What a list of suggestions asks the app to show, for a trigger that is [asynchronous](PromptTrigger::asynchronous): the app answers with [`PromptInputState::se…
- `neo_ui::chat::ToolCall` (element) — One thing an AI did with a tool while it answered, such as "Read section 2" or "Made 3 edits": its icon, those words and how it went, on one compact line that…
- `neo_ui::chat::ToolCallStatus` (enum) — How a [`ToolCall`] is going.

### `neo_ui::chrome`

The window's own chrome, the same in every app built on neo-ui: - [`Titlebar`]: the frameless title bar (drag region, channel pill, history buttons, the centred search pill, the light/dark reveal toggle and the window buttons), and the options a window that draws it opens with ([`window_options`], [`titlebar_options`]). - [`ChannelPill`] and the release channel's notice it opens, [`ChannelPopover`]. - The atmospheric [`HeroBanner`] and the [`EntityHeader`] that sit flush above [`crate::PageTabs`]. - [`Sparkline`]s, [`TaskRow`]s, [`SectionHeader`]s and the summary [`KpiStrip`] of figures.

- `neo_ui::chrome::Breadcrumb` (struct) — One segment of [`EntityHeader`]'s breadcrumb trail: where the page stands, or, given [`Self::on_click`], a button that leads back there.
- `neo_ui::chrome::CAPTIONS_WIDTH` (const) — Combined width of the three window buttons (`9.0rem`), used as the left `flex_basis` so the centered search pill stays optically balanced.
- `neo_ui::chrome::CAPTION_WIDTH` (const) — Width of each window button (`3.0rem`).
- `neo_ui::chrome::ChannelPill` (element) — Parameterized interactive capsule trigger for titlebar release-channel popovers (NCL `Beta` / `内测` and NSL `Canary`).
- `neo_ui::chrome::ChannelPopover` (element) — The notice a release channel's [`ChannelPill`] opens, in the title bar (NCL's `Beta` notice, NSL's `Canary` preview): a title, a description, one-click copy ro…
- `neo_ui::chrome::Contact` (struct) — One way to reach the people behind the app (a chat group, a social account), shown with a copy button on the About page and in the channel popover.
- `neo_ui::chrome::EntityHeader` (element) — Spatial entity header matching NCL's `InstanceHeader` aesthetic for Clusters, Nodes, and Instances, sitting flush above [`crate::PageTabs`].
- `neo_ui::chrome::EntityIcon` (enum) — Icon source rendered in [`EntityHeader`]'s `56x56` (`52x52` compact) rounded squircle tile.
- `neo_ui::chrome::HeroBanner` (element) — Atmospheric overview hero banner matching NCL's `OverviewHero` aesthetic: `radius_xl`, soft multi-stop diagonal tint derived from `theme.primary` and `theme.si…
- `neo_ui::chrome::Kpi` (struct) — One figure of a [`KpiStrip`]: what it is, its value, an optional line under it, its colour and an optional [`Sparkline`] of its trend. Its cell is called `neo-…
- `neo_ui::chrome::KpiStrip` (element) — A clean horizontal soft-surface summary strip of [`Kpi`]s with hairline internal dividers (label, bold value, optional subtext, and optional mini [`Sparkline`]…
- `neo_ui::chrome::SectionHeader` (element) — An open-editorial section header: the section's title in `HEADING`, an optional quiet subtitle under it, and ghost actions at the right, with no nested bordere…
- `neo_ui::chrome::Sparkline` (element) — A smooth GPU-rendered trend line: a translucent area fill under a crisp anti-aliased `1.5px` stroke, for a download's speed, a minute of CPU or memory, or a fi…
- `neo_ui::chrome::StatusIndicator` (struct) — Status dot shown beside [`EntityHeader`]'s title.
- `neo_ui::chrome::TITLEBAR_HEIGHT` (const) — The title bar's height (`2.625rem`).
- `neo_ui::chrome::TaskRow` (element) — A flat open-editorial (or boxed card) task row separated by [`separator`]: status icon, title, optional badges & subtitle/target, [`Progress`] bar, percentage…
- `neo_ui::chrome::TaskStatus` (enum) — Visual status for [`TaskRow`], mirroring NCL's task statuses without coupling `neo-ui` to any domain crate.
- `neo_ui::chrome::TaskStatusIcon` (element) — The icon that says how a task stands: a spinner while it runs (a screen reader hears it as progress), a clock while it waits, and a check, a cross, a pause or…
- `neo_ui::chrome::Titlebar` (element) — NCL's frameless window title bar (`2.625rem` tall): the app's icon and name, a channel pill, the sidebar fold and history buttons, the centred search pill, the…
- `neo_ui::chrome::TitlebarHistory` (struct) — Navigation history availability reflected in the titlebar's `<` and `>` buttons.
- `neo_ui::chrome::monogram_initials` (fn) — Extracts crisp 1-2 character uppercase monogram initials from a cluster, node, or instance name (handling ASCII, CJK, and whitespace safely without ever panick…
- `neo_ui::chrome::titlebar_options` (fn) — The system's title bar, as a window that draws its own wants it: none drawn, and on macOS the window buttons where the drawn bar keeps room for them. It has no…
- `neo_ui::chrome::window_options` (fn) — The options of a window that draws its own title bar ([`Titlebar`]): [`titlebar_options`], and the window moved by the app's bar rather than by the system, whi…

### `neo_ui::format`

Single-source numeric, byte-size, memory, download-count, and transfer-speed formatters shared by the apps built on neo-ui.

- `neo_ui::format::format_bytes` (fn) — Formats a byte count into a human-readable string (`"0 B"`, `"512 B"`, `"1 KB"`, `"4.2 MB"`, `"1.3 GB"`, `"2.5 TB"`).
- `neo_ui::format::format_downloads` (fn) — Formats download/install counts compactly (`"0"`, `"999"`, `"1.2K"`, `"15K"`, `"3.4M"`, `"1.2B"`).
- `neo_ui::format::format_memory_mb` (fn) — Formats memory in MiB (`< 1024` -> `"768 MB"`, `>= 1024` -> `"4 GB"`, `"1.5 GB"`, `"1.25 GB"` with up to 2 decimals and trailing zeros stripped).
- `neo_ui::format::format_memory_mb_prec` (fn) — Formats memory in MiB with a configurable maximum decimal precision (`0..=4`), trimming trailing zeros and dangling decimal points.
- `neo_ui::format::format_speed_bps` (fn) — Formats a transfer speed in bytes per second (`"0 B/s"`, `"512 B/s"`, `"128 KB/s"`, `"12.5 MB/s"`, `"1.2 GB/s"`).
- `neo_ui::format::format_thousands` (fn) — Formats an integer with ASCII thousands separators (`"0"`, `"999"`, `"1,000"`, `"1,234,567"`).

### `neo_ui::grid`

A spreadsheet's grid of cells, as Excel draws one: 1,048,576 rows by 16,384 columns if need be, painted by one element that asks only for the cells in view.

- `neo_ui::grid::AxisSizes` (struct) — How large each of `count` lines (rows or columns) is: all `default` except a few, in logical pixels at 100% zoom; 0 is a hidden line.
- `neo_ui::grid::BorderStroke` (struct) — One side's line: its style and colour, `None` for the paper's ink.
- `neo_ui::grid::BorderStyle` (enum) — Excel's line styles, from thin to double.
- `neo_ui::grid::CellAlign` (enum) — How a cell's text lines up across it, as Excel's horizontal alignments.
- `neo_ui::grid::CellBorders` (struct) — The lines along a cell's four sides. Where two cells share a side, the thicker line is drawn.
- `neo_ui::grid::CellCommit` (struct) — What the user typed into a cell, to keep.
- `neo_ui::grid::CellDecoration` (enum) — A button a cell carries, drawn at its right edge, its bottom on the cell's: a small square, as large as the zoom makes it and no larger than the cell. A click…
- `neo_ui::grid::CellEdit` (entity) — What is being typed into a cell, shared by a [`DataGrid`](super::DataGrid) and its [`FormulaBar`](super::FormulaBar): see the [module](self).
- `neo_ui::grid::CellEditEvent` (enum) — What happened to the editing, for whoever shows it.
- `neo_ui::grid::CellKind` (enum) — What kind of value a cell holds, which sets how it lines up when its look says [`CellAlign::General`]: text to the left, numbers to the right, logical values a…
- `neo_ui::grid::CellLook` (struct) — How a cell looks. Sizes are logical pixels at 100% zoom; `None` takes the grid's default font, size and the paper's ink.
- `neo_ui::grid::CellVAlign` (enum) — How a cell's text lines up down it.
- `neo_ui::grid::CellView` (struct) — What a cell shows: its text as displayed (the value in its number format), what kind of value it is, how it looks, and a button drawn on it, if any.
- `neo_ui::grid::CommitMove` (enum) — Where the active cell goes after a commit.
- `neo_ui::grid::DATA_EDGE_WALK` (const) — How far the default [`GridDelegate::data_edge`] walks before it stops.
- `neo_ui::grid::DataGrid` (entity) — A grid of cells; see the [module](self).
- `neo_ui::grid::Direction` (enum) — Which way a key moves.
- `neo_ui::grid::EditCaret` (struct) — Where the caret of the field a cell is edited in is, while it is: see [`CellEdit::caret`].
- `neo_ui::grid::EditMode` (enum) — What editing is doing, as Excel's status bar says it (Ready while nothing is being edited: [`CellEdit::mode`] is `None`).
- `neo_ui::grid::EditSurface` (enum) — Where the text is being typed.
- `neo_ui::grid::FormulaBar` (element) — The formula bar over a [`DataGrid`](super::DataGrid), sharing its [`CellEdit`]: one text field, here or over the cell, never both.
- `neo_ui::grid::FormulaReference` (struct) — A reference in a formula being typed, for colouring it and the range it points at: its bytes in the text, the range, and whether it is on this sheet.
- `neo_ui::grid::GridCell` (struct) — A cell: its row and its column, both counted from 0 (A1 is row 0, column 0).
- `neo_ui::grid::GridDelegate` (trait) — What a [`DataGrid`] asks of its owner. The sheet's shape (rows, columns, their sizes, merges, frozen panes) is pushed to the grid with its setters; the delegat…
- `neo_ui::grid::GridEvent` (enum) — What the user asks of the owner of a [`DataGrid`].
- `neo_ui::grid::GridHit` (enum) — What a point of the grid is over.
- `neo_ui::grid::GridPaper` (enum) — What the cells are drawn on.
- `neo_ui::grid::GridRange` (struct) — The cells from `start` to `end`, both included: `start` is the top left and `end` the bottom right, as [`GridRange::new`] puts them.
- `neo_ui::grid::GridSelection` (struct) — The selected ranges and the active cell, as Excel keeps them.
- `neo_ui::grid::GridViewState` (struct) — What a sheet's grid looked like, to come back to: the selection and the scroll. [`DataGrid::view_state`] and [`DataGrid::restore`], one per sheet.
- `neo_ui::grid::a1_cell` (fn) — A cell's A1 name: "B3".
- `neo_ui::grid::a1_column` (fn) — The letters of column `col`, counted from 0: A, B … Z, AA … XFD.
- `neo_ui::grid::a1_range` (fn) — A range's A1 name: "B2:D5", or the one cell's.
- `neo_ui::grid::walk_data_edge` (fn) — The default [`GridDelegate::data_edge`]: Excel's rule, walking [`GridDelegate::cell`] at most [`DATA_EDGE_WALK`] cells, and skipping straight over what lies ou…

### `neo_ui::grid::tsv`

The text a spreadsheet puts on the clipboard, as Excel writes and reads it: cells split by tabs, rows by line ends (CRLF, written after every row), and a cell that holds a tab, a line break or starts with a quote put between quotes, its quotes doubled.

- `neo_ui::grid::tsv::decode` (fn) — Clipboard text as rows of cells. Rows end with CRLF, LF or CR; one line end at the very end makes no empty row after it. A cell that starts with a quote is rea…
- `neo_ui::grid::tsv::encode` (fn) — The rows of cells as clipboard text: tabs between cells, CRLF after every row (the last too, as Excel writes it).

### `neo_ui::icon`

The icons neo-ui's controls take: an [`Icon`], made from an [`IconName`] of the Lucide set that the kit bundles (`Icon::new(IconName::Search)`, or the name alone where a control takes `impl Into<Icon>`).

- `neo_ui::icon::Icon` (reexport)
- `neo_ui::icon::IconName` (reexport)

### `neo_ui::input`

The text field of one line (`input.tsx`, and `input-group.tsx` when it has something before or after the text) and of several (`textarea.tsx`), with smooth `FAST` (`120ms ease_out_quint`) hover & focus border transitions.

- `neo_ui::input::InputEditorStyle` (reexport)
- `neo_ui::input::InputEvent` (reexport)
- `neo_ui::input::InputState` (reexport)
- `neo_ui::input::Position` (reexport)
- `neo_ui::input::TextareaState` (reexport)

### `neo_ui::menu`

Menus of commands: one dropped from a button ([`DropdownMenu`]), one opened with a right click ([`ContextMenuExt`]) and one at a point, such as a text caret ([`PointMenu`]), all filled with [`Menu`] and [`MenuItem`].

- `neo_ui::menu::Side` (reexport) — Which side of a row its check mark stands on: [`Menu::check_side`].

### `neo_ui::motion`

Shared motion primitives (`src/lib/motion.tsx`): - Premultiplied-alpha [`SmoothColor`] & [`transition_color`] so hover/active/selected transitions never flash dark grey or spin around the HSL hue wheel when fading from `transparent` (`Hsla { a: 0.0, .. }`) to a themed surface color. - [`MotionStage`]: directional view/tab entrance container (`fade` + `6..10px` horizontal or vertical travel over `BASE = 180ms ease_out_quint`, rapid key-change guard `< 250ms`, fade-only on `Motion::Reduced`, instant on `Motion::Off`, and strictly `0` idle frames once settled).

- `neo_ui::motion::Interpolate` (reexport)
- `neo_ui::motion::TransitionId` (reexport)

### `neo_ui::neo_chrome`

The 0.1 path of [`crate::chrome`], under the 0.1 names, for one release. Each renamed item says what took its place; the items that kept their names are re-exports, which warn nothing.

- `neo_ui::neo_chrome::ChannelPopoverProps` (struct) — Configuration for [`render_channel_popover`], covering both NCL's `Beta` notice popover and NSL's `Canary` preview popover. **[deprecated since 0.2.0: use the element `neo_ui::chrome::ChannelPopover::new(id, badge)`: `.accessibility_label(..).title(..).body(..)`]**
- `neo_ui::neo_chrome::NEO_TITLEBAR_CAPTIONS_WIDTH` (const) — Combined width of the three window buttons. **[deprecated since 0.2.0: use `neo_ui::chrome::CAPTIONS_WIDTH`]**
- `neo_ui::neo_chrome::NEO_TITLEBAR_CAPTION_WIDTH` (const) — Width of each window button. **[deprecated since 0.2.0: use `neo_ui::chrome::CAPTION_WIDTH`]**
- `neo_ui::neo_chrome::NEO_TITLEBAR_HEIGHT` (const) — The title bar's height. **[deprecated since 0.2.0: use `neo_ui::chrome::TITLEBAR_HEIGHT`]**
- `neo_ui::neo_chrome::NeoBreadcrumbItem` (type) — One segment in the entity header's breadcrumb trail. **[deprecated since 0.2.0: use `neo_ui::chrome::Breadcrumb::new(label)`, with `.on_click(..)` for one that leads back]**
- `neo_ui::neo_chrome::NeoChannelFooterBuilder` (type) — Optional custom footer builder rendered beneath a divider inside [`render_channel_popover`]. **[deprecated since 0.2.0: `ChannelPopover::footer` takes `impl Fn(&mut Window, &mut App) -> AnyElement`]**
- `neo_ui::neo_chrome::NeoChannelOpenChangeCallback` (type) — Callback invoked when a controlled channel popover opens or closes. **[deprecated since 0.2.0: `ChannelPopover::on_open_change` takes `impl Fn(&bool, &mut Window, &mut App)`]**
- `neo_ui::neo_chrome::NeoChromeCallback` (type) — Zero-argument UI callback shared across the chrome's controls. **[deprecated since 0.2.0: the chrome's setters take `impl Fn(&mut Window, &mut App)`]**
- `neo_ui::neo_chrome::NeoEntityHeader` (type) — Spatial entity header. **[deprecated since 0.2.0: use `neo_ui::chrome::EntityHeader`]**
- `neo_ui::neo_chrome::NeoEntityIcon` (type) — Icon source rendered in the entity header's tile. **[deprecated since 0.2.0: use `neo_ui::chrome::EntityIcon`]**
- `neo_ui::neo_chrome::NeoHeroBanner` (type) — Atmospheric overview hero banner. **[deprecated since 0.2.0: use `neo_ui::chrome::HeroBanner`]**
- `neo_ui::neo_chrome::NeoKpiItem` (struct) — One summary metric cell inside [`render_kpi_strip`]. **[deprecated since 0.2.0: use `neo_ui::chrome::Kpi::new(id, label, value)`, in a `KpiStrip`]**
- `neo_ui::neo_chrome::NeoStatusIndicator` (type) — Status dot shown beside the entity header's title. **[deprecated since 0.2.0: use `neo_ui::chrome::StatusIndicator`]**
- `neo_ui::neo_chrome::NeoTaskRowProps` (struct) — Properties for a flat open-editorial (or boxed card) task row rendered by [`render_neo_task_row`]. **[deprecated since 0.2.0: use the element `neo_ui::chrome::TaskRow::new(id, status, title)`, with a setter for each field]**
- `neo_ui::neo_chrome::NeoTaskStatus` (type) — Visual status for the task rows. **[deprecated since 0.2.0: use `neo_ui::chrome::TaskStatus`]**
- `neo_ui::neo_chrome::NeoTitlebarCallbacks` (struct) — Interactive callbacks wired into [`render_neo_titlebar`]. **[deprecated since 0.2.0: set the callbacks on the element: `Titlebar::on_back`, `on_toggle_dark(&RevealOrigin)`, `on_close`…]**
- `neo_ui::neo_chrome::NeoTitlebarHistory` (type) — Navigation history availability reflected in the titlebar's `<` and `>` buttons. **[deprecated since 0.2.0: use `neo_ui::chrome::TitlebarHistory`]**
- `neo_ui::neo_chrome::NeoTitlebarProps` (struct) — Visual state and slots rendered by [`render_neo_titlebar`]. **[deprecated since 0.2.0: use the element `neo_ui::chrome::Titlebar::new(app_name, icon)`, with a setter for each field]**
- `neo_ui::neo_chrome::SparklineProps` (struct) — Configuration for [`render_sparkline`]. **[deprecated since 0.2.0: use the element `neo_ui::chrome::Sparkline::new(id, samples, color)`]**
- `neo_ui::neo_chrome::build_neo_task_progress` (fn) — Builds a [`Progress`] bar styled for `status` and `progress`. **[deprecated since 0.2.0: use `TaskStatus::progress(status, id, value)`]**
- `neo_ui::neo_chrome::hover_progress` (fn) — Samples a hover progress factor (`0.0..=1.0`) keyed to `id`. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**
- `neo_ui::neo_chrome::keeps_the_press` (fn) — Occludes native window drag hit-testing and keeps a left press from reaching the title bar under `holder`. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**
- `neo_ui::neo_chrome::normalize_sparkline_samples` (fn) — Normalizes `samples` into `[0.0, 1.0]`, as a sparkline draws them. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**
- `neo_ui::neo_chrome::render_channel_popover` (fn) — Renders the channel popover the props describe. **[deprecated since 0.2.0: use the element `neo_ui::chrome::ChannelPopover::new(id, badge)`: `.accessibility_label(..).title(..).body(..)`]**
- `neo_ui::neo_chrome::render_kpi_strip` (fn) — Renders a summary strip of the items. **[deprecated since 0.2.0: use the element `neo_ui::chrome::KpiStrip::new(items)`, of `Kpi`s]**
- `neo_ui::neo_chrome::render_neo_entity_header` (fn) — Renders an entity header. **[deprecated since 0.2.0: `EntityHeader` is an element: give it to `child` as it is]**
- `neo_ui::neo_chrome::render_neo_hero_banner` (fn) — Renders a hero banner. **[deprecated since 0.2.0: `HeroBanner` is an element: give it to `child` as it is]**
- `neo_ui::neo_chrome::render_neo_task_row` (fn) — Renders the task row the props describe. **[deprecated since 0.2.0: use the element `neo_ui::chrome::TaskRow::new(id, status, title)`]**
- `neo_ui::neo_chrome::render_neo_task_status_icon` (fn) — Renders the task status icon for `status`. **[deprecated since 0.2.0: use the element `neo_ui::chrome::TaskStatusIcon::new(id, status)`]**
- `neo_ui::neo_chrome::render_neo_titlebar` (fn) — Renders the title bar the props and callbacks describe. **[deprecated since 0.2.0: use the element `neo_ui::chrome::Titlebar::new(app_name, icon)`: `.history(..).on_back(..).on_close(..)`]**
- `neo_ui::neo_chrome::render_open_section_header` (fn) — Renders an open-editorial section header. **[deprecated since 0.2.0: use the element `neo_ui::chrome::SectionHeader::new(title).subtitle(..).action(..)`]**
- `neo_ui::neo_chrome::render_sparkline` (fn) — Renders a sparkline. **[deprecated since 0.2.0: use the element `neo_ui::chrome::Sparkline::new(id, samples, color)`]**
- `neo_ui::neo_chrome::sparkline_points` (fn) — Projects normalized sparkline values into points inside `bounds`. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**
- `neo_ui::neo_chrome::track_hover` (fn) — Connects hover state updates on `element` to the entity returned by [`hover_progress`]. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**

### `neo_ui::neo_chrome::hero`

The 0.1 path of the hero banner and the entity header.

- `neo_ui::neo_chrome::hero::COMPACT_ENTITY_ICON_PX` (const) — Pixel size of the icon tile in the entity header's compact mode. **[deprecated since 0.2.0: neo-ui's own: it leaves the API in 0.3]**

### `neo_ui::neo_chrome::titlebar`

The 0.1 path of the title bar.

- `neo_ui::neo_chrome::titlebar::NeoToggleDarkCallback` (type) — Theme-mode toggle callback receiving optional pointer click coordinates. **[deprecated since 0.2.0: `Titlebar::on_toggle_dark` takes `impl Fn(&RevealOrigin, &mut Window, &mut App)`]**

### `neo_ui::neo_settings`

The 0.1 path of [`crate::settings`], under the 0.1 names, for one release. Each renamed item says what took its place; the items that kept their names are re-exports, which warn nothing.

- `neo_ui::neo_settings::NEO_SETTINGS_SIDEBAR_WIDTH` (const) — Default width of the expanded Settings navigation sidebar. **[deprecated since 0.2.0: use `neo_ui::settings::SIDEBAR_WIDTH`]**
- `neo_ui::neo_settings::NEO_SETTINGS_WIDE_REMS` (const) — Minimum measured content width (in rems) where setting labels and controls share a horizontal row. **[deprecated since 0.2.0: use `neo_ui::settings::WIDE_REMS`]**
- `neo_ui::neo_settings::NEO_THEME_CUSTOM_ID` (const) — Canonical id of the "Custom" theme card. **[deprecated since 0.2.0: use `neo_look::THEME_PRESET_CUSTOM`]**
- `neo_ui::neo_settings::NeoAboutActionCallback` (type) — Zero-argument UI action callback for About action buttons. **[deprecated since 0.2.0: `About`'s setters take `impl Fn(&mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoAboutActions` (struct) — Optional interactive slots and button callbacks for [`render_neo_about`]. **[deprecated since 0.2.0: set the slots and callbacks on the element: `About::updates_slot`, `on_open_logs`, `on_copied(&Copied)`…]**
- `neo_ui::neo_settings::NeoAboutChannelStyle` (type) — Visual tone for the optional release channel pill. **[deprecated since 0.2.0: use `neo_ui::settings::ChannelStyle`]**
- `neo_ui::neo_settings::NeoAboutCopyObserver` (type) — Optional observer called whenever a copy button copies `(key, payload)`. **[deprecated since 0.2.0: use `About::on_copied(|copied: &Copied, window, cx| ..)`]**
- `neo_ui::neo_settings::NeoAboutIcon` (type) — App icon source rendered inside the `48x48` Hero squircle. **[deprecated since 0.2.0: use `neo_ui::settings::AboutIcon`]**
- `neo_ui::neo_settings::NeoAboutLink` (struct) — A link button in the legal section, with a `&'static str` id. **[deprecated since 0.2.0: use `neo_ui::settings::AboutLink::new(id, label, url)`]**
- `neo_ui::neo_settings::NeoAboutProduct` (struct) — Product identity and host metadata rendered by [`render_neo_about`]. **[deprecated since 0.2.0: use the element `neo_ui::settings::About::new(icon, name, version)`, with a setter for each field]**
- `neo_ui::neo_settings::NeoAboutSectionWrapper` (type) — Optional wrapper for named About sections (`"feedback"`, `"computer"`, `"legal"`). **[deprecated since 0.2.0: `About::wrap_section` takes `impl Fn(&'static str, Div, &App) -> Div`]**
- `neo_ui::neo_settings::NeoAccentSelectCallback` (type) — Callback for selecting [`Accent`] with optional circular-reveal click origin. **[deprecated since 0.2.0: `Appearance::on_select_accent` takes `impl Fn(&Picked<Accent>, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoAppearanceActionCallback` (type) — Callback for an action button inside Appearance (e.g. Import Theme). **[deprecated since 0.2.0: `Appearance`'s setters take `impl Fn(&mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoAppearanceCallbacks` (struct) — Ergonomic callback bundle for [`render_neo_appearance`]. **[deprecated since 0.2.0: set the callbacks on the element: `Appearance::on_select_theme(&Picked<SharedString>)`, `on_select_mode(&Picked<Mode>)`…]**
- `neo_ui::neo_settings::NeoAppearanceGroupWrapper` (type) — Optional wrapper for named Appearance groups (`"themes"`, `"mode"`, `"accent"`, `"tone"`, `"backdrop"`, `"scale"`, `"language"`, `"motion"`). **[deprecated since 0.2.0: `Appearance::wrap_section` takes `impl Fn(&'static str, Div, &App) -> Div`]**
- `neo_ui::neo_settings::NeoAppearanceState` (struct) — Current Appearance state and optional extension slots rendered by [`render_neo_appearance`]. **[deprecated since 0.2.0: use the element `neo_ui::settings::Appearance::new(look)`, with a setter for each field]**
- `neo_ui::neo_settings::NeoBackdropKindCallback` (type) — Callback for selecting [`BackdropKind`]. **[deprecated since 0.2.0: `Appearance::on_select_backdrop_kind` takes `impl Fn(&BackdropKind, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoClickCallback` (type) — Zero-argument UI action callback for Settings chrome buttons. **[deprecated since 0.2.0: the settings elements' setters take `impl Fn(&mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoContact` (struct) — One way to reach the people behind the app, with a `&'static str` id. **[deprecated since 0.2.0: use `neo_ui::settings::Contact::new(id, label, value).copy_tip(..)`]**
- `neo_ui::neo_settings::NeoLocaleSelectCallback` (type) — Callback for selecting a canonical locale tag (`"zh-CN"` / `"en"`). **[deprecated since 0.2.0: `Appearance::on_select_locale` takes `impl Fn(&SharedString, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoModeSelectCallback` (type) — Callback for selecting [`Mode`] with optional circular-reveal click origin. **[deprecated since 0.2.0: `Appearance::on_select_mode` takes `impl Fn(&Picked<Mode>, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoMotionSelectCallback` (type) — Callback for selecting [`Motion`]. **[deprecated since 0.2.0: `Appearance::on_select_motion` takes `impl Fn(&Motion, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoNavSelectCallback` (type) — Selection callback invoked when a Settings sidebar navigation item is clicked. **[deprecated since 0.2.0: `Sidebar::on_select` takes `impl Fn(&SharedString, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoScaleSelectCallback` (type) — Callback for selecting [`Scale`]. **[deprecated since 0.2.0: `Appearance::on_select_scale` takes `impl Fn(&Scale, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoSettingsHeader` (struct) — Configuration for [`render_settings_header`]. **[deprecated since 0.2.0: use the element `neo_ui::settings::Header::new(title)`, with a setter for each field]**
- `neo_ui::neo_settings::NeoSettingsNavItem` (struct) — One navigation entry rendered in [`render_settings_sidebar`]. **[deprecated since 0.2.0: use `neo_ui::settings::NavItem::new(id, icon, label).active(..).dirty(..)`]**
- `neo_ui::neo_settings::NeoSettingsSidebar` (struct) — Configuration for [`render_settings_sidebar`]. **[deprecated since 0.2.0: use the element `neo_ui::settings::Sidebar::new(&scroll)`: `.back(label, on_back).items(..).on_select(..)`]**
- `neo_ui::neo_settings::NeoThemePreset` (type) — One theme card of the installed catalog. **[deprecated since 0.2.0: use `neo_look::ThemePreset`]**
- `neo_ui::neo_settings::NeoThemeSelectCallback` (type) — Callback for selecting a theme preset by id with optional circular-reveal click origin. **[deprecated since 0.2.0: `Appearance::on_select_theme` takes `impl Fn(&Picked<SharedString>, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoToggleCallback` (type) — Callback for toggling Follow System Theme. **[deprecated since 0.2.0: `Appearance::on_toggle_follow_system` takes `impl Fn(&bool, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::NeoToneSelectCallback` (type) — Callback for selecting [`Tone`] with optional circular-reveal click origin. **[deprecated since 0.2.0: `Appearance::on_select_tone` takes `impl Fn(&Picked<Tone>, &mut Window, &mut App)`]**
- `neo_ui::neo_settings::active_neo_theme_preset_id` (fn) — Resolves which preset id of the installed catalog matches `look`. **[deprecated since 0.2.0: use `neo_look::active_theme_preset_id`]**
- `neo_ui::neo_settings::click_reveal_origin` (fn) — The point a click opens the theme reveal from; `None` for a key. **[deprecated since 0.2.0: use `RevealOrigin::from_click(click)`]**
- `neo_ui::neo_settings::fallback_os_summary` (fn) — A short description of this computer's system. **[deprecated since 0.2.0: use `neo_ui::settings::os_summary`]**
- `neo_ui::neo_settings::find_neo_theme_preset` (fn) — Finds a canonical theme preset by `id`. **[deprecated since 0.2.0: use `neo_look::find_theme_preset(id).copied()`]**
- `neo_ui::neo_settings::neo_available_backdrop_kinds` (fn) — Returns the ordered backdrop kinds available for the host OS and product. **[deprecated since 0.2.0: use `neo_ui::settings::backdrop_kinds`]**
- `neo_ui::neo_settings::neo_chrome_row` (fn) — Shared chrome navigation row. **[deprecated since 0.2.0: use `neo_ui::settings::nav_row`]**
- `neo_ui::neo_settings::neo_chrome_row_state` (fn) — [`nav_row`], also saying whether the pointer is over it and how far its hover has eased in. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**
- `neo_ui::neo_settings::neo_setting_named` (fn) — Setting title and optional explanatory line underneath. **[deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..)`]**
- `neo_ui::neo_settings::neo_setting_row` (fn) — Responsive one-line setting row: label on the left aligned with the control on the right when `wide` is `true`, stacked vertically on narrow layouts. **[deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..).control(..).wide(wide)`]**
- `neo_ui::neo_settings::neo_setting_stacked` (fn) — Setting whose choices always stack cleanly underneath its title. **[deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..).control(..).stacked()`]**
- `neo_ui::neo_settings::neo_theme_grid_columns` (fn) — Responsive theme card grid column count for a measured content width. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**
- `neo_ui::neo_settings::neo_theme_preset_label` (fn) — Localized display label for a theme preset. **[deprecated since 0.2.0: use `neo_ui::settings::theme_label`]**
- `neo_ui::neo_settings::neo_theme_presets` (fn) — Every theme card of the installed catalog in display order, ending with `"custom"`. **[deprecated since 0.2.0: use `neo_look::theme_presets().to_vec()`]**
- `neo_ui::neo_settings::neo_theme_presets_slice` (fn) — Zero-allocation slice view of the installed theme catalog. **[deprecated since 0.2.0: use `neo_look::theme_presets`]**
- `neo_ui::neo_settings::pointer_reveal_origin` (fn) — The point the pointer opens the theme reveal from; `None` after a key. **[deprecated since 0.2.0: use `RevealOrigin::from_pointer(window)`]**
- `neo_ui::neo_settings::render_neo_about` (fn) — Renders the About page the product and actions describe. **[deprecated since 0.2.0: use the element `neo_ui::settings::About::new(icon, name, version)`: `.website_url(..).on_copied(..)`]**
- `neo_ui::neo_settings::render_neo_appearance` (fn) — Renders the shared Neo Settings Appearance page. **[deprecated since 0.2.0: use the element `neo_ui::settings::Appearance::new(look)`: `.follow_system(..).on_select_theme(..)`]**
- `neo_ui::neo_settings::render_settings_header` (fn) — Renders NCL's sticky Settings page header bar. **[deprecated since 0.2.0: use the element `neo_ui::settings::Header::new(title)`: `.on_reload(..).on_restore_defaults(..)`]**
- `neo_ui::neo_settings::render_settings_sidebar` (fn) — Renders NCL's Settings left sidebar. **[deprecated since 0.2.0: use the element `neo_ui::settings::Sidebar::new(&scroll)`: `.back(label, on_back).items(..).on_select(..)`]**
- `neo_ui::neo_settings::render_theme_sketch_preview` (fn) — Draws the miniature window preview of `look`. **[deprecated since 0.2.0: use the element `neo_ui::settings::ThemeSketch::new(&look)`]**
- `neo_ui::neo_settings::settings_search_placeholder` (fn) — Localized placeholder text for the optional sidebar search input. **[deprecated since 0.2.0: use `neo_ui::settings::search_placeholder`]**
- `neo_ui::neo_settings::website_host` (fn) — What the About page's website button says when the app names nothing else: the site `url` opens, without scheme, `www.` or path. **[deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3]**

### `neo_ui::prelude`

What a view built with neo-ui uses everywhere, in one import:

- `neo_ui::prelude::ActiveTheme` (reexport)
- `neo_ui::prelude::FluentBuilder` (reexport)
- `neo_ui::prelude::StyledExt` (reexport)
- `neo_ui::prelude::h_flex` (reexport)
- `neo_ui::prelude::v_flex` (reexport)

### `neo_ui::ribbon`

A ribbon, the band of commands a word processor has across its top, as Word has it: a row of tabs, and under it the selected tab's commands in named groups.

- `neo_ui::ribbon::Backstage` (element) — The page a ribbon's application tab opens; see the module's description.
- `neo_ui::ribbon::BackstageItem` (struct) — One entry in a backstage's column: a page it shows, or a command it runs at once.
- `neo_ui::ribbon::Ribbon` (element) — A ribbon: tabs over the selected tab's groups of commands.
- `neo_ui::ribbon::RibbonButton` (element) — A large ribbon button: its icon over its label, the height of the group's body. Give it [`RibbonButton::caret`] when it opens a menu (`.dropdown_menu(...)`) or…
- `neo_ui::ribbon::RibbonGallery` (element) — A row of choices with the current one marked, and "more" to see them all.
- `neo_ui::ribbon::RibbonGalleryItem` (struct) — One choice of a [`RibbonGallery`].
- `neo_ui::ribbon::RibbonGroup` (struct) — One group of a ribbon tab: the commands it shows, in a row, and its name under them. When the ribbon is too narrow, the group folds into a large button named a…
- `neo_ui::ribbon::RibbonSplitButton` (element) — A split button, as Word's paste and font colour are: the body runs the command, the arrow beside or under it opens its choices. Small, it is an icon and an arr…
- `neo_ui::ribbon::RibbonTab` (struct) — One tab of a [`Ribbon`].
- `neo_ui::ribbon::ribbon_row` (fn) — One row of small controls, the height of a `compact` button.
- `neo_ui::ribbon::ribbon_rows` (fn) — Small controls stacked in the rows of a group's body, each child one row, as Word stacks cut, copy and the format painter. Three rows fill the body; two, such…

### `neo_ui::settings`

The settings pages every app built on neo-ui shares, built on top of `neo-i18n` and `neo-look`: the settings [`Sidebar`] and [`Header`], the open-editorial [`About`] page, and the complete [`Appearance`] page (theme preview cards, Light/Dark/Black mode, Follow System, Accent swatches, Surface Tone pills, the OS-gated window background with its tone-blend caption, Scale, Language and Motion), with the setting rows ([`SettingRow`]) they are made of.

- `neo_ui::settings::About` (element) — The About page: the app's icon, name, version and website, the ways to reach the people behind it, this computer, and the legal notices.
- `neo_ui::settings::AboutIcon` (enum) — App icon source rendered inside the `48x48` Hero squircle.
- `neo_ui::settings::AboutLink` (struct) — A link button in the legal section (a license, terms of use…).
- `neo_ui::settings::Appearance` (element) — The Appearance page of `look`: theme cards, mode and following the system, accent, tone, the window's backdrop, size, language and motion. The page shows the l…
- `neo_ui::settings::ChannelStyle` (enum) — Visual tone for the optional release channel pill (`Beta` / `Canary`).
- `neo_ui::settings::Header` (element) — NCL's sticky settings page header: the page's title in bold, aligned to the `48rem` content column, and optional `重新读取配置` / `恢复默认设置` ghost buttons at the right.
- `neo_ui::settings::NavItem` (struct) — One section of the settings, as a row of [`Sidebar`]: its id, icon and name, whether it is the one shown and whether it has unsaved changes.
- `neo_ui::settings::Picked` (struct) — A choice on the Appearance page, and where the theme reveal opens from for it: the card or choice clicked, or the corner for a key.
- `neo_ui::settings::SIDEBAR_WIDTH` (const) — Default width of the expanded Settings navigation sidebar (`16rem`), matching NCL's `SIDEBAR`.
- `neo_ui::settings::SettingRow` (element) — One setting: its name, an optional line under it ([`Self::note`]) and the control that sets it ([`Self::control`]). On a wide page ([`Self::wide`]) the name st…
- `neo_ui::settings::Sidebar` (element) — NCL's settings sidebar: - Top `← <back label>` row ([`Self::back`]) with **no horizontal divider line underneath** - Optional cleanable search `Input` ([`Self:…
- `neo_ui::settings::ThemeSketch` (element) — The miniature window a theme card shows of a look, drawn from [`neo_look::sketch`] (NCL's `theme_cards::picture`): a sidebar, a title, lines of text and an acc…
- `neo_ui::settings::WIDE_REMS` (const) — Minimum measured content width (in rems) where the backdrop's two sliders share a row, matching NCL's `appearance::ONE_LINE_FROM`. Each setting of choices puts…
- `neo_ui::settings::backdrop_kinds` (fn) — The backdrop kinds a window can wear, in order: plain colour; Mica where the system has it (`mica_supported`), and Mica Alt and Acrylic too where it is Windows…
- `neo_ui::settings::nav_row` (fn) — A row of the sidebar's kind, for an app's own sidebar: a smooth `120ms ease_out_quint` hover fill and text transition (0 idle frames at rest), and the accent t…
- `neo_ui::settings::os_summary` (fn) — A short description of this computer's system (`"Windows, x86_64"`), what the About page shows until the app gives a fuller one.
- `neo_ui::settings::search_placeholder` (fn) — Localized placeholder text (`common.settings.search_placeholder`) for the optional sidebar search input.
- `neo_ui::settings::theme_label` (fn) — What a theme card is called: the installed catalog's own name for it when it brought one, otherwise its `i18n_key` in the shared dictionary.

### `neo_ui::split`

A view split into panes that the user resizes: side by side ([`SplitAxis::Horizontal`]) or one over another ([`SplitAxis::Vertical`]), with a divider between each two.

- `neo_ui::split::PaneResize` (enum) — What a pane does when the split grows or shrinks, as when its window is resized.
- `neo_ui::split::Split` (element) — A view split into panes, side by side or one over another, with a divider between each two that the pointer drags and the keyboard moves; see the [module](supe…
- `neo_ui::split::SplitAxis` (enum) — Which way a split lays its panes out.
- `neo_ui::split::SplitEvent` (enum) — What the user did to a split, for the app to keep.
- `neo_ui::split::SplitPane` (struct) — One pane of a split: how large it starts, how small and how large it may be, whether it can be collapsed, and what it does when the split is resized. A pane wi…
- `neo_ui::split::SplitState` (entity) — What a [`Split`](super::Split) keeps from frame to frame: its panes and their sizes. Made once with `cx.new(..)` and kept by the view; the app reads the sizes…

## `neo_look` (neo-look)

neo-ui's look, on top of the kit's light and dark themes: the colours, the size of a rem, the radii, the typeface and how much moves.

### `neo_look`

- `neo_look::ATTACHMENT_CHIP` (const) — The box a prompt to an AI is written in: how many lines its text grows to before it scrolls inside, and how wide the chip of a file attached to it gets.
- `neo_look::Accent` (enum) — The colour of what is pressed and what is chosen.
- `neo_look::BACKDROP_BLUR_DEFAULT` (const)
- `neo_look::BACKDROP_BLUR_MAX` (const)
- `neo_look::BACKDROP_BLUR_MIN` (const)
- `neo_look::BACKDROP_STRENGTH_DEFAULT` (const)
- `neo_look::BACKDROP_STRENGTH_MAX` (const)
- `neo_look::BACKDROP_STRENGTH_MIN` (const)
- `neo_look::BACKSTAGE_NAV` (const) — A backstage, the page a ribbon's application tab opens: how wide its column of commands is, and how large the name over the page it shows.
- `neo_look::BASE` (const) — The web interface's four speeds (`--motion-fast`, `--motion-base`, `--motion-slow`, `--motion-slower`): a colour under the pointer; something small that moves;…
- `neo_look::BODY` (const) — The type size controls and labels are written in (`--text-sm`).
- `neo_look::BackdropKind` (enum) — What shows behind the window's chrome (title bar and sidebar).
- `neo_look::CAPTION` (const) — The small type size (the web interface's `--text-xs`): second lines and counts.
- `neo_look::CHECKER` (const) — One square of the chequered ground an opacity is shown over.
- `neo_look::CJK_FALLBACKS` (const) — The fonts that Chinese text falls back on, in order, where the font a text is set in has no glyph for a character: so that Han characters take their Simplified…
- `neo_look::COLOUR_PICKER_MIN` (const) — How narrow a colour picker gets: its plane, strips, swatches and fields keep their shape at this width however little room the row it sits in gives it.
- `neo_look::CONTROL` (const) — How tall a control is (a button, a field, one choice of several), in the web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`.
- `neo_look::CONTROL_2XS` (const) — A control a little shorter than `h-7`, for rows stacked three high, as a ribbon group stacks its small buttons.
- `neo_look::CONTROL_LG` (const) — How tall a control is (a button, a field, one choice of several), in the web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`.
- `neo_look::CONTROL_SM` (const) — How tall a control is (a button, a field, one choice of several), in the web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`.
- `neo_look::CONTROL_XS` (const) — How tall a control is (a button, a field, one choice of several), in the web interface's four sizes: `h-7`, `h-8`, `h-9` and `h-10`.
- `neo_look::CoverAccent` (struct) — Resolved instance-scoped cover accent colours (`src/features/instances/cover-accent.ts`).
- `neo_look::DEFAULT_THEME_PRESETS` (const) — The framework's default catalog in display order: `Neo Dawn`, `Neo Night`, `Graphite`, `Parchment`, `Night Flight`, then the `"custom"` card (always last).
- `neo_look::Density` (enum) — How close the rows of a list are.
- `neo_look::FAST` (const) — The web interface's four speeds (`--motion-fast`, `--motion-base`, `--motion-slow`, `--motion-slower`): a colour under the pointer; something small that moves;…
- `neo_look::FIELD_ICON` (const) — How big the icon at the start of a field is, a search field's magnifier above all, so that every search box shows the same one.
- `neo_look::FOCUS_EDGE` (const) — How thick the edge of a field (a text field, a search field, a select) is while it has the focus: its border turns the accent and grows inward to this, so that…
- `neo_look::FOCUS_GAP` (const) — How far the focus line round a control without a border of its own stands off its edge: what the control sits on shows between the two, so that the line is tol…
- `neo_look::FORMULA_BAR_LINES` (const) — How wide a formula bar's name box is, and how tall its formula field grows to when the bar is expanded, in lines.
- `neo_look::GRID_BUTTON` (const) — How large the button a spreadsheet's cell may carry is at 100% (Excel's filter button on a header row): the grid scales it with its zoom.
- `neo_look::GRID_HEADER` (const) — How tall a spreadsheet's column headers are at 100%, as Excel's: the grid scales them with its zoom.
- `neo_look::HEADING` (const) — The type size of a heading over a group of fields or a section (`--text-base`); `neo_ui::chrome::SectionHeader` writes its title in it.
- `neo_look::Hex` (struct) — A colour as its user picked or wrote it: `#rrggbb`.
- `neo_look::LIST_MENU_MAX` (const) — How tall a list that drops down from a select or a combo box grows before it scrolls: about ten rows.
- `neo_look::Look` (struct) — The whole look, as chosen.
- `neo_look::Mode` (enum) — Light, dark, or the dark that is black itself (for OLED screens).
- `neo_look::Motion` (enum) — How much moves. `Full` still gives way to the system's own setting.
- `neo_look::NAME_BOX` (const) — How wide a formula bar's name box is, and how tall its formula field grows to when the bar is expanded, in lines.
- `neo_look::NEOTHEME_FILE_EXTENSION` (const) — File extension for portable theme files.
- `neo_look::NEOTHEME_FORMAT_ID` (const) — Wire `format` discriminator inside `.neotheme.json`. The value is the one the first theme files were written with; it stays as it is so that those files, and t…
- `neo_look::NEOTHEME_FORMAT_VERSION` (const) — Wire schema version supported for `.neotheme.json`.
- `neo_look::NeoThemeDocument` (struct) — Parsed portable `*.neotheme.json` document.
- `neo_look::OnPicture` (struct) — The colours of what is drawn on top of a picture: the same in either mode, since the picture is what they have to be read against.
- `neo_look::PAGE_TITLE` (const) — A backstage, the page a ribbon's application tab opens: how wide its column of commands is, and how large the name over the page it shows.
- `neo_look::PROMPT_LINES` (const) — The box a prompt to an AI is written in: how many lines its text grows to before it scrolls inside, and how wide the chip of a file attached to it gets.
- `neo_look::PROMPT_SUGGESTIONS` (const) — The list of suggestions a prompt box opens under `/` or `@`: how many rows it shows before it scrolls, and how wide it is at most.
- `neo_look::PROMPT_SUGGESTIONS_WIDTH` (const) — The list of suggestions a prompt box opens under `/` or `@`: how many rows it shows before it scrolls, and how wide it is at most.
- `neo_look::RIBBON_ARROW` (const) — How wide an arrow beside a button is (a split button's, a gallery's "more"), and how large the launcher at the end of a group's name is.
- `neo_look::RIBBON_BODY` (const) — A ribbon, the band of commands across the top of a document window: its row of tabs; one row of a group's small controls (a `2xs` control's height); a group's…
- `neo_look::RIBBON_ICON` (const) — A large ribbon button's icon, and how narrow such a button gets.
- `neo_look::RIBBON_LABEL` (const) — A ribbon, the band of commands across the top of a document window: its row of tabs; one row of a group's small controls (a `2xs` control's height); a group's…
- `neo_look::RIBBON_LARGE_MIN` (const) — A large ribbon button's icon, and how narrow such a button gets.
- `neo_look::RIBBON_LAUNCHER` (const) — How wide an arrow beside a button is (a split button's, a gallery's "more"), and how large the launcher at the end of a group's name is.
- `neo_look::RIBBON_ROW` (const) — A ribbon, the band of commands across the top of a document window: its row of tabs; one row of a group's small controls (a `2xs` control's height); a group's…
- `neo_look::RIBBON_TAB` (const) — A ribbon, the band of commands across the top of a document window: its row of tabs; one row of a group's small controls (a `2xs` control's height); a group's…
- `neo_look::RIBBON_TILE` (const) — How wide one choice of a ribbon gallery is.
- `neo_look::Roundness` (enum) — How round corners are.
- `neo_look::SHEET_TAB` (const) — How tall the row of a workbook's sheet tabs is, at the foot of its window, and how narrow a tab gets.
- `neo_look::SHEET_TAB_MIN` (const) — How tall the row of a workbook's sheet tabs is, at the foot of its window, and how narrow a tab gets.
- `neo_look::SLOW` (const) — The web interface's four speeds (`--motion-fast`, `--motion-base`, `--motion-slow`, `--motion-slower`): a colour under the pointer; something small that moves;…
- `neo_look::SLOWER` (const) — The web interface's four speeds (`--motion-fast`, `--motion-base`, `--motion-slow`, `--motion-slower`): a colour under the pointer; something small that moves;…
- `neo_look::SPLIT_BAR` (const) — A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer,…
- `neo_look::SPLIT_GRIP` (const) — A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer,…
- `neo_look::SPLIT_PANE_MIN` (const) — A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer,…
- `neo_look::SPLIT_STEP` (const) — A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer,…
- `neo_look::SPLIT_STEP_LARGE` (const) — A split view's divider: how wide the band is that the pointer takes it by (its line is a hairline at the middle), how thick the bar it shows under the pointer,…
- `neo_look::SWATCH` (const) — One swatch of a palette of colours, as Word's and Excel's colour menus draw theirs, and the space between two of them.
- `neo_look::SWATCH_GAP` (const) — One swatch of a palette of colours, as Word's and Excel's colour menus draw theirs, and the space between two of them.
- `neo_look::Scale` (enum) — How large the whole interface is: everything in it is measured in rems, and this is the size of one. (The stored names are older than what the settings call th…
- `neo_look::Sketch` (struct) — The colours of a look drawn small (a theme's picture in the settings): its page, its sidebar, a card on the page, text, a line, and the accent with what is wri…
- `neo_look::THEME_NAME_MAX_CHARS` (const) — Maximum character length for a saved custom theme's display caption.
- `neo_look::THEME_PRESET_CUSTOM` (const) — Canonical preset identifier for a custom theme combination.
- `neo_look::THEME_PRESET_GRAPHITE` (const) — Canonical preset identifier for the Graphite theme.
- `neo_look::THEME_PRESET_NEO_DAWN` (const) — Canonical preset identifier for the default Neo Dawn theme.
- `neo_look::THEME_PRESET_NEO_NIGHT` (const) — Canonical preset identifier for the Neo Night theme.
- `neo_look::THEME_PRESET_NIGHT_FLIGHT` (const) — Canonical preset identifier for the Night Flight theme.
- `neo_look::THEME_PRESET_PARCHMENT` (const) — Canonical preset identifier for the Parchment theme.
- `neo_look::THUMB_GAP` (const) — The space round each thumbnail of a list of slides or pages, and how wide the column of their numbers is.
- `neo_look::THUMB_NUMBER` (const) — The space round each thumbnail of a list of slides or pages, and how wide the column of their numbers is.
- `neo_look::TITLE_BAR` (const) — How tall the window's title bar is. Whatever slides in over the page (a sheet at the side) starts under it.
- `neo_look::TYPEAHEAD_RESET` (const) — How long a pause between keys starts typing a choice's name afresh, in a select that is not searched (the web's and Windows' one second).
- `neo_look::ThemeFileError` (enum) — Error returned when parsing a `*.neotheme.json` file fails.
- `neo_look::ThemeLabel` (type) — Resolves a preset's display name for an installed catalog whose names do not all live in the shared `common.*` dictionary.
- `neo_look::ThemePreset` (struct) — One theme card: a built-in preset or the `"custom"` card, built with [`ThemePreset::new`] or [`ThemePreset::custom`].
- `neo_look::ThemeSpec` (struct) — Theme-recorded visual properties exchanged via portable `*.neotheme.json` files.
- `neo_look::Tone` (enum) — The colour the surfaces lean to. `Auto` leaves that to the accent.
- `neo_look::TypeScale` (trait) — The web interface's type sizes that the kit's own scale has no step for.
- `neo_look::Typeface` (enum) — What the interface is written in.
- `neo_look::ZOOM_SLIDER` (const) — How wide the zoom slider in a status bar is, between its minus and plus buttons, as Word and Excel draw theirs.
- `neo_look::accent_dot` (fn) — What fills the dot that stands for an accent in the settings: the colour its buttons take in the mode that is on; for Neo the mark's own run of colours, and fo…
- `neo_look::active_theme_preset_id` (fn) — Resolves which preset id of the installed catalog matches `look`, falling back to [`THEME_PRESET_CUSTOM`] (`"custom"`).
- `neo_look::any_colour` (fn) — Four colours round the wheel, for the dot that stands for "any colour".
- `neo_look::apply` (fn) — Puts the chosen [`Look`] into whichever theme is active. Call it after the kit is initialised and after every change of mode, since a change loads that mode's…
- `neo_look::aurora_stops` (fn) — The three ambient aurora colours for the Home hero (`HomeHeroAurora` in `index.css`).
- `neo_look::backdrop_chrome_alpha` (fn) — Pure tone-aware opacity for window chrome (`titlebar` + `sidebar`) painted over `kind` at `strength_pct` (`10..=80`).
- `neo_look::backdrop_chrome_fill` (fn) — Chrome tint (`titlebar` + `sidebar`) over `kind` at `strength` (`10..=80`), preserving a subtle [`Tone`]-aware tint floor when `Tone != Tone::Neutral` while ke…
- `neo_look::backdrop_page_alpha` (fn) — Pure tone-aware opacity for the main content page surface when `kind` is active at `strength_pct` (`10..=80`).
- `neo_look::backdrop_page_fill` (fn) — Main content page surface fill harmonized with `kind` at `strength` (`10..=80`). Returns clean opaque `theme.background` for [`BackdropKind::None`], and a cali…
- `neo_look::backdrop_tint_alpha` (fn) — Opacity of the theme chrome tint painted over a native Windows 11 DWM material (`Mica`, `MicaAlt`, or `Acrylic`) under a neutral surface tone. Higher `strength…
- `neo_look::backdrop_tone_conflict_hint` (fn) — Returns `true` when both a non-[`BackdropKind::None`] window backdrop and a non-[`Tone::Neutral`] surface tone are active simultaneously.
- `neo_look::brand_run` (fn) — The brand's own colours, from sky blue to green, as the logo and a picture drawn for an instance that has none run through them: each with where it stands alon…
- `neo_look::builtin_theme_presets` (fn) — The built-in (non-custom) presets, in display order.
- `neo_look::card` (fn) — What a card is filled with: a surface lifted off the page.
- `neo_look::checker_inks` (fn) — The light and the dark squares of the chequered ground an opacity is shown over.
- `neo_look::choose` (fn) — Makes this the look of the whole interface, from now on. A window draws it the next time it draws: call `cx.notify()` in the view that chose it, or `cx.refresh…
- `neo_look::chosen` (fn) — The look as it is chosen now.
- `neo_look::chrome_hover` (fn) — What the chrome (title bar, sidebar) shows under the pointer: its accent, let through at 70%.
- `neo_look::colour_named` (fn) — A colour that comes with what is shown rather than from the theme, such as one a server's message asks for: `#rrggbb`.
- `neo_look::cover_accent` (fn) — Contrast-safe accent tokens derived from a cover's `tint` for light or dark mode.
- `neo_look::custom_theme_preset` (fn) — The `"custom"` card of the installed catalog.
- `neo_look::density` (fn) — How close the rows of a list are, as chosen.
- `neo_look::ease_in_quad` (fn) — Quadratic ease-in (`--ease-in` / `power2.in`), used for brisk exits.
- `neo_look::ease_out_expo` (fn) — Exponential ease-out (`--ease-out-expo`), used for card backdrop/scale reveals.
- `neo_look::ease_out_quint` (fn) — How entering or settling elements move (`--ease-out-quint`): off quickly, then settling.
- `neo_look::find_builtin_theme_preset` (fn) — Finds a built-in (non-custom) [`ThemePreset`] by `id` (case-insensitive, trimmed).
- `neo_look::find_theme_preset` (fn) — Finds any theme card of the installed catalog (including `"custom"`) by `id`.
- `neo_look::fitted_accent` (fn) — A picked colour as the accent would use it in the mode that is on, and whether that is visibly darker or lighter than the pick: an accent has to read as a butt…
- `neo_look::generated_cover_tint` (fn) — Dominant vivid colour of the generated cover for `seed`, matching `generatedCoverTint` in `src/lib/generated-cover.ts`.
- `neo_look::group_swatches` (fn) — The six group colour swatches (`GROUP_COLOR_SWATCHES` in `InstanceLifecycleModals.tsx`), each as `("#rrggbb", Hex, Hsla)`.
- `neo_look::hue_stops` (fn) — Once round the wheel in six even steps, ending where it began: the strip a hue is picked from.
- `neo_look::in_list` (fn) — A length inside a list (a row's height, its padding, the picture in it), at the chosen density: `rems` is what it is at the standard one.
- `neo_look::install_theme_catalog` (fn) — Replaces the default catalog with an app's own, in display order. It must end with exactly one `"custom"` card. `label` names the presets; without it the UI lo…
- `neo_look::installed_theme_label` (fn) — The installed catalog's own name for `preset`, if it brought a [`ThemeLabel`].
- `neo_look::instance_cover_seed` (fn) — Deterministic cover seed for an instance (`instance:<id>` or `instance:<id>:<variant>`), matching `instanceCoverSeed` in `src/lib/generated-cover.ts`.
- `neo_look::light_primary` (fn) — The chosen look's primary colour as its light mode has it, whatever the mode now: an accent made to read on white, for what stays white in a dark interface too…
- `neo_look::mark_on` (fn) — White or near-black, whichever reads better on a picked colour: for a mark drawn on a swatch of it.
- `neo_look::match_builtin_theme_preset_id` (fn) — Matches raw `(mode, accent, tone, roundness)` against the built-in presets of the installed catalog, returning [`THEME_PRESET_CUSTOM`] when none matches.
- `neo_look::mica_chrome_fill` (fn) — Chrome tint over Windows 11 Mica, preserving a subtle [`Tone`]-aware tint floor when a non-neutral surface tone is active and staying crystal clear under [`Ton…
- `neo_look::mica_tint_alpha` (fn) — Opacity of the theme sidebar tint painted over native Windows 11 Mica.
- `neo_look::mix` (fn) — `amount` of one colour over the rest of another, as CSS `color-mix` in sRGB does it.
- `neo_look::motion` (fn) — How much moves, as things stand: the choice, unless the system asks for less than the choice does.
- `neo_look::on_picture` (fn)
- `neo_look::parse_neotheme_json` (fn) — Parses a `*.neotheme.json` document (stripping any leading UTF-8 BOM).
- `neo_look::picked` (fn) — A picked colour, as it is.
- `neo_look::picker_inks` (fn) — White and black, as a colour picker lays them over a hue and rings its knobs with them.
- `neo_look::picture_shade` (fn) — The shade laid over a picture that text sits on: a little at the top, none a third of the way down, most at the foot. Each with where it stands, from 0 at the…
- `neo_look::quick_picks` (fn) — Ready picks under a colour picker: the web interface's ten.
- `neo_look::radius_control_sm` (fn) — The corner of a small control, the size a toolbar's are (`min(--radius-md, 12px)`): capped, so that the roundest setting does not make a pill of something this…
- `neo_look::radius_control_xs` (fn) — The same for the smallest controls (`min(--radius-md, 10px)`).
- `neo_look::radius_lg` (fn)
- `neo_look::radius_md` (fn)
- `neo_look::radius_sm` (fn) — The web interface's steps of roundness (`--radius-sm` to `--radius-xl`), each a part of the one radius the theme holds. Change that one and every corner follow…
- `neo_look::radius_xl` (fn)
- `neo_look::sample_picture_tint` (fn) — Samples the dominant hue-binned vivid colour from an image file on disk (`32×18` thumbnail, 12 hue bins weighted by `weight²`, deepened to `>= 0.45` saturation…
- `neo_look::sanitize_font_family` (fn) — Sanitizes a font family name by stripping control/CSS-unsafe characters and clamping to 80 Unicode scalar values.
- `neo_look::sanitize_theme_name` (fn) — Normalizes a theme's display caption to a single line with collapsed spaces, capped at [`THEME_NAME_MAX_CHARS`] characters.
- `neo_look::scrim` (fn) — What dims the window behind something laid over it, such as a drawer.
- `neo_look::serialize_neotheme_json` (fn) — Serializes `(name, spec)` into a pretty-printed `*.neotheme.json` document with a trailing newline.
- `neo_look::server_message` (fn) — The plate a server's own message (its MOTD) is shown on, and the colour of what the message does not colour itself. The message is written for the game's dark…
- `neo_look::sketch` (fn) — The colours a look would have, whether or not it is the one on show.
- `neo_look::standard_colours` (fn) — The ten standard colours of Office's colour menus, in their order: dark red, red, orange, yellow, light green, green, light blue, blue, dark blue and purple.
- `neo_look::suggested_neotheme_filename` (fn) — Builds a cross-platform safe `*.neotheme.json` filename from a theme name: without the characters Windows refuses, a leading dot (a hidden file on macOS and Li…
- `neo_look::theme_colours` (fn) — The ten colours of Office's default theme, as its colour menus' first row shows them: background 1 and text 1, background 2 and text 2, then the six accents.
- `neo_look::theme_presets` (fn) — Every theme card in display order, ending with the `"custom"` card.
- `neo_look::tone_dot` (fn) — A ready-made tone's own colour, for its dot. `Auto` has none.
- `neo_look::warning` (fn) — Needs attention, but fixable (`--warning` in `index.css`).

## `neo_i18n` (neo-i18n)

Shared internationalization dictionary and locale helpers of the UI layer.

### `neo_i18n`

- `neo_i18n::LOCALE_EN` (const) — Canonical locale identifier for English.
- `neo_i18n::LOCALE_ZH_CN` (const) — Canonical locale identifier for Simplified Chinese.
- `neo_i18n::current_locale` (fn) — Returns the currently active process locale identifier.
- `neo_i18n::define_crate_text_macro` (macro) — Declares a single crate-level `pub(crate)` localization macro backed by the calling crate's `rust_i18n::i18n!` table.
- `neo_i18n::is_zh` (fn) — Returns `true` when the active process locale is Chinese (`zh*`).
- `neo_i18n::normalize_locale` (fn) — Normalizes a BCP-47 or shorthand language tag to a supported canonical locale (`"zh-CN"` or `"en"`).
- `neo_i18n::set_locale` (fn) — Sets the active process locale for both `rust-i18n` and `gpui-kit`.
- `neo_i18n::substitute` (fn) — Performs single-pass `%{name}` substitution on `template`.
- `neo_i18n::text` (fn) — Looks up `key` in the shared dictionary for the current locale and returns a GPUI [`SharedString`].
- `neo_i18n::text_for_locale` (fn) — Looks up `key` in the shared dictionary for an explicit `locale` and returns a GPUI [`SharedString`] without mutating global locale state.
- `neo_i18n::text_owned` (fn) — Looks up `key` in the shared dictionary for the current locale and returns an owned [`String`].
- `neo_i18n::text_owned_for_locale` (fn) — Looks up `key` in the shared dictionary for an explicit `locale` and returns an owned [`String`] without mutating global locale state.
- `neo_i18n::text_with` (fn) — Looks up `key` in the shared dictionary for the current locale, performs single-pass `%{name}` placeholder substitution from `args`, and returns a GPUI [`Share…
- `neo_i18n::text_with_owned` (fn) — Looks up `key` in the shared dictionary for the current locale, performs single-pass `%{name}` placeholder substitution from `args`, and returns an owned [`Str…

### `neo_i18n::common`

Typed accessors for standard UI verbs and labels defined in `common.yml`.

- `neo_i18n::common::add` (fn)
- `neo_i18n::common::all` (fn)
- `neo_i18n::common::back` (fn)
- `neo_i18n::common::browse` (fn)
- `neo_i18n::common::cancel` (fn)
- `neo_i18n::common::clear` (fn)
- `neo_i18n::common::close` (fn)
- `neo_i18n::common::confirm` (fn)
- `neo_i18n::common::copied` (fn)
- `neo_i18n::common::copy` (fn)
- `neo_i18n::common::delete` (fn)
- `neo_i18n::common::disable` (fn)
- `neo_i18n::common::disabled` (fn)
- `neo_i18n::common::discard` (fn)
- `neo_i18n::common::edit` (fn)
- `neo_i18n::common::empty` (fn)
- `neo_i18n::common::enable` (fn)
- `neo_i18n::common::enabled` (fn)
- `neo_i18n::common::export` (fn)
- `neo_i18n::common::import` (fn)
- `neo_i18n::common::install` (fn)
- `neo_i18n::common::list_separator` (fn)
- `neo_i18n::common::loading` (fn)
- `neo_i18n::common::next` (fn)
- `neo_i18n::common::none` (fn)
- `neo_i18n::common::open` (fn)
- `neo_i18n::common::open_folder` (fn)
- `neo_i18n::common::refresh` (fn)
- `neo_i18n::common::remove` (fn)
- `neo_i18n::common::rename` (fn)
- `neo_i18n::common::reset` (fn)
- `neo_i18n::common::resume` (fn)
- `neo_i18n::common::retry` (fn)
- `neo_i18n::common::save` (fn)
- `neo_i18n::common::search` (fn)
- `neo_i18n::common::show_in_folder` (fn)
- `neo_i18n::common::undo` (fn)
- `neo_i18n::common::uninstall` (fn)
- `neo_i18n::common::update` (fn)

## `neo_desktop` (neo-desktop)

Desktop integration for an app built on neo-ui: single instance and IPC, the tray icon, window effects, window stills, shortcuts and the crash dialog. What an app is called and where it keeps its files come from its [`identity::AppIdentity`].

### `neo_desktop`

- `neo_desktop::AppIdentity` (struct) — Static desktop shell identity describing the desktop application that uses this crate.
- `neo_desktop::app_data_dir` (fn) — Resolves the per-user application data directory for `identity`: - Windows: `%APPDATA%\<data_dir_name>` - macOS: `~/Library/Application Support/<data_dir_name>…
- `neo_desktop::config_runtime_dir` (fn) — Resolves the per-user runtime or configuration directory for ephemeral IPC sockets, lock files, and runtime state.
- `neo_desktop::desktop_dir` (fn) — Resolves the current user's Desktop directory cross-platform using [`dirs::desktop_dir`] (supporting Windows Known Folders / OneDrive redirection, macOS `~/Des…
- `neo_desktop::desktop_dir_or_fallback` (fn) — Resolves the user's Desktop directory if it exists on disk, falling back to `fallback` otherwise (replaces Windows-only `USERPROFILE\Desktop` lookups).

### `neo_desktop::crash`

Cross-platform fatal startup crash dialog, startup panic hook, rotating `crash-startup.log` writer, and Desktop crash-report save helper (using `dirs::desktop_dir()` instead of Windows-only `USERPROFILE\Desktop`).

- `neo_desktop::crash::CRASH_LOG_FILENAME` (const) — Standard startup crash log filename.
- `neo_desktop::crash::CrashConfig` (struct) — Branded configuration driving startup panic/error logging and native dialogs.
- `neo_desktop::crash::CrashLogEntry` (struct) — Structured fields rendered into a single `crash-startup.log` entry.
- `neo_desktop::crash::CrashPhase` (enum) — When the app stopped: before its first window opened, or once it was running.
- `neo_desktop::crash::build_kdialog_error_args` (fn) — Builds `kdialog` CLI arguments for KDE Plasma environments.
- `neo_desktop::crash::build_osascript_alert_args` (fn) — Builds injection-safe macOS `osascript` arguments using `on run argv`.
- `neo_desktop::crash::build_zenity_error_args` (fn) — Builds `zenity` CLI arguments (`--no-markup` prevents Pango markup errors on `<`/`&`).
- `neo_desktop::crash::crash_dialog_text` (fn) — The crash dialog's `(title, body)` for `phase`, in the current language.
- `neo_desktop::crash::crash_dialog_text_in` (fn) — [`crash_dialog_text`] in `locale`, which the process's own language is not changed to.
- `neo_desktop::crash::crash_log_path_in` (fn) — Startup crash log path inside an explicit data folder (`--data=<dir>`): `<data_dir>/logs/crash-startup.log`, the same layout as the default data directory.
- `neo_desktop::crash::default_crash_log_path` (fn) — Resolves the default startup crash log path for `identity`.
- `neo_desktop::crash::default_crash_report_save_dir` (fn) — Returns the user's cross-platform Desktop directory (via `dirs::desktop_dir()`) if present on disk, or `fallback_dir` otherwise — replacing Windows-only `USERP…
- `neo_desktop::crash::format_crash_dialog_body` (fn) — Formats the native error dialog body shown on fatal startup failure, in the current language.
- `neo_desktop::crash::format_crash_log_entry` (fn) — Formats one structured entry for `crash-startup.log`.
- `neo_desktop::crash::install_startup_panic_hook` (fn) — Installs the global panic hook recording startup and main-thread panics to `config.log_path` and presenting a native OS error dialog.
- `neo_desktop::crash::mark_startup_window_opened` (fn) — Marks that the primary desktop window opened successfully.
- `neo_desktop::crash::report_startup_error` (fn) — Records a fatal startup error (e.g. `open_window` failure) to `config.log_path` and presents a native OS error dialog unless suppressed.
- `neo_desktop::crash::resolve_crash_log_path_from` (fn) — Resolves the startup crash log file path safely from OS environment directories, rejecting relative paths, `..` traversal, and control characters.
- `neo_desktop::crash::save_crash_report_to_desktop` (fn) — Saves a crash report payload to the user's Desktop directory (falling back to `fallback_dir` if Desktop does not exist), returning the written path.
- `neo_desktop::crash::set_crash_dialog_suppressed` (fn) — Suppresses blocking native crash dialogs during automated runs (`--measure` / `--tour`), while still persisting `crash-startup.log`.
- `neo_desktop::crash::show_native_error_dialog` (fn) — Displays a native OS fatal error dialog (`MessageBoxW` via `windows = "0.62"` on Windows, `osascript` on macOS, `zenity`/`kdialog` on Linux, with `stderr` fall…
- `neo_desktop::crash::update_crash_log_path` (fn) — Updates the active startup crash log file path (e.g. when `--data=<dir>` is parsed).
- `neo_desktop::crash::write_crash_log_to` (fn) — Safely creates parent directories and writes (or rotates above 256 KiB) a crash log entry.

### `neo_desktop::identity`

Application identity metadata and cross-platform standard directory helpers for an app built on neo-ui.

- `neo_desktop::identity::open_directory_in_os` (fn) — Opens `path` in the native OS file manager (`explorer.exe`, `open`, or `xdg-open`).

### `neo_desktop::ipc`

Cross-platform single-instance lock & IPC forwarding: - Windows: named mutex (`CreateMutexW`) + hidden tray/IPC host `WM_COPYDATA` delivery using type-safe `windows = "0.62"` bindings. - macOS / Linux: POSIX Unix Domain Socket (`UnixListener` / `UnixStream`) with explicit `std::io::Read::by_ref` (Rust 1.100 disambiguation), atomic binding, `0o600` permissions, and safe stale-socket recovery.

- `neo_desktop::ipc::IpcEvent` (enum) — Inbound IPC event delivered from a secondary instance (or OS deep-link URL handler) to the primary desktop shell.
- `neo_desktop::ipc::IpcPayload` (struct) — Validated outbound single-instance IPC payload forwarded from a secondary process to the already-running primary process.
- `neo_desktop::ipc::MAX_IPC_PAYLOAD_BYTES` (const) — Hard upper bound on a single IPC payload frame (16 KiB).
- `neo_desktop::ipc::SingleInstanceGuard` (struct) — Process-lifetime OS guard holding the single-instance lock (Win32 named mutex on Windows; Unix domain socket listener on macOS/Linux).
- `neo_desktop::ipc::SingleInstanceOutcome` (enum) — Outcome of checking single-instance ownership at startup.
- `neo_desktop::ipc::WM_DESKTOP_ACTIVATE` (const) — Custom Win32 message posted to the primary instance's tray/IPC host window to bring the running application to the foreground (`WM_APP + 1`).
- `neo_desktop::ipc::attach_ipc_sender` (fn) — Attaches the active shell IPC receiver and immediately flushes any buffered startup events.
- `neo_desktop::ipc::claim_single_instance` (fn) — Claims single-instance ownership for `identity`.
- `neo_desktop::ipc::dispatch_open_urls` (fn) — Enqueues OS-delivered deep-link URLs (e.g. from `gpui_kit::Application::on_open_urls`).
- `neo_desktop::ipc::enqueue_ipc_event` (fn) — Enqueues an inbound [`IpcEvent`], forwarding immediately if a UI receiver is attached or buffering up to 32 events during early startup.
- `neo_desktop::ipc::validate_ipc_frame_bytes` (fn) — Validates a raw IPC byte slice: non-empty, within [`MAX_IPC_PAYLOAD_BYTES`], NUL-free, and valid UTF-8.

### `neo_desktop::ipc::unix`

POSIX Unix Domain Socket single-instance IPC helpers (macOS & Linux).

- `neo_desktop::ipc::unix::MAX_UNIX_SOCKET_PATH_BYTES` (const) — Conservative limit keeping `sockaddr_un::sun_path` safely within both macOS (104 bytes including NUL) and Linux (108 bytes including NUL).
- `neo_desktop::ipc::unix::parse_raw_unix_line` (fn) — Validates and trims trailing CR/LF from a raw Unix IPC line frame.

### `neo_desktop::shortcut`

Unified cross-platform desktop shortcut creator and custom URL protocol registration: - Windows: `.lnk` via safe `windows = "0.62"` `IShellLinkW` + `IPersistFile` + multi-size `.ico` via `image::codecs::ico::IcoEncoder` + `HKCU` protocol registry. - Linux: FreeDesktop `.desktop` launcher (`0o755`) with spec-compliant two-pass `Exec=` escaping + `x-scheme-handler/<scheme>` registration. - macOS: `.command` executable launcher script OR standalone `.app` bundle (`Contents/Info.plist` + `Contents/MacOS/launcher`) + `.inetloc` plist helper.

- `neo_desktop::shortcut::DesktopShortcutReport` (struct) — Result returned after creating a desktop shortcut.
- `neo_desktop::shortcut::DesktopShortcutSpec` (struct) — Complete specification for creating a cross-platform desktop shortcut.
- `neo_desktop::shortcut::MAX_SOURCE_ICON_DIMENSION` (const) — Maximum decoded source icon dimension accepted by [`encode_rgba_to_ico`].
- `neo_desktop::shortcut::MacOsShortcutKind` (enum) — macOS desktop launcher artifact format.
- `neo_desktop::shortcut::SHORTCUT_ICO_SIZES` (const) — Multi-size icon dimensions embedded as crisp nearest-neighbor PNG frames inside `.ico`.
- `neo_desktop::shortcut::build_linux_protocol_desktop_entry` (fn) — Builds the Linux `~/.local/share/applications/<slug>.desktop` URL scheme handler file, with no `Categories=` key; see [`build_linux_protocol_desktop_entry_with…
- `neo_desktop::shortcut::build_linux_protocol_desktop_entry_with_categories` (fn) — [`build_linux_protocol_desktop_entry`] with the FreeDesktop menu `categories` (such as `"Office;"`); empty leaves the `Categories=` key out.
- `neo_desktop::shortcut::create_desktop_shortcut` (fn) — Creates a desktop shortcut in the current user's Desktop directory (resolved via [`crate::identity::desktop_dir`]).
- `neo_desktop::shortcut::create_desktop_shortcut_in_dir` (fn) — Creates a desktop shortcut inside `desktop_dir` according to `spec`.
- `neo_desktop::shortcut::detect_macos_app_bundle_path` (fn) — Detects whether `exe_path` resides inside a macOS `.app` bundle and returns the bundle root.
- `neo_desktop::shortcut::encode_rgba_to_ico` (fn) — Encodes raw RGBA8 pixels into a multi-size PNG-in-ICO (`.ico`) container containing nearest-neighbor 16x16, 32x32, 48x48, and 256x256 frames via [`image::codec…
- `neo_desktop::shortcut::encode_rgba_to_png_256` (fn) — Encodes raw RGBA8 pixels into a crisp nearest-neighbor 256x256 PNG icon (used for FreeDesktop `.desktop` shortcuts on Linux).
- `neo_desktop::shortcut::ensure_url_protocol_registered` (fn) — Registers the custom URL protocol scheme configured in `identity.protocol_scheme` for the current user without requiring elevation/root. Returns `Ok(false)` if…
- `neo_desktop::shortcut::ensure_url_protocol_registered_with_categories` (fn) — [`ensure_url_protocol_registered`] with the FreeDesktop menu `categories` (such as `"Office;"`) for the `.desktop` file it writes on Linux; other systems ignor…
- `neo_desktop::shortcut::escape_desktop_exec_arg` (fn) — Escapes one argument for a FreeDesktop `.desktop` `Exec=` key according to the Desktop Entry Specification's two-pass unescaping rules.
- `neo_desktop::shortcut::escape_posix_single_quoted` (fn) — Escapes one token for POSIX `/bin/sh` single-quoted execution.
- `neo_desktop::shortcut::format_linux_desktop_entry` (fn) — Formats a FreeDesktop `.desktop` shortcut entry for `spec`.
- `neo_desktop::shortcut::format_macos_app_bundle_plist` (fn) — Formats a minimal macOS `Info.plist` for a desktop `.app` launcher bundle.
- `neo_desktop::shortcut::format_macos_command_script` (fn) — Formats a macOS `.command` shell script launching `exe_path` with `args`.
- `neo_desktop::shortcut::format_macos_inetloc_plist` (fn) — Formats a macOS `.inetloc` XML property list pointing at `<scheme>://<path>`.
- `neo_desktop::shortcut::format_windows_arg` (fn) — Formats one Windows CRT command-line argument so `std::env::args()` always recovers the exact argument even with spaces, quotes, or trailing backslashes.
- `neo_desktop::shortcut::format_windows_args` (fn) — Formats a list of arguments as a single Windows command-line string.
- `neo_desktop::shortcut::format_windows_protocol_command` (fn) — Formats `(shell\open\command, DefaultIcon)` registry values for Windows URL protocols.
- `neo_desktop::shortcut::load_image_file_as_rgba` (fn) — Safely loads and decodes an on-disk image into `(width, height, rgba8)` while enforcing file-size and decoded-dimension limits against decompression bombs.
- `neo_desktop::shortcut::resolve_linux_applications_dir` (fn) — Resolves the per-user FreeDesktop applications directory (`$XDG_DATA_HOME/applications`).
- `neo_desktop::shortcut::sanitize_desktop_value` (fn) — Sanitizes an INI value placed inside a FreeDesktop `.desktop` entry line.
- `neo_desktop::shortcut::sanitize_icon_cache_stem` (fn) — Sanitizes an arbitrary ID into a collision-resistant single-segment cache filename stem.
- `neo_desktop::shortcut::sanitize_shortcut_filename` (fn) — Sanitizes an arbitrary display name into a safe cross-platform desktop shortcut filename stem, preserving Unicode/CJK and internal spaces while neutralizing fo…
- `neo_desktop::shortcut::write_macos_app_bundle` (fn) — Writes a standalone macOS `.app` launcher bundle into `bundle_dir` (`<Name>.app/Contents/Info.plist` and `<Name>.app/Contents/MacOS/launcher`).

### `neo_desktop::still`

Snapshot of a GPUI window's current client area as a BGRA8 [`DynamicTexture`] for smooth circular theme-reveal transitions across NCL and NSL.

- `neo_desktop::still::ScreenRect` (struct) — Physical-pixel screen rectangle (`origin` + `size`).
- `neo_desktop::still::client_rect_fits_virtual_screen` (fn) — Checks whether `client` in virtual-screen physical pixels lies completely inside `virtual_screen`.
- `neo_desktop::still::composite_premultiplied_bgra_over_rgb` (fn) — Alpha-composites premultiplied BGRA pixels over an opaque sRGB `bg_rgb` (`[r, g, b]`) and marks every pixel opaque (`alpha = 0xff`).
- `neo_desktop::still::finalize_composited_bgra` (fn) — Marks a DWM-composited desktop `BitBlt` BGRA buffer opaque (`alpha = 0xff`).
- `neo_desktop::still::finalize_print_window_bgra` (fn) — Finalizes pixels produced by `PrintWindow(PW_CLIENTONLY | PW_RENDERFULLCONTENT)`: - If DirectComposition populated alpha (any `a > 0`) or the buffer is all tra…
- `neo_desktop::still::hsla_to_srgb_rgb` (fn) — Converts a GPUI [`Hsla`] color into non-linear sRGB `[r, g, b]` bytes.
- `neo_desktop::still::of_window` (fn) — Captures the window's current client area as a GPUI [`DynamicTexture`], or returns `None` when unavailable (e.g. non-Windows or minimized).

### `neo_desktop::tray`

Unified cross-platform System Tray host, declarative menu specification, native OS desktop notifications, and Win32 `AppIcon` / `ComGuard` RAII exports.

- `neo_desktop::tray::AppIcon` (enum) — Strong-typed Win32 `HICON` handle with deterministic RAII ownership semantics.
- `neo_desktop::tray::ComGuard` (struct) — RAII guard for single-threaded apartment (`COINIT_APARTMENTTHREADED`) COM initialization via type-safe `windows = "0.62"`.
- `neo_desktop::tray::ComInitDisposition` (enum) — Classification of the `HRESULT` returned by `CoInitializeEx`.
- `neo_desktop::tray::TrayEvent` (enum) — Events emitted from the system tray icon, menu actions, single-instance IPC, and Explorer taskbar lifecycle broadcasts.
- `neo_desktop::tray::TrayHost` (struct) — Handle to the background System Tray icon (Windows) and single-instance / deep-link event bridge (Windows `WM_COPYDATA` + POSIX Unix IPC / `on_open_urls`).
- `neo_desktop::tray::TrayMenuEntry` (enum) — One item displayed in the native system tray context menu.
- `neo_desktop::tray::TrayMenuSpec` (struct) — Complete declarative snapshot of the tray tooltip and context menu entries, built with [`TrayMenuSpec::new`].
- `neo_desktop::tray::classify_com_init_hresult` (fn) — Classifies a raw `HRESULT` returned by `CoInitializeEx` according to Win32 `CoUninitialize` pairing rules.
- `neo_desktop::tray::escape_win32_menu_label` (fn) — Escapes Win32 menu mnemonic prefixes (`&` -> `&&`) so arbitrary display names render verbatim in native popup menus.
- `neo_desktop::tray::load_app_icon` (fn) — Loads the application icon at `(width, height)` physical pixels: 1. Embedded PE resource ID `1` via `LoadImageW` (`Shared` if `prefer_shared`, else `Owned`), 2…
- `neo_desktop::tray::pick_ico_frame` (fn) — Selects the best-matching image frame from a Windows `.ico` container for `target_side`: exact match first, otherwise the smallest frame `>= target_side`, othe…
- `neo_desktop::tray::sanitize_notification_text` (fn) — Sanitizes and truncates text destined for OS desktop notifications / balloons.
- `neo_desktop::tray::send_os_notification` (fn) — Sends a standalone non-blocking OS desktop notification (`notify-send` on Linux, `osascript` on macOS, no-op on Windows where [`TrayHost::notify`] uses `NIF_IN…

### `neo_desktop::window`

Unified native window chrome, DWM dark mode / rounded corners / Win11 backdrop material (`Mica`, `Mica Alt`, `Acrylic`), `WindowIconTracker` (`WM_SETICON` ownership tracking), `ITaskbarList3` taskbar progress, mixed-DPI window placement, and focus/visibility helpers.

- `neo_desktop::window::DWMSBT_MAINWINDOW_VAL` (const)
- `neo_desktop::window::DWMSBT_TABBEDWINDOW_VAL` (const)
- `neo_desktop::window::DWMSBT_TRANSIENTWINDOW_VAL` (const)
- `neo_desktop::window::FIRST_MICA_BUILD` (const) — First Windows 11 build supporting native Mica (`22000`, Windows 11 21H2).
- `neo_desktop::window::MicaDwmStrategy` (enum) — Win32 DWM attribute strategy selected for a given Windows OS build.
- `neo_desktop::window::NativeWindowBackdrop` (enum) — Native Windows 11 DWM backdrop material requested for a top-level window.
- `neo_desktop::window::PhysicalRect` (struct) — Physical monitor work-area rectangle (`rcWork`), supporting negative coordinates.
- `neo_desktop::window::ResolvedDwmBackdrop` (enum) — Resolved Win32 DWM backdrop attribute operation.
- `neo_desktop::window::SYSTEM_BACKDROP_MIN_BUILD` (const) — First Windows 11 build exposing `DWMWA_SYSTEMBACKDROP_TYPE` (`22621`, 22H2: Mica, Mica Alt, and Acrylic).
- `neo_desktop::window::TaskbarProgress` (struct) — Cached COM wrapper for updating the Windows taskbar button progress bar via type-safe `windows = "0.62"` `ITaskbarList3` (graceful no-op on macOS/Linux).
- `neo_desktop::window::TaskbarState` (enum) — Cross-platform taskbar progress bar state (`ITaskbarList3` on Windows).
- `neo_desktop::window::WS_DLGFRAME_FLAG` (const) — `WS_DLGFRAME` (`0x0040_0000`): cleared while native Win11 backdrops are active so DWM does not paint native caption buttons behind GPUI's custom titlebar.
- `neo_desktop::window::WS_THICKFRAME_FLAG` (const) — `WS_THICKFRAME` (`0x0004_0000`): checked before restoring `WS_DLGFRAME` so borderless fullscreen windows are never altered when disabling backdrops.
- `neo_desktop::window::WindowBorders` (struct) — Physical outer-border insets around a Win32 client area.
- `neo_desktop::window::WindowIconTracker` (struct) — Tracks uniquely owned Win32 `HICON` handles installed via `WM_SETICON` so replaced owned icons are freed while shared/foreign handles are NEVER passed to `Dest…
- `neo_desktop::window::WindowPlacement` (struct) — Target window placement parameters in logical client pixels.
- `neo_desktop::window::apply_window_icon` (fn) — Applies DPI-matched `ICON_BIG` and `ICON_SMALL` icons for `identity`, freeing any previously owned icon handles via [`WindowIconTracker`].
- `neo_desktop::window::apply_window_placement` (fn) — Moves and resizes the native window cleanly across single and mixed-DPI displays.
- `neo_desktop::window::backdrop_22h2_supported` (fn)
- `neo_desktop::window::backdrop_22h2_supported_for_build` (fn)
- `neo_desktop::window::clamp_physical_rect_to_work_area` (fn) — Clamps an outer physical window rectangle cleanly inside `work` so mixed-DPI transitions or disconnected monitors never place the titlebar off-screen.
- `neo_desktop::window::compute_taskbar_state` (fn) — Pure reducer mapping active task counts and average progress into [`TaskbarState`].
- `neo_desktop::window::current_windows_build` (fn) — Returns the cached host Windows OS build number, or `None` on non-Windows.
- `neo_desktop::window::dpi_scale_factor` (fn) — Computes a safe DPI scale factor (`[0.5, 8.0]`) from a Win32 DPI value.
- `neo_desktop::window::hide_to_tray` (fn) — Hides the window from the taskbar into the system tray (`SW_HIDE` on Windows).
- `neo_desktop::window::inflate_client_rect` (fn) — Inflates a physical client rectangle into the outer window rectangle for `SetWindowPos`.
- `neo_desktop::window::is_minimized` (fn) — Returns `true` when the native window is currently minimized (`IsIconic` on Windows).
- `neo_desktop::window::is_window_visible` (fn) — Returns `true` when the native window is currently visible (not hidden or minimized).
- `neo_desktop::window::mica_dwm_strategy_for_build` (fn) — Selects the Win32 DWM Mica/backdrop API supported on `build`.
- `neo_desktop::window::mica_supported` (fn)
- `neo_desktop::window::mica_supported_for_build` (fn)
- `neo_desktop::window::release_window_icons` (fn) — Releases any owned native window icon handles previously applied to `window`.
- `neo_desktop::window::resolve_effective_backdrop` (fn) — Resolves the effective backdrop material after applying OS-build degradation (Win11 21H2 gracefully degrades `MicaAlt`/`Acrylic` to legacy `Mica`).
- `neo_desktop::window::resolve_native_backdrop_action` (fn) — Resolves the concrete Win32 DWM attribute action for `(material, build)`.
- `neo_desktop::window::restore_and_focus` (fn) — Restores a hidden or minimized window and brings it to the foreground.
- `neo_desktop::window::scale_logical_coord` (fn) — Safely converts a logical coordinate into physical pixels, rejecting non-finite or out-of-range coordinates.
- `neo_desktop::window::scale_logical_dim` (fn) — Safely converts a logical window dimension into physical pixels (`[100, 32767]`).
- `neo_desktop::window::style_for_native_backdrop` (fn) — Computes the desired `GWL_STYLE` when toggling native Win11 DWM backdrops.
- `neo_desktop::window::sync_dwm_dark_mode` (fn) — Synchronizes `DWMWA_USE_IMMERSIVE_DARK_MODE` on Windows.
- `neo_desktop::window::sync_window_backdrop` (fn) — Synchronizes Windows 11 DWM backdrop (`Mica` / `Mica Alt` / `Acrylic`), glass frame margins, Win11 rounded corners, and `WS_DLGFRAME` suppression.
- `neo_desktop::window::window_dpi` (fn) — Returns the current Win32 DPI for `window` (`96` = 100%, `144` = 150%), if available.
- `neo_desktop::window::windows_build_from` (fn) — Parses the numeric Windows build from `kernel_version` (e.g. `"26100"`, `"10.0.22621.4317"`) or `os_version` (e.g. `"11 (26100)"`).

## `neo_runtime` (neo-runtime)

The GPUI–Tokio runtime bridge and the concurrency primitives an app built on neo-ui needs between its interface and its async back end: - [`bridge`]: [`TokioBridge`] (`Arc<Runtime>` management + GPUI foreground dispatch) and [`Settled`] / [`settle`] / [`settle_result`] / [`settle_string`] / [`settle_anyhow`]. - [`task_control`]: Cooperative hierarchical [`TaskCancellation`] and pause/resume/progress [`TaskControlHandle`]. - [`event_pump`]: Bounded, backpressure-aware, coalescing [`EventPump`] for GPUI delivery. - [`seq`]: Monotonic [`SeqGuard`], [`AtomicSeqGuard`], and [`KeyedSeqGuard`] request guards. - [`sys`]: Poison-recovering `std::sync` lock helpers, Windows-safe [`write_atomic`], `CREATE_NO_WINDOW` command helpers, and Windows-safe [`sanitize_filename`].

### `neo_runtime`

- `neo_runtime::AtomicSeqGuard` (struct) — Thread-safe lock-free monotonic generation guard (useful for backend global state such as P2P session generations or LAN scanner stop counters).
- `neo_runtime::CREATE_NEW_PROCESS_GROUP` (const) — Windows `CreateProcessW` flag detaching a subprocess into its own process group.
- `neo_runtime::CREATE_NO_WINDOW` (const) — Windows `CreateProcessW` flag suppressing console window flashes for background subprocesses.
- `neo_runtime::EventBatch` (struct) — A bounded batch of events drained in one tick, together with backpressure lag metadata.
- `neo_runtime::EventPump` (struct) — Bounded, batched event consumer designed for driving GPUI foreground updates.
- `neo_runtime::EventPumpConfig` (struct) — Configuration for a bounded [`EventPump`], built with [`EventPumpConfig::new`] or [`EventPumpConfig::default`].
- `neo_runtime::EventSender` (struct) — Cloneable producer handle feeding events into a bounded [`EventPump`].
- `neo_runtime::HideConsoleWindowExt` (trait) — Cross-platform extension trait adding `.hide_console_window()` to process commands.
- `neo_runtime::KeyedSeqGuard` (struct) — Per-key monotonic generation guard for per-tab, per-node, or per-operation async tracking.
- `neo_runtime::MAX_SANITIZED_FILENAME_BYTES` (const) — Maximum UTF-8 byte budget for a sanitized single filename component (well below 255 bytes).
- `neo_runtime::PushError` (enum) — Failure returned by non-blocking [`EventSender::try_send`].
- `neo_runtime::SeqGuard` (struct) — Single-threaded monotonic generation guard for UI views and state structs.
- `neo_runtime::SeqToken` (struct) — Opaque monotonic generation token issued by [`SeqGuard`], [`AtomicSeqGuard`], or [`KeyedSeqGuard`].
- `neo_runtime::Settled` (enum) — Outcome of awaiting a spawned Tokio task without panicking on cancellation or worker panics.
- `neo_runtime::TaskCancellation` (struct) — Hierarchical cooperative cancellation token supporting parent-to-child propagation.
- `neo_runtime::TaskCancelled` (struct) — Error returned when a cooperative task observes cancellation.
- `neo_runtime::TaskControlHandle` (struct) — Unified cooperative cancel + pause/resume + progress handle for download and install workers.
- `neo_runtime::TaskProgress` (struct) — Snapshot of monotonic progress reported by a task.
- `neo_runtime::TaskState` (enum) — Current cooperative lifecycle state of a [`TaskControlHandle`].
- `neo_runtime::TokioBridge` (struct) — Cheaply cloneable bridge hosting a dedicated multi-threaded Tokio [`Runtime`].
- `neo_runtime::WINDOWS_FORBIDDEN_FILENAME_CHARS` (const) — Characters forbidden in Windows NTFS filenames (plus POSIX `/`).
- `neo_runtime::WINDOWS_RESERVED_NAMES` (const) — Canonical Windows DOS reserved device names (case-insensitive, with or without extension).
- `neo_runtime::hide_console_window` (fn) — Configure a `std::process::Command` to suppress console window creation on Windows (no-op on Unix platforms).
- `neo_runtime::hide_console_window_tokio` (fn) — Configure a `tokio::process::Command` to suppress console window creation on Windows (no-op on Unix platforms).
- `neo_runtime::is_windows_reserved_name` (fn) — Returns `true` if `name` resolves to a Windows reserved DOS device name (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, or NTFS superscript `COM¹/²/…
- `neo_runtime::lock_unpoisoned` (fn) — Lock a `std::sync::Mutex`, recovering the inner value if a previous holder panicked.
- `neo_runtime::rw_read_unpoisoned` (fn) — Acquire a read guard from a `std::sync::RwLock`, recovering if previously poisoned.
- `neo_runtime::rw_write_unpoisoned` (fn) — Acquire a write guard from a `std::sync::RwLock`, recovering if previously poisoned.
- `neo_runtime::sanitize_filename` (fn) — Sanitize an arbitrary string into a safe single cross-platform & Windows NTFS filename.
- `neo_runtime::settle` (fn) — Await a [`JoinHandle<T>`] and classify normal completion, cancellation, or worker panic.
- `neo_runtime::settle_anyhow` (fn) — Await a [`JoinHandle<anyhow::Result<T>>`] (drop-in target for NSL `anyhow::Result<T>`).
- `neo_runtime::settle_result` (fn) — Await a [`JoinHandle<Result<T, E>>`], turning join cancellation/panic into `E`.
- `neo_runtime::settle_string` (fn) — Await a [`JoinHandle<Result<T, String>>`] (drop-in target for NCL `Loaded<T>`).
- `neo_runtime::write_atomic` (fn) — Atomically write `bytes` to `path` via a unique sibling temporary file in the same directory.
- `neo_runtime::write_atomic_str` (fn) — Convenience wrapper around [`write_atomic`] for UTF-8 strings.

## `neo_media` (neo-media)

Images for an app built on neo-ui: decoding within limits, caches, and releasing GPU images once nothing draws them.

### `neo_media`

- `neo_media::BANNER_HEIGHT` (const) — Standard Discover Grid/List masked card banner height (`480x270`).
- `neo_media::BANNER_WIDTH` (const) — Standard Discover Grid/List masked card banner width (`480x270`).
- `neo_media::BoundedLru` (struct) — Generic `O(1)` bounded LRU cache with optional byte-budget enforcement.
- `neo_media::CardBannerStyle` (enum) — Visual treatment baked into a rasterized Discover card banner.
- `neo_media::DEFAULT_STALE_QUEUE_CAP` (const) — Default upper bound on deferred [`RenderImage`] handles retained in a queue.
- `neo_media::HALO_BLUR_RADIUS` (const) — 1D Gaussian kernel radius (`kernel len = 2 * radius + 1 = 65`).
- `neo_media::HALO_BLUR_SIGMA` (const) — Gaussian sigma used for ambient halo blur (NCL & NSL parity).
- `neo_media::HALO_CANVAS_SIZE` (const) — Square canvas edge for pre-blurred ambient icon halos (`96x96`).
- `neo_media::HALO_ICON_SIZE` (const) — Inner icon footprint placed at the center of the halo canvas before blur.
- `neo_media::HALO_SATURATION_DEFAULT` (const) — Unified saturation boost factor for icon halos (`1.5x`).
- `neo_media::HttpImageCache` (struct) — Unified SSRF-safe, proxy-aware, runtime-reconfigurable HTTP image & raster cache.
- `neo_media::HttpImageCacheConfig` (struct) — Configuration for [`HttpImageCache`].
- `neo_media::IconWithHalo` (struct) — Decoded crisp icon paired with its pre-blurred `96x96` ambient color halo.
- `neo_media::ImageDecodeError` (enum) — Reason why [`decode_image_bounded`] rejected an input payload.
- `neo_media::ImageDecodeLimits` (struct) — Resource bounds enforced by [`decode_image_bounded`] to prevent memory and decompression bombs from untrusted remote or local images.
- `neo_media::MASONRY_MAX_HEIGHT` (const) — Maximum height for unmasked proportional Masonry banners.
- `neo_media::MASONRY_MAX_WIDTH` (const) — Maximum width for unmasked proportional Masonry banners.
- `neo_media::MAX_ICON_EDGE_PX` (const) — Default maximum pixel edge for decoded project/server icons.
- `neo_media::MAX_PIXEL_SCALE` (const) — Maximum integer nearest-neighbor upscale multiplier for crisp small icons.
- `neo_media::MAX_REMOTE_IMAGE_URL_LEN` (const) — Maximum URL length accepted by remote image validation.
- `neo_media::ReadBoundedError` (enum) — Error returned by [`read_stream_bounded`].
- `neo_media::SsrfResolver` (struct) — A DNS resolver for `reqwest` that never hands back an address [`is_forbidden_ip`] rejects. `reqwest` asks it for every connection it makes itself, so it covers…
- `neo_media::StaleImageQueue` (struct) — Thread-safe, pointer-deduplicated GPU [`RenderImage`] drop queue.
- `neo_media::UrlPolicy` (struct) — Validation rules applied to remote image URLs and redirect targets.
- `neo_media::UrlValidationError` (enum) — Reason why a remote image URL or resolved target IP was rejected by SSRF validation.
- `neo_media::banner_mask_alpha` (fn) — Exact CSS linear-gradient alpha mask for Discover cards: - `grid_mask == true`: vertical `180deg` fade (`0.88@0% -> 0.44@48% -> 0.08@82% -> 0@100%`) - `grid_ma…
- `neo_media::boost_saturation_rgb` (fn) — Rec.709 luma-preserving RGB saturation multiplier.
- `neo_media::build_http_client` (fn) — Builds a default SSRF-hardened `reqwest::Client` using `user_agent`, `timeout`, and `policy`.
- `neo_media::crop_cover` (fn) — Center-crops `src` to match `target_w x target_h` aspect ratio and resizes with `filter`.
- `neo_media::decode_crisp_icon_render_image` (fn) — Decodes small square icon bytes with integer nearest-neighbor upscaling so pixel-art edges (such as `64x64` world icons) stay razor-sharp.
- `neo_media::decode_favicon_render_image` (fn) — Bomb-safely decodes an untrusted server favicon (`256 KiB` / `1024px` / `8 MiB` limits) into a BGRA [`RenderImage`].
- `neo_media::decode_icon_render_image` (fn) — Bomb-safely decodes icon bytes into a BGRA [`RenderImage`], proportionally downscaling images whose longest edge exceeds `max_edge_px`.
- `neo_media::decode_icon_with_halo` (fn) — Decodes icon bytes ONCE into both a crisp icon [`RenderImage`] and its pre-blurred `96x96` ambient Gaussian halo.
- `neo_media::decode_image_bounded` (fn) — Decodes raster image bytes into an RGBA buffer while strictly enforcing [`ImageDecodeLimits`].
- `neo_media::halo_gaussian_kernel` (fn) — Returns the cached normalized 1D Gaussian kernel (`sigma = 11.0, radius = 32`).
- `neo_media::has_valid_image_header` (fn) — Fast magic-byte validation for supported raster formats (PNG, JPEG, WebP, GIF, BMP, ICO/CUR).
- `neo_media::is_forbidden_ip` (fn) — Returns `true` if `ip` belongs to a loopback, private, link-local, metadata, CGNAT, multicast, unspecified, documentation, or reserved address range.
- `neo_media::looks_like_markup` (fn) — Returns `true` when `bytes` appear to begin with SVG/XML/HTML markup (`<`).
- `neo_media::looks_like_svg_url` (fn) — Returns `true` when `url` appears to reference a vector `.svg` asset.
- `neo_media::rasterize_card_banner` (fn) — Bomb-safely decodes banner bytes and rasterizes a BGRA [`RenderImage`] in `style`.
- `neo_media::rasterize_card_banner_rgba` (fn) — Rasterizes a decoded RGBA banner into a GPUI BGRA [`RenderImage`] using `style`.
- `neo_media::rasterize_card_halo` (fn) — Bomb-safely decodes icon bytes and rasterizes a `96x96` BGRA [`RenderImage`] halo.
- `neo_media::rasterize_halo_bgra` (fn) — Rasterizes a `96x96` premultiplied-alpha Gaussian halo in BGRA byte order using the unified default saturation (`1.5x`).
- `neo_media::rasterize_halo_bgra_with_saturation` (fn) — Rasterizes a `96x96` premultiplied-alpha Gaussian halo in BGRA byte order with a custom saturation multiplier and strict `0` perimeter alpha.
- `neo_media::rasterize_halo_from_rgba` (fn) — Rasterizes a decoded RGBA image into a `96x96` BGRA [`RenderImage`] halo.
- `neo_media::read_stream_bounded` (fn) — Reads an async byte stream into memory while enforcing a hard `max_bytes` cap.
- `neo_media::rgba_to_render_image` (fn) — Converts an RGBA raster image in-place to BGRA byte order and wraps it in a GPUI [`RenderImage`].
- `neo_media::ssrf_redirect_policy` (fn) — Builds a `reqwest` redirect policy that validates every hop against `policy`.
- `neo_media::validate_remote_image_url` (fn) — Validates a remote image URL against [`UrlPolicy::standard`] (HTTPS/HTTP, rejecting loopback, RFC1918, link-local, metadata IPs, internal hostnames, credential…
- `neo_media::validate_remote_image_url_with_policy` (fn) — Validates a remote image URL against an explicit [`UrlPolicy`].
- `neo_media::validate_resolved_host` (fn) — Resolves `url`'s host via DNS and rejects if any resolved IP is forbidden by SSRF rules.

## `neo_winres` (neo-winres)

Windows `.rc` / `.res` / SxS manifest / application icon resource generator for an app's `build.rs`.

### `neo_winres`

- `neo_winres::DEFAULT_CHANNEL_ENV_VAR` (const) — Default environment variable read to resolve the release channel label embedded into Windows `VERSIONINFO` `ProductVersion`.
- `neo_winres::LEGACY_CHANNEL_ENV_VAR` (const) — The earlier name of [`DEFAULT_CHANNEL_ENV_VAR`], deprecated. While a config reads the default variable and it is unset, this one is still read, and the build p…
- `neo_winres::WinResConfig` (struct) — Configuration describing the Windows resources (`VERSIONINFO`, icon, SxS manifest, and target binary name) emitted by [`emit_windows_resources`].
- `neo_winres::build_manifest_xml` (fn) — Builds the standard UTF-8 Windows 10/11 DPI-aware, long-path-aware, SegmentHeap, Common-Controls v6 SxS application manifest XML.
- `neo_winres::build_minimal_res_bytes` (fn) — Builds a valid Win32 `.res` binary payload in memory containing optional `.ico` frames (`RT_ICON` + `RT_GROUP_ICON` ID 1) and `RT_MANIFEST` (ID 1, `LANG_NEUTRA…
- `neo_winres::build_rc_script` (fn) — Renders the complete Windows `.rc` script containing `RT_MANIFEST` (at `LANG_NEUTRAL`), optional `1 ICON`, and `1 VERSIONINFO`.
- `neo_winres::emit_windows_resources` (fn) — Emits Cargo rerun directives, builds the Windows `.res` resource object, and links it into `config.bin_name`. No-op on non-Windows compilation targets.
- `neo_winres::escape_rc_path` (fn) — Escapes a filesystem path for inclusion inside an `.rc` double-quoted string: canonicalizes if present on disk, strips Windows `\\?\` extended-length prefixes…
- `neo_winres::escape_rc_string` (fn) — Escapes a string literal value for Windows `.rc` `VALUE` directives: removes control characters, doubles backslashes, and escapes `"` as `""`.
- `neo_winres::escape_xml_text` (fn) — Escapes XML special characters for safe embedding inside SxS manifests.
- `neo_winres::find_rc_exe` (fn) — Dynamically locates the Windows Resource Compiler (`rc.exe`), returning `None` if no Windows SDK installation is found.
- `neo_winres::format_product_version` (fn) — Formats `ProductVersion` using explicit `runtime_channel` (highest priority), `default_channel`, or SemVer pre-release tag (`"0.1.1-beta.2"` -> `"0.1.1-beta.2…
- `neo_winres::format_product_version_from_env` (fn) — Resolves the release channel from runtime `std::env::var(channel_env_var)` (strictly taking precedence over compile-time `option_env!` and `default_channel`) a…
- `neo_winres::parse_numeric_version` (fn) — Parses a SemVer string into a 4-component Windows resource version tuple `(major, minor, patch, build)` (e.g. `"0.1.1"` -> `(0, 1, 1, 0)`).
- `neo_winres::write_minimal_res` (fn) — Writes a valid Win32 `.res` file to `res_path` containing optional `ico_path` frames and `manifest_bytes`.

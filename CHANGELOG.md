# Changelog

All notable changes to neo-ui are recorded here. The crates of the workspace
share one version, the one in `Cargo.toml`. Releases are tagged
`gallery-v<version>`, after the gallery they ship.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
(before 1.0, a minor version may break the API).

## [Unreleased]

### Added

- The app's own things over a grid's cells, as Excel's charts and pictures
  sit over a sheet (`neo_ui::grid`): `DataGrid::set_floats(..)` takes
  `GridFloat`s, each with an id, a `GridAnchor` (a cell and an offset into
  it, pixels at 100%) and either a size (`GridFloat::new`, Excel's one-cell
  anchor) or a bottom right anchor (`GridFloat::spanning`, a two-cell anchor
  that stretches with the rows and columns between), and a closure that
  makes its element. The grid places each item on every frame from its
  anchor, so that it follows column widths, row heights, hidden lines, the
  zoom and the scroll, and makes only those with some of their box in view.
  Items are drawn over the cells, the selection and the fill handle, and
  under the headers, the freeze lines, the scroll bars and the cell editor;
  one pinned in the part that scrolls is cut off under frozen rows and
  columns and the headers, one pinned in a frozen part stays put. A press,
  a drag, the right button and hovering over an item are the item's (the
  grid selects nothing there and keeps the focus); the wheel still scrolls
  the grid. `float_bounds(..)` and `float_at(..)` say where items were last
  drawn, and `anchor_at(..)` and `anchor_position(..)` turn a point into an
  anchor and back, so that an app can move and resize its items. A screen
  reader meets each item's element among the grid's children. The gallery's
  Grid page has a sample with a chart and a picture over frozen panes, and
  the grid guide a section.
- A question in the conversation before an AI acts (`neo_ui::chat`):
  `ApprovalCard::new(id, what)`, a card with a shield in the warning colour,
  what will be done and sent where, `.description(..)` and any child under
  it, and three buttons, Allow once (the accent's), Allow for this
  conversation and Don't allow, which wrap in a narrow column and take the
  app's own words with `.allow_once_label(..)`, `.allow_conversation_label(..)`
  and `.deny_label(..)`. A press runs `.on_decide(..)` once with an
  `ApprovalChoice` (`Once`, `Conversation`, `Deny`); the card is then
  decided: it says what was chosen ("Allowed this once", "已允许这一次"),
  the chosen button stays marked and all three are disabled, and the
  keyboard's focus stays on the card. The app gives its record back with
  `.decided(..)`. A screen reader meets it as a group named by what will be
  done, with the answer as its description, and is told at once, once, as
  an undecided card first appears (not one met again in a list's history);
  `.focus_on_appear(true)` moves the keyboard's focus to its first button as
  it appears. The gallery's Chat message page has a sample (Ask again
  brings a new card), the AI sidebar a card to answer, and the patterns
  guide a section.
- What an AI did with its tools while it answered (`neo_ui::chat`):
  `ToolCall::new(id, title)`, one compact line with an icon (`.icon(..)`, a
  wrench by default), what was done ("Read section 2") and how it went,
  `.status(ToolCallStatus::Running | Done | Failed(reason))` (with
  `ToolCallStatus::failed(reason)`): a small spinner that stands still at
  reduced motion, a check, or a cross with the reason under the line in the
  danger colour, each readable on the page in every look. The words are cut
  short with an ellipsis only when the line is full, and the line's ground
  reaches a little past the text it stands among, so its icon lines up with
  it. With `.details(text)` (in the code font) or any element as a child it
  opens under its words: its line is then a button with a chevron that the
  pointer, Enter and Space open and shut, kept by itself or by the app
  (`.expanded(..)`, `.on_toggle(..)`). A screen reader meets the line as a
  button (a group when there is nothing to open) named by its words and
  status ("Read section 2, done"), with whether it is expanded, and is told
  once when a call it saw running ends: politely when it is done, at once
  when it failed. `ChatMessage::tool_call(..)` and `.tool_calls(..)` put
  calls over a reply's words, in order. The gallery's Chat message page has
  a sample, the AI sidebar shows calls running and done as a reply comes in,
  and the patterns guide a section.
- `Input::mask_toggle(true)`: an eye at the end of a password field (a
  state made `masked`) that shows what is typed and hides it again, as the
  kit's own field offers. Its icon is Eye while the text is hidden and
  EyeOff while it is shown, and its tooltip and name for a screen reader say
  "Show password" or "Hide password" ("显示密码", "隐藏密码"); the field is a
  password field to a screen reader while hidden and a text field while
  shown. Unlike the kit's, Tab reaches it after the text; a press with the
  pointer leaves the focus, the caret and the selection in the text. The
  value never changes. Off by default, as in the kit. The gallery's
  password sample has it, and the patterns guide a section.
- `PromptInput::context(control)`: a row at the top of the prompt box, over
  the attachments and the words, for the app's own controls that say what
  goes with the prompt, such as how much of a document to send (the
  selection, the whole document, nothing): in sight before anything is
  sent, wrapping in a narrow box, met by Tab before the words. A small
  ghost button with a caret that opens a menu sits best there. The
  gallery's Prompt input page has a sample, and the AI sidebar uses it for
  its choice of what to send and its "只回答" switch.
- The app's own actions on a chat message: `ChatMessage::action(ChatAction)`
  and `.actions(..)`, with `ChatAction::new(name, icon, label)`,
  `.on_click(..)`, `.disabled(..)`, `.tooltip(..)` and `.show_label(..)`,
  such as "Undo this change" under a reply that edited a document. They come
  after the message's copy, retry and edit and by the same rules: under the
  newest reply a button in the row that is always in sight (which now wraps
  in a narrow column), with its label beside its icon when `show_label` says
  so; on older messages the icon alone in the toolbar that shows under the
  pointer or with the focus, its label as its tooltip; in an error's panel
  an outline button before Retry; none on a note or while a reply is being
  written. Tab reaches each, and a screen reader names it by its label. Its
  element id is the message's with `name`. The gallery's Chat message page
  has a sample, and the AI sidebar's newest reply a "替换原文" button.
- A split view (`neo_ui::split`): `Split::new(id, &state)` lays panes side
  by side or one over another (`SplitAxis`), each given with `.pane(..)` or
  `.named_pane(name, ..)`, with a divider between each two. A
  `SplitState`, made with `cx.new(..)` and kept by the view, holds a
  `SplitPane` for each pane: its starting `size`, its `min` and `max`
  (`neo_look::SPLIT_PANE_MIN` until told otherwise), whether it is
  `collapsible` or starts `collapsed`, and what it does when the split is
  resized (`PaneResize::Keep`, the default, or `Grow`, `.grows()`): with
  the main pane marked to grow, side panes keep their widths as the window
  is resized; with none marked, the split keeps its proportions. A divider
  is a hairline with a wider band over it (`SPLIT_GRIP`) under a resize
  cursor, showing an accent bar under the pointer and while dragged, laid
  over the panes so nothing moves. A drag keeps both panes between their
  least and most sizes; a collapsible pane dragged past half its least size
  snaps shut, and back out past that opens at its least size; a double
  click on its divider shuts it or opens it at the size it had, gliding
  there unless the look asks for less motion. Pressing a divider leaves the
  focus where it was. Each divider is a stop for Tab between its panes: the
  arrow keys along the split move it by `SPLIT_STEP` (Shift by
  `SPLIT_STEP_LARGE`), Home and End take its pane to its least and most
  size, Enter collapses or opens it, and the keyboard's focus shows as its
  bar, solid, in the focus line's colour. A screen reader hears a splitter across the split, called after its pane
  ("Resize Slides"), whose value is that pane's share of the split
  ("Collapsed" while shut), and moves it with Increment, Decrement and a
  value; a named pane is a region of its name. The app reads `sizes()`,
  `open_size(pane)` and `is_collapsed(pane)` to save them, sets them back
  with `set_sizes`, `set_size` and `set_collapsed`, and hears
  `SplitEvent::Resizing` while a drag is under way, `Resized` once the user
  is done (a drag let go, a key, a double click) and `Collapsed`. The
  gallery has a Split view page (a presentation's window: an outline, the
  slide over its notes, the properties), and the patterns guide a section.
- `neo_look::SPLIT_GRIP`, `SPLIT_BAR`, `SPLIT_STEP`, `SPLIT_STEP_LARGE` and
  `SPLIT_PANE_MIN`: a split view's divider band and bar, how far a key
  moves it, and how narrow a pane gets unless told otherwise.
- `DataGrid` shows where rows or columns are hidden, as Excel does: a
  double line in the headers between the shown neighbours, one for each
  run of hidden lines. Just past that line (right of it for columns, below
  it for rows) the header's edge belongs to the last hidden line of the
  run: a drag there opens it to the size dragged, and a double click fits
  it through `GridDelegate::fit_column` or `fit_row`, or opens it at the
  default size when the delegate gives none. Both come as the usual
  `GridEvent::ColumnsResized` and `RowsResized`; just before the line the
  edge still resizes the shown neighbour. The gallery's sheet hides
  column H.
- `DataGrid` has Excel's fill handle: a small square at the bottom right of
  a lone selection's outline, in the outline's colour with a ring of the
  paper round it, sized with the zoom; not while the grid is only read or a
  cell is edited, nor where that corner is scrolled away or under frozen
  panes. Over it the cursor is a cross. Dragged down, up, right or left,
  whichever way the pointer goes farther past the selection's edge, it
  outlines in grey dashes the range it reaches, to the line under the
  pointer (hidden lines passed over, merges taken whole), and scrolls on at
  the edges; dragged back inside, it washes over the cells it would clear.
  A double click reaches down as far as the run of filled cells in the
  column to the left (or, if that is empty there, to the right). Let go
  of, the grid selects the range reached, keeping the active cell, and
  sends the new `GridEvent::FillRequested { from, to }`: `from` is the
  selection as it was, `to` the whole range after the fill (inside `from`
  for a drag back inside, whose cells outside `to` Excel clears). The grid
  never fills anything itself: the owner fills by its own rules, or
  declines and selects `from` again. Escape ends a drag with nothing sent.
  An editable grid whose owner does not answer the event only sees the
  selection grow. The gallery's sheet repeats what is selected.
- Markdown (`neo_ui::markdown`): `Markdown::new(id, text)` draws a text that
  is complete, and `Markdown::stream(&state)` the text of a `MarkdownState`,
  which grows as `push` adds each piece of a reply, hands the page what was
  pushed once a frame, and fades it in unless the look asks for less
  motion. Each code block has its language and a button that copies its
  code. Links do only what `on_link_click` says, images are never loaded,
  raw HTML shows as text, and a table keeps each cell on one line;
  `code_actions`, `selectable` and `max_lines` too. The gallery has a
  Markdown page, and the patterns guide a section on showing an AI's reply.
- A `syntax-highlight` feature of neo-ui, off by default, that colours the
  code in Markdown code blocks with the kit's syntect highlighter (pure
  Rust). It adds syntect, two-face, fancy-regex and bincode, and makes a
  binary a few MB larger.
- Chat messages (`neo_ui::chat`): `ChatMessage::new(id, role)` draws one
  message of a conversation with an AI by its `ChatRole`: the person's words
  in an accent-tinted bubble on the right, the AI's reply across the column,
  a system note small and centred, an error in a red panel with Retry. It
  shows `text`, `markdown`, a streaming `reply(&state)` or any child, with
  an optional `ChatAvatar` (initials, a picture or an icon), `name`, `time`
  and `full_time`; `continued` leaves them out for the next message from
  the same sender. Copy (`copy_text`, `on_copied`), `on_retry` and, on the
  person's words, `on_edit` sit under it, always under the `latest` reply
  and under the others on hover or with the focus inside, so Tab reaches
  them; a reply being written (`streaming`) says so and holds them back. A
  screen reader meets each message as a group named by who and when, is
  told once that a reply is done and at once that one failed. The gallery
  has a Chat message page, and the patterns guide a section on a
  conversation.
- A chat list (`neo_ui::chat`): `ChatList::new(id, &state, |ix, window, cx|
  ..)` scrolls a whole conversation and builds only the messages in view, so
  thousands of messages of any height cost what a screenful does. The app
  keeps a `ChatListState` beside its messages and tells it what changed
  (`push`, `prepend`, `splice`, `reset`; `remeasure` for a message that
  changed out of view); a reply growing as it streams needs no call. It
  starts at the newest message and follows it; scrolled up it stays put
  whatever comes below, and a round button at the bottom, with a count of
  what came, takes the reader back, gliding unless the look asks for less
  motion (`scroll_to_end`, `scroll_to` and `is_following` from code). Older
  messages put above keep the one being read where it is, and
  `on_reach_top` runs once each time the top comes near, to load them;
  `empty` shows while there are none. It is one keyboard stop (Page Up and
  Down, the arrows, Home, End) and a list for a screen reader, each message
  an item with its place, and a message that was there before or scrolls
  back into view does not announce itself again. The gallery has a Chat
  list page, and the patterns guide a section on a whole conversation.
- A prompt box for AI apps (`neo_ui::chat::PromptInput`, drawn from a
  `PromptInputState` the app keeps): its words grow from one line to
  `neo_look::PROMPT_LINES` (8, or `max_lines`) and then scroll inside;
  Enter sends, Shift+Enter starts a new line, Ctrl+Enter (Cmd+Enter on
  macOS) sends too, and an Enter that ends an input method's composition
  only ends it. A send is `PromptInputEvent::Send` with the words and the
  attachments, and empties the box unless `clear_on_send(false)` keeps it;
  `restore` puts a prompt back. The send button at its bottom right is
  disabled (and said to be) while there is nothing to send or an
  attachment is uploading or failed, and is a stop button while the app
  says a reply is running (`set_running`, or `running` on the element),
  when Escape stops too (`PromptInputEvent::Stop`). Files pasted or
  dropped on the box (with a highlight while they are dragged over it) or
  chosen in the platform's dialog (`attach_button`, `pick_files`) are
  `PromptAttachment`s, drawn as chips above the words with a thumbnail or
  an icon, the name, the size, a remove button and the state the app sets
  (`AttachmentStatus`: uploading with a bar or a spinner, failed with
  retry); a picture pasted alone is attached too, and a long pasted text
  with `long_paste_as_attachment`. `accept_extensions`, `max_attachments`
  and `max_attachment_size` turn the rest away in one `Refused` event, and
  Backspace in an empty box takes the last attachment away. `tool` puts
  the app's own controls in the row under the words. A screen reader
  meets a multi-line field, a list of attachments and named buttons, and
  is told politely what was attached or taken away. `cursor`,
  `caret_bounds` and `replace_range` are there for a list of `/` and `@`
  suggestions. neo-look has `PROMPT_LINES` and `ATTACHMENT_CHIP` (how wide
  a chip gets). With the focus its edge turns the accent and 2 px thick,
  as a field's does, with no ring round it. The gallery has a Prompt input
  page, and the patterns guide a section on the prompt box.
- Commands and mentions in the prompt box: a `PromptTrigger` given to the
  state (`trigger`, `set_trigger`, `remove_trigger`) opens a list of
  `PromptSuggestion`s (a label, a value the app gets back, an optional
  description, icon and `search_aliases`) as its character is typed, with
  what follows up to the caret as the query. `PromptTrigger::commands('/')`
  opens only at the very start of the box, also on a Chinese input method's
  `／` and `、`; `PromptTrigger::mentions('@')` after a space, a line's start,
  an opening bracket or Chinese, Japanese or Korean text, but not after a
  letter or a digit as in an e-mail address, also on `＠`; `at_start_only`
  and `alternatives` change either. A trigger's own list (`suggestions`) is
  filtered by label and alias, case aside, those that start with the query
  first, with the part typed drawn heavier in the accent's ink; an
  `asynchronous` one asks with `PromptInputEvent::Suggest` and shows a
  loading row until `set_suggestions(trigger, query, items)` answers,
  dropping an answer for a query no longer typed
  (`PromptSuggestion::matches` filters as the box does). The list opens
  under the trigger, or over the box when there is no room below; the words
  keep the focus, Up and Down go round it, Page Up and Page Down go a list's
  height, Enter, Ctrl+Enter (Cmd+Enter on macOS) or Tab take one (Enter
  never sends while it is open), Escape closes it and leaves a running reply
  alone, the pointer lights a row and a click takes it; a space, the caret
  leaving the word, the trigger deleted or the focus leaving close it, and
  "No matches" says when nothing is found. A command taken writes its text
  (the trigger, its label and a space, or `insert_text`), or with
  `runs(true)` clears what was typed and is `PromptInputEvent::Command`
  (`PromptCommand`). A mention taken becomes a chip in the words (the kit's
  inline tokens), which the caret passes and Backspace takes away whole;
  `PromptSubmission::mentions` carries each as a `PromptMention` (trigger,
  value, label and byte range in the text sent), `mentions` gives those in
  the box, and `restore` puts them back as chips. `suggesting` and
  `close_suggestions` let the app see and close the list. A screen reader
  meets the words as expanded while the list is open, the list as a list box
  named "Commands" or "Mentions" (or `accessibility_label`) whose options
  are named by label and description and say which one the keys are on, and
  is told politely how many suggestions there are as it opens or the count
  changes, the row the keys move to and what was taken. With less motion the
  list comes in without sliding. neo-look has `PROMPT_SUGGESTIONS` (6 rows
  before it scrolls, or `max_rows`) and `PROMPT_SUGGESTIONS_WIDTH`. The
  gallery's prompt box offers commands under `/` (one clears the
  conversation) and colleagues and files under `@`, found a moment later and
  by pinyin initials, and the patterns guide says how.
- `DataGrid` draws Excel's filter buttons: a `CellView` may carry a
  `CellDecoration` (`CellView::decoration`), `Filter`, a small square with
  a down arrow at the cell's right edge, its bottom on the cell's, 15 px at
  100% (`neo_look::GRID_BUTTON`) and scaled with the zoom, or `Filtered`,
  the same with a funnel beside the arrow, for a column whose filter is
  on; in light and dark, on either paper. Each pane draws the button where
  it puts the cell, a merge's at the merge's right edge, as the freeze
  splits it. A click on it (the pointer is a hand over it, in a grid only
  read too) or Alt+Down on the active cell selects and edits nothing and
  sends the new `GridEvent::CellButtonPressed { cell, bounds }`, `bounds`
  being the button in the window, to open the filter's menu under;
  Alt+Down on a cell without one does nothing in the grid, as before.
  `DataGrid::hit_test` gives the new `GridHit::CellButton(cell)` over it,
  and `DataGrid::cell_button_bounds(cell)` where it was drawn. A screen
  reader hears after the cell that it has a filter (or that it is
  filtered) and Alt+Down: the active cell's description and key shortcut,
  and the other cells' nodes, which also say they open a menu. The
  gallery's budget has them on its header row, 超支's filter on.
- A formula being typed into a `DataGrid` cell, or into its `FormulaBar`,
  shows each reference on the sheet that
  `GridDelegate::formula_references` finds in the colour of its box, as
  Excel does: in the field, wherever it is, and in what shows its text on
  the other surface. The rest of the text (operators, numbers, names)
  keeps its colour. Each colour is taken towards the text's own as far as
  it must be to read at 4.5:1 on what is behind it (the cell's fill or the
  paper, the bar's background), in light and dark; the boxes take the same
  colours on the paper, so on a theme's dark paper they are lighter than
  before, and on white paper Excel's as before. Nothing is coloured once
  the text is kept or let go of.
- `CellEdit::caret(cx)`: where the caret of the field a `DataGrid` cell
  is edited in is, while it is, as the new `EditCaret`: its `offset` in the
  text (bytes, as `FormulaReference::span` counts) and how many `chars`
  come before it, its `bounds` in the window as last drawn (a line tall),
  and the `surface`, over the cell or in the `FormulaBar`. The new
  `CellEditEvent::CaretMoved` says when it moves, in the text or on the
  screen (once a frame, after the field is laid out, so `bounds` are that
  frame's): an app shows a function's argument hint under the argument
  being typed.
- `DataGrid::set_filtered_rows(ranges, cx)`: the rows a filter is on for
  (for each, its range under the header row), whose numbers the row
  headers show in the accent, as Excel shows them in blue; the rows the
  filter hides stay hidden as any are, so a range per filter is all it
  takes, a million rows or not. The ranges are kept sorted and joined
  (`filtered_rows`, `is_row_filtered`). The numbers read at 4.5:1 on the
  headers in light and dark, and on a picked header. The gallery's budget
  marks its items.
- `DataGrid::set_font_fallbacks(families, cx)` (and `font_fallbacks`): the
  fonts tried, in order, for characters a cell's font lacks, the default's
  or a look's own, over the cell and in the field it is edited in. Until
  told otherwise they are the new `neo_look::CJK_FALLBACKS` (DengXian,
  Microsoft YaHei, PingFang SC, Noto Sans CJK SC and others), so that Han
  characters take their Chinese forms where the system's language is
  another and its own choice may be a Japanese font; an empty list leaves
  it to the system. neo-look had no such list for the interface before.
- A row whose fill eases in under the pointer, for an app's own lists,
  trees, rails, palettes and cards: `HoverRow::new(id, window, cx)`, a
  flexible row as wide as its parent and rounded as neo-ui's rows are, to
  which the app gives its height, padding and children. Its fill eases in
  over `neo_look::FAST` and out again, at once when the look asks for less
  motion, and `hover_state()` gives a `RowHover` (`hovered`, `progress`)
  while the row is built, for what the row shows under the pointer. It
  stands on a `RowSurface`: `Sidebar`, the settings sidebar's colours (as
  `settings::nav_row`), or `Page`, the look's list colours, as a `Select`'s
  rows have; `hover_fill` gives a fill of the app's own, and a background
  the app gave the row stays under the fill. A press shows the selected
  fill, `selected` keeps it, `disabled` quiets its words and takes no
  clicks. `focusable` makes it a Tab stop of its own and `track_focus`
  gives it a list's focus; while the keyboard put the focus there it
  wears the one focus ring on its edge, and Enter and Space press it. A
  screen reader hears one with `on_click` as a button unless `role` says
  otherwise, and hears it selected or disabled; `on_hover` hears the
  pointer too. It takes the place of `hover_progress`, `track_hover` and
  `neo_chrome_row_state`, which are gone (see Removed and Migrating to
  0.3). The gallery's Sections and surfaces page has a list of recent
  files.
- `Appearance::extra_theme_group(title, cards)`: a group of the app's own
  theme cards under the built-in ones (its imported themes, say), under
  its name in a quiet caption, laid out in the built-in cards' columns and
  as wide as they are at any width of the page; a screen reader hears a
  group of that name. Each call adds one, and one with no cards is left
  out. The cards given to `extra_theme_cards` stand among the built-in
  ones, in the same grid, as before. Either takes the place of
  `neo_theme_grid_columns`, which an app's own grid of cards needed to
  match the page, and which is gone (see Removed and Migrating to 0.3).
- `localize_backend_error_kind(raw) -> LocalizedError`: the same text
  `localize_backend_error` gives, with the kind of failure it recognized
  (`BackendErrorKind`: `Timeout`, `ConnectionRefused`, `ConnectionReset`,
  `Dns`, `Tls`, `Proxy`, `NetworkUnreachable`, `RateLimited`,
  `Unauthorized`, `Forbidden`, `HttpNotFound`, `ServerUnavailable`,
  `FileInUse`, `DiskFull`, `PermissionDenied`, `FileNotFound`,
  `CorruptArchive` or `Other`), so that an app can add its own next step,
  such as "try another download source" after a network failure.
  `is_network()`, `is_server()` and `is_file()` sort the kinds into three
  groups. The kind is found even where the locale has no text for it; pass
  the raw message, since a text that is already localized may read as
  `Other`. `localize_backend_error` is unchanged.
- `Menu::items(list)`, `Menu::when(condition, |menu| ..)` and
  `Menu::when_some(option, |menu, value| ..)`: a menu said from the app's
  state (its recent files, a command only some documents have) stays one
  chain. `items` takes anything `Menu::item` takes, in order. GPUI's
  `FluentBuilder` does not reach a `Menu`, which is not an element.
- `SectionHeader::actions(list)`: a group of buttons at the right of a
  section header, in order, after any given with `action`.
- `SettingRow::note_opt(Option<..>)` is public: a setting whose note comes
  and goes keeps one chain, and `None` takes away a note given before.
- `TaskRow` is `Styled`: a width, a margin or any other style given to it
  reaches the row, boxed or not.
- `RibbonGalleryItem::icon(..)`: a gallery choice drawn as an icon over
  its name, as a slide transition's choices are (None, Fade, Push, Wipe …).
  The icon is centered at a large ribbon button's size
  (`neo_look::RIBBON_ICON`), and the name is centered under it in the
  caption size, cut short at the tile's edges; the two together are
  centered top to bottom in the tile, so there is as much room over the
  icon as under the name, also inside the accent edge of the current
  choice. The tile is as tall as the gallery's other tiles and keeps their
  quiet look and the accent edge that marks the current choice, in the row
  and among all the choices, and a screen reader still says the name. An
  item given a `preview` as well draws the preview and not the icon. The
  gallery's Ribbon page has a sample.
- `RibbonGalleryItem::tooltip(text)`: what a gallery tile's tooltip says,
  where a longer text than the choice's name helps, such as which fonts a
  theme uses. Without it the tooltip says the name. A screen reader still
  says the name.
- `Segmented::description(text)`, for the choice added just before it, and
  `Choice::description(text)`: a note on one choice, shown in neo-ui's
  tooltip while the pointer rests on it and read by a screen reader after
  its name, such as the path an interpreter version stands for. A choice
  without one has no tooltip and no description, as before; `description`
  before any choice is added does nothing. The gallery's Segmented page
  shows one.
- `ColourSource` and `ColourPick`, what `ColourMenu::on_pick` is told now
  (see Changed), and `ColourMenu::selected_from(Option<ColourSource>)`:
  which swatch or row is the colour there is, so that only that one is
  ringed or checked, where `selected(colour)` alone rings the colour
  wherever it is shown, among the theme's colours, the standard ones and
  those used lately at once. `ColourSource::Theme { column, row }` is
  `rows[row][column]` of the rows given to `theme` (row 0 the theme's own
  colours, rows 1 on their shades, as `theme_shades` makes them),
  `Standard(place)` and `Recent(place)` the places in those rows, from 0;
  `Automatic` and `NoColour` check their row; `More` is a colour that is
  none of the swatches and marks none. Without it the menu goes by the
  colour, as before; "More colors…" opens on the colour given, or else on
  the one of the swatch said. `ColourPick::new(colour, from)` and
  `with_alpha` make a pick for an app's own tests. The gallery's color menu
  keeps where its fill was picked, and marks only that swatch.

### Changed

- Updated GPUI Kit to 1.2.0 and gpui-fast to 0.1.25. Apps with a direct
  dependency on `gpui-kit` can use the same version and keep their existing
  feature flags.
- What a `Dialog` holds starts a rem under its title, or under the line
  under the title, in every dialog: it stood half a rem under the title and
  right under the line, so a label at the top of a form read as a second
  line of the title. The line (`Dialog::description`) stands 4 pixels under
  the title, as close as in `Confirm` and `Question`, so a dialog of one
  sentence looks the same whichever it is. Content that put room of its own
  over itself can drop it. The gallery's Dialogs page shows a form whose
  fields have labels.
- Every `RibbonGallery` tile shows neo-ui's tooltip while the pointer rests
  anywhere on it, over its preview or icon and over its name alike, in the
  row and among all the choices: the choice's name, which a narrow tile may
  cut short, or the text given with `RibbonGalleryItem::tooltip`. Before,
  a tile had none of its own, and one an app hung on its preview showed
  only over the preview.
- The chat fits a column as narrow as an AI sidebar's (340 pixels): a
  Markdown code block narrower than four times the room its language and
  copy button take beside its first line puts them in a band over the code,
  which keeps the block's whole width (a wider block keeps them beside the
  first line); a person's bubble leaves room on its left for the toolbar of
  its actions, so the toolbar stays in the column; an error's Retry and
  Copy go under its words, at the right, once the words would be narrower
  than 10 rem; the row of tools under a `PromptInput` wraps onto more lines,
  with the send button at the end of the last; and the list of suggestions
  opens no further right than the box's own edge. The gallery has an AI
  sidebar page: a 340-pixel conversation and prompt box beside a document.
- `CellView` has a fourth field, `decoration`: code that writes a
  `CellView { .. }` literal adds `decoration: None` (or
  `..CellView::default()`); `CellView::text`, `number` and the builders are
  unchanged. `GridHit` is `#[non_exhaustive]`, and has `CellButton`: a
  `match` on it needs a `_` arm.
- The name box of a `DataGrid` (`CellEdit::name`, which `FormulaBar` shows)
  shows the active cell once a range is picked, as Excel's does: column D
  picked whole shows "D1" (its active cell, the top row in view), row 5
  "A5", a merge its top-left cell, and the size ("3R × 2C") only while a
  drag is under way. It showed the whole range ("B3:D7", or "D1:D1048576"
  for a column, which the box cut off). An app that wants the range takes
  it from the selection: `a1_range(grid.selection().bounds())`.
- A `Markdown` code block's language and copy button no longer take a row
  of their own over the code: they sit in the corner of its padding, beside
  the first line, as an app's own panel of code puts its copy button, and
  the code starts at the padding. Each line keeps room on its right for
  them, as wide as the widest language in the text, and wraps before them.
  The code is set in the caption size on 1.35 rem lines, as the gallery's
  panels of code are.
- Code takes one set of colours wherever it is shown. neo-look now sets
  the kit's highlight theme, so a `Markdown` code block (with
  `syntax-highlight`) and the kit's code editor colour code as the
  gallery's panels of code do: comments quiet and slanted, strings green,
  numbers orange, keywords (`true`, `false` and `self` among them) violet,
  type names in the accent, and calls (functions, macros, attributes)
  blue; names, operators and punctuation take the text's own colour. In a
  light look each is taken towards the text's colour as far as it needs to
  read at 4.5:1 on a code block, which the gallery's numbers, some of its
  strings and an amber or sky accent did not. Where the accent comes near
  another kind's colour (violet and the keywords, sky or Neo's teal and the
  calls, amber and the numbers, emerald and the strings), that kind takes
  another hue, so that a type never reads as a keyword; with the black and
  white accent, which has no colour, type names take Neo's teal. An app's
  own panel of code can take them from the theme by name, as the gallery
  now does: `theme.highlight_theme.style("keyword")`.
- `ChatMessage`: the actions of a message that is not the newest reply
  (copy, retry, edit) are a small toolbar at its top right, on a surface of
  its own, beside its name, or beside its first line, which keeps room for
  it, or left of a person's bubble. It shows while the pointer is over the
  message or the focus is inside it, as before, and Tab still reaches each
  button, but it takes no room: a message kept the room of its hidden row
  of actions under it, so that the space between messages was uneven. The
  newest reply (`ChatMessage::latest`) keeps its row under it, always in
  sight. Messages are now spaced alike: 1.25 rem over each one from another
  sender, and over each note, 0.25 rem over one that continues a run.
- `Appearance`: light or dark, the size, the language, motion and the
  backdrop stand at the right of their names, as a `SettingRow`'s control
  does on every other settings page, and go under them only on a page
  narrower than 36 rem (`content_width`); the accent and the tone, whose
  choices need the row, are under their names at any width. A backdrop
  with nothing else to choose (plain colour, on a system without Windows
  materials and an app without pictures) is no longer shown as a row with
  one choice. `WIDE_REMS` now decides only whether the backdrop's sliders
  share a row.
- A `Switch` that is off is a light fill inside an outline, with a smaller
  grey thumb, the outline and the thumb in the look's `switch` colour,
  which neo-look keeps at 3:1 against each surface a switch sits on and
  against the switch's own fill over it. It was a solid dark grey, the
  loudest thing in a list's row faded as turned off. On, it is as it was;
  the thumb grows to its full size as it slides.
- A `Slider`'s track, and a `ZoomControl`'s, is the look's quiet grey
  (`theme.skeleton`), the same as a `Progress` bar's track; it was a tint
  of the accent, so a slider and a progress bar on one page showed two
  greys.
- The list a `Select` or a `ComboBox` drops is as wide as its owner, both
  edges with its edges, and wider only when its rows need more room (up to
  24 rem); it was at least 8 rem, standing past a narrower box.
  `Select::menu_width` still sets its width. It shows no scroll bar when
  every option fits.
- `EntityHeader::core_tag` draws its chip with an edge in the border
  colour: its ground all but matched the header's tinted ground, light and
  dark, and it read as text set in a little.
- A `CollapsibleSection`'s header keeps its own width, from the left edge:
  a header drawn as a button was stretched across the section with its
  name in the middle of the row. A header that should fill the row says
  so with `w_full`.
- A `Tooltip` starts 1.625 rem under the pointer, about the height of the
  pointer's arrow, as the system's own tooltips do: 0.75 rem under it, one
  shown for a pointer on a button's middle touched the button's lower
  edge.
- The focus line, a field's edge and every control's ring (`theme.ring`),
  is the accent taken towards the text's colour as little as it needs to
  stand at 3:1 against the page, a card, a popover, the sidebar and title
  bar and the look's tint. It is the accent itself except for the orange
  accent on warm paper in the light mode, where the accent stood at 2.9:1
  on the sidebar.
- `Slider` is drawn by neo-ui over the kit's slider parts, in the same
  shapes and colours, so that its thumb wears neo-ui's focus ring, only
  when the keyboard put the focus there; the pale band that grew round the
  thumb under the pointer is gone. Dragging, the keys and what a screen
  reader hears are as before. The deprecated `slider()`, which was still
  the kit's, is gone (see Removed).
- English text is in American spelling: "Accent color", "Surface color",
  "Neutral gray", "Behavior", "Minimize" and "Maximize", the color menu's
  "Colors", "No color", "More colors…" and its other headings, and the
  gallery's pages and notes. The translation keys and the API's names
  (`ColourPicker`, `colour`) stay as they were, so an app that finds a
  control by its English label in a test reads the new word.
  `check-guardrails.py --strict-en-style` now turns British spellings away
  in the English strings of `crates/*/locales/*.yml`, outside code names.
- neo-ui-mcp's migration guide (`get_migration`, `neo-ui://migration`,
  `skills/neo-ui/references/migration.md` and `llms-full.txt`) carries the
  older releases' "Migrating" tables after the newest one and the
  deprecated items, and the paragraphs under each table, so that code two
  versions behind finds its way; `ai/catalog.json` has them as
  `earlier_migrations` and each table's `notes`.
- One rule says which look picks one of several, in the docs of `Segmented`
  and `Choice` and in the AI guide's patterns: a joined `Segmented` for one
  short value out of two to five short options that fit on one row (light
  or dark, a size); a trough `Segmented` only for switching what is shown
  under it (views, panes); separate buttons that wrap, an apart `Segmented`
  or `Choice`s, for many options or options that may not fit one row
  (colors, a long list of names). The `Appearance` page follows it: light
  or dark, the window background, the interface size, the language and
  motion are now joined rows of choices, where they were separate buttons;
  the accent and the tone stay separate buttons that wrap. The page's
  layout is as before. The gallery's Segmented page shows the three side
  by side with which to use when.
- **Breaking:** `ColourMenu::on_pick` is told a `&ColourPick` (`colour`,
  `alpha` and `from`), where it was told the colour and how opaque it is:
  `from`, a `ColourSource`, says where it was picked, so that an app that
  saves documents keeps a theme colour as the theme's, to change with the
  theme, and any other as the colour it is, though they may look the same
  (in Office's default theme, Accent 4 and the standard orange are both
  FFC000, and a standard orange picked was saved as the theme's); and
  "Automatic" (`ColourSource::Automatic`) and "No color"
  (`ColourSource::NoColour`), both a colour of `None`, are told apart. A
  click, Enter and Space tell the same; OK in the picker behind "More
  colors…" tells `More`, and a colour used lately `Recent(place)`. See
  Migrating to 0.3.
- The gallery's samples speak the gallery's language: their labels,
  titles, messages, table cells and made-up documents come from
  `sample_text` in `gallery.yml`, in English and Chinese, so the English
  gallery no longer shows Chinese content. A sample writes
  `say!("sample_text.<sample>.<what>")`, a gallery-only macro; the code under
  it, and what its copy button copies, shows each call as the string literal
  an app would write (`.title("Rename album")`, `.title("重命名相册")`), and a
  text with values, `say!("…", album = self.album)`, as the `format!` that
  makes it (`format!("Album: {}", self.album)`). The samples' state follows
  too: select options are kept by id, and the budget sheet, the slides and
  the conversations are made again when the language changes, with a name
  renamed by hand left as it is. neo-ui-mcp publishes the samples
  (`ai/catalog.json`, `skills/neo-ui/references/examples.md`,
  `llms-full.txt`) with their English words written out the same way. A
  test keeps Chinese out of a sample's code unless a comment says why.
  `check-guardrails.py --strict-en-style` lets a label capitalize short
  forms (AI, PDF, MB), languages, months, days and a quoted name or title.

### Removed

- **Breaking:** the items deprecated in 0.2.0 that no app still uses (see
  Migrating to 0.2, under 0.2.0, for what takes each one's place):
  - `neo_ui::neo_chrome`'s 0.1 names, its `titlebar`, `channel_pill`,
    `hero`, `layout` and `metrics` paths and the re-exports in them:
    `NeoTitlebarProps`, `NeoTitlebarCallbacks`, `render_neo_titlebar`,
    `NeoTitlebarHistory`, `NeoToggleDarkCallback`, the `NEO_TITLEBAR_*`
    sizes, `ChannelPopoverProps`, `render_channel_popover`,
    `NeoChannelOpenChangeCallback`, `NeoChannelFooterBuilder`,
    `NeoHeroBanner`, `NeoEntityHeader`, `NeoEntityIcon`,
    `NeoStatusIndicator`, `NeoBreadcrumbItem`, `render_neo_hero_banner`,
    `render_neo_entity_header`, `COMPACT_ENTITY_ICON_PX`,
    `render_open_section_header`, `NeoKpiItem`, `render_kpi_strip`,
    `SparklineProps`, `render_sparkline`, `NeoTaskRowProps`,
    `render_neo_task_row`, `NeoTaskStatus`, `render_neo_task_status_icon`,
    `build_neo_task_progress`, `NeoChromeCallback`, `keeps_the_press`,
    `normalize_sparkline_samples` and `sparkline_points`.
  - `neo_ui::neo_settings`'s 0.1 names, its `about` path and the rest of
    its `appearance` and `chrome` paths: `NeoAboutProduct`,
    `NeoAboutActions`, `render_neo_about`, `NeoContact`, `NeoAboutLink`,
    `NeoAboutIcon`, `NeoAboutChannelStyle`, `NeoAboutActionCallback`,
    `NeoAboutCopyObserver`, `NeoAboutSectionWrapper`,
    `fallback_os_summary`, `website_host`, `NeoAppearanceState` (with its
    `backdrop_strength_slider` and `backdrop_blur_slider`),
    `NeoAppearanceCallbacks`, `render_neo_appearance` and its callback
    aliases (`NeoThemeSelectCallback`…), `render_theme_sketch_preview`,
    `NEO_SETTINGS_WIDE_REMS`, `neo_available_backdrop_kinds`,
    `neo_theme_preset_label`, `NeoThemePreset`, `NEO_THEME_CUSTOM_ID`,
    `neo_theme_presets`, `neo_theme_presets_slice`,
    `find_neo_theme_preset`, `active_neo_theme_preset_id`,
    `click_reveal_origin`, `pointer_reveal_origin`, `NeoSettingsSidebar`,
    `render_settings_sidebar`, `NeoSettingsNavItem`, `NeoSettingsHeader`,
    `render_settings_header`, `neo_setting_named`, `neo_setting_row`,
    `neo_setting_stacked`, `neo_chrome_row`, `NEO_SETTINGS_SIDEBAR_WIDTH`,
    `settings_search_placeholder`, `NeoClickCallback` and
    `NeoNavSelectCallback`.
  - `select`, `select_small` and `select_compact` over the kit's
    `SelectState`, and `slider` over its `SliderState`: neo-ui's public
    signatures name no kit type now, and the guardrails' list of shims
    allowed to is empty.
  - `Titlebar::is_dark`, `Dialog::width`, `PageTabs::with_variant` and
    `on_select`, `EmptyState::with_variant`, `ErrorState::with_variant`,
    `LoadErrorState`, and `reveal_centre` and `reveal_clip_bounds` (also at
    `neo_ui::reveal`).
- **Breaking:** the last four deprecated helpers, which no app uses any
  more, and with them the 0.1 paths `neo_ui::neo_chrome` and
  `neo_ui::neo_settings` (and its `chrome` and `appearance` paths), which
  held nothing else: `neo_chrome::hover_progress` and `track_hover` and
  `neo_settings::neo_chrome_row_state`, for which a `HoverRow` keeps its
  own hover and eases its own fill (`hover_state()` gives `hovered` and
  `progress`), and `neo_settings::neo_theme_grid_columns`, for which
  `Appearance::extra_theme_group(title, cards)` and
  `Appearance::extra_theme_cards(cards)` lay an app's own theme cards out
  in the built-in cards' columns. Migrating to 0.3 has the calls side by
  side. neo-ui has no deprecated item left.

### Fixed

- Tab and Shift+Tab still reach each option in `Segmented` on GPUI Kit
  1.2, including the custom accent and tone on the Appearance page.
- A large `RibbonButton` and a large `RibbonSplitButton` side by side put
  their icons on one line and their names on another, as an icon tile of a
  `RibbonGallery` does: the icon and the name stand as one in the middle of
  the ribbon's body, where a large button had its icon at the top and a
  large split button its icon in the middle of its upper part and its name
  at the bottom. A split button's body now ends between its icon and its
  name, so what lights up on hover is as tall in both.
- Turning a mouse's wheel over a `DataGrid` crashed the app while motion
  was on (`Motion::Full`, the default, unless the system asks for reduced
  motion). The eased scroll asked for its next frame from the wheel's
  handler, and gpui panics when a frame is asked for outside drawing. The
  grid now asks for each frame of the easing as it paints: a notch still
  glides down over several frames and asks for none once it is there, and
  a touchpad's pixels still move it at once. In 0.2.0 any scroll that comes
  as lines or pages crashed it: a wheel mouse on Windows, Wayland and
  macOS, and a wheel mouse or a touchpad on X11.
- A field with the focus (`Input`, `Textarea`, `SearchField`, `Select`,
  `ComboBox` and the fields built on them, such as a `DataGrid`'s name box,
  and the title bar's search) showed two edges: its border turned the
  accent, and the kit's focus ring, a band of the accent at half strength,
  went round it outside. It now shows one: its border turns the accent and
  is 2 px thick (`neo_look::FOCUS_EDGE`, new), drawn inward so that the
  text does not move, fading in and out with the border, whether the mouse
  or the keyboard put the focus there. The edge reads at 3:1 or more on the
  page, a card and a popover in every look; a border the app coloured,
  such as a field's error, keeps its colour. Buttons, switches and the
  other controls without a border of their own keep their ring.
- A `ColourPicker` in a row that gave it no width shrank to its content: a
  sliver with a narrow plane, its ready colours squeezed to dots and its
  hex field cut to "3DD5". It is now 14 rem wide at least
  (`neo_look::COLOUR_PICKER_MIN`, new), whatever the row gives it.
- In a `FormulaBar`, one line of the formula sat a few pixels higher than
  the name in the name box and ✗ ✓ fx beside it. Each part of the bar is
  now as tall as the name box at least and centres what it holds, so they
  share a line; an expanded bar still keeps its lines at the top.
- In `Markdown`, inline code's tinted box covered only the lower half of
  the letters with some fonts: it was placed by the capitals' height. It
  now spans the line's ascent and descent. A table's header row (and any
  table the kit draws) took the kit's neutral grey, darker than the rows
  in a dark look; it now takes the look's tint, as a list's header does
  (`table_head` is `muted`, its words `muted_foreground`).
- A search box's magnifier had three sizes: a `SearchField`'s, the
  settings sidebar's (smaller) and the title bar's. The settings sidebar
  now draws the `SearchField`'s (`neo_look::FIELD_ICON`, new).
- A `ThumbnailList` framed a chosen thumbnail in the interface's accent, on
  the picture's own edge: in a dark look, whose accent is pale (white with
  the mono accent), that frame hardly showed on a white slide, or not at
  all. A chosen one is now framed as PowerPoint frames a chosen
  slide, a little way out from its edge, with the pane showing between the
  frame and the picture: the frame is the accent kept at 3:1 or more
  against the window's ground, a sidebar and a card, and the strip of pane
  inside it stands out from a white slide in a dark look, as the frame does
  from a dark slide and, in a light look, from a white one (3:1 or more in
  every look). The frame takes no room, so choosing no longer shifts the
  picture by a pixel. The one under the pointer is framed in grey, and the
  current one, while the keyboard has the list, is ringed whole, its number
  too, by the one focus line on its edge, instead of with a ring round the
  picture that ran into the frame.
  The gallery's decks open on their second slide.
- A `DataGrid` on white paper (`GridPaper::Document`) in a dark look drew
  its selection in the dark interface's accent, nearly white, so that the
  outline and the tint did not show. On white paper they now take the
  accent of the look's light mode (`neo_look::light_primary`, new), kept at
  3:1 or more against the paper; the headers keep the interface's accent.
- A `DataGrid` merge across the freeze line (frozen rows, frozen columns or
  both) is drawn by every pane it reaches, as Excel draws it: each pane
  draws its part of the fill or paper over the gridlines, the borders that
  fall in it and the text, laid out against the whole merge and clipped to
  the pane, so that the parts meet as one cell while nothing is scrolled
  and come apart with the scroll. Only the pane of its top left drew it:
  the gallery's title across A1:F1 showed cut off in column A, over
  B1:F1's gridlines. The cells under it are still not asked of the
  delegate, its top left once a frame, and a screen reader still hears one
  cell. A merge's text is laid out against the whole merge, not only the
  part near the view, and every pane places the selection, the copied
  range's marquee, the fill handle's reach and a formula's references at
  its own scroll, so that the frozen panes no longer show a side of a
  range scrolled away.
- A `ChatMessage` error's mark and words sat a few pixels above the middle
  of Retry beside them. Its first line now sits on Retry's middle, the mark
  with it; more lines run on under it.
- A switch that is off, a `Skeleton` and a `Progress` bar's track were all
  but lost on the page: the off track (`theme.switch`, the look's `input`)
  stood at about 1.2:1 against it, the skeleton (`theme.skeleton`, the
  look's `muted`) at about 1.1:1, and the track (`muted`) too. An off track
  now stands at 3:1 or more against the page, a card, a popover, the
  sidebar and the look's tint in every look: the text's colour over the
  page, as little of it as does that. A skeleton and a progress bar's track
  are the text's colour at 17% over whatever they sit on, 1.4:1 or more on
  the page and a card.
- A `MenuItem` with a description under it drew its icon on the middle of
  its two lines. The icon now sits on the label's line, as every other
  item's does.
- A key cap (`kbd`) has a thin edge in the border colour, so it still reads as
  a cap inside a search field or on a tinted panel, whose fill was the cap's
  own in dark looks: the `/` of a `SearchField` read as part of its counts.
- A control the keyboard put the focus on showed two rings, as fields did
  before: its edge turned the accent and the kit's band of the accent at
  half strength went round it outside (a `Button` of any look, `Switch`,
  `Checkbox`, `Segmented` and `Choice`, `Slider`, `ZoomControl`'s thumb,
  `ColourPicker`'s thumbs and ready colours, `ColourSwatches`,
  `ColourMenu`'s rows, the appearance panel's theme cards, `EntityHeader`'s
  crumbs, the title bar's channel pill, a `ThumbnailList`'s current
  thumbnail). Each now shows one line of the focus line's colour, as thick
  as a field's edge (`neo_look::FOCUS_EDGE`): on its own edge, grown inward,
  for a control with a border of its own (an outline button, a `Choice`, a
  choice of a `Segmented` that is not a `trough`, a `ColourMenu`'s
  row) and, for one without, `neo_look::FOCUS_GAP` (new, 2 px) off its
  edge, so that a primary button's fill and the line have the surface
  between them. A click still shows none. The tabs, the settings sidebar's
  rows and the caption buttons already drew one line on their edge and
  keep it. A kit control in an app shows its accent edge without the band
  (`theme.focus_ring` is off).
- A `ThumbnailList` the keyboard put the focus on showed nothing while no
  thumbnail was current. Its first thumbnail now shows the focus, the one
  an arrow key makes current.
- The chosen theme card of the appearance panel had a thin accent edge
  with a pale band of the accent inside it. It now has one edge of the
  accent, 2 px thick.
- One control shows one line of the accent, never two side by side. A
  `ThumbnailList`'s chosen and focused slide wore its frame and a ring round
  the whole thumbnail, number and all: the frame is now the only mark,
  2 px while the list has the focus and 1 px while it has not, and the
  current one that is not chosen wears it in the focus line's colour while
  the keyboard has the list. A chosen theme card with the keyboard's focus
  showed its accent edge and the focus ring 2 px outside it: it now shows
  the ring alone, the check mark saying it is chosen. A `ColourPicker`'s
  thumbs showed their white rim, a dark hair and the focus ring off both:
  the focus line now takes the hair's place, just outside the rim. An
  empty `Checkbox` and a trough `Segmented`'s chosen segment showed their
  faint border inside a ring off their edge: the ring is now on the
  border's own place, as an outline button's is (a ticked check box, filled,
  keeps it off its edge, as a primary button does). A `Split` divider's
  focus was a hollow capsule round its band: it is now its bar, solid.
- The rows of the list a `Select` or a `ComboBox` drops were only as wide
  as their words: the highlight and the check stopped short, and a click on
  the rest of a row did nothing. Each row fills the list.
- Text in a frozen column of a `DataGrid` stopped at the freeze line, empty
  cells past it and the sheet not scrolled sideways. While the columns past
  the freeze are scrolled to their start it runs on over them, as Excel's
  does, each pane drawing its part from where the cell is; scrolled on, it
  stops at the line as before.
- The field a `DataGrid` cell is edited in wrapped a formula to a second
  line a little before its end: it was made as wide as the text and 6 px,
  but the kit's text field keeps 10 px at its right for the caret and wraps
  short of it, and its border took 2 px more. The field now takes the
  caret's room and its frame on top of the text, so a text that fits on one
  line stays on one at every zoom; as before, it grows right over the next
  cells and wraps only at the grid's right edge (or keeps the cell's width
  in a cell that wraps).
- The Gallery's release packages carry `THIRD-PARTY-NOTICES.md` beside
  `LICENSE`: the copyright notices and licence texts of the crates built
  into the program, and of the icons, syntax definitions and FreeType code
  some of them bundle, which their licences ask to go with every copy.
  `scripts/third-party-notices.sh` writes it with cargo-about, CI fails when
  it is out of date, and so does the release before it packages. The macOS
  package also lacked `LICENSE` (it was left beside the app, outside the
  zip); both files are now inside the app, in `Contents/Resources`.
- The kit's code editor kept its own neutral surfaces in every look: a
  pure white ground in a light look and a neutral black one in a dark look,
  its line numbers' column on the same, and a neutral gray current line, so
  beside the page's tinted colors it showed as a strip. neo-look now sets
  the editor's colors in the highlight theme as well: its ground and text
  are the page's (`background`, `foreground`), its current line the page's
  quiet tint (`muted`, a little apart from the ground: 1.07:1 to 1.23:1),
  and its line numbers the quiet text (`muted_foreground`, 5.6:1 or more on
  the ground), the current line's number in the text's own color.
- On an `About` page a contact's number stretched across the row, so its
  copy button stood at the row's far end, a hundred pixels and more from
  the number, and the two did not read as a pair. The number is now as wide
  as its text and its copy button follows it after a small gap, on the same
  line; the contacts' names stay where they were, lined up in their column.
- A `RibbonGallery` showed the first `visible` choices in its row whatever
  was current, so a current choice further along, such as one picked under
  "more", was not in the row and nothing there was marked. The row now shows
  the run of `visible` choices that holds the current one, as Word's
  gallery does: with four to a row and the tenth of twelve current, the
  ninth to the twelfth. When the current choice is in a last run that is
  shorter, the row shows the last `visible` choices, so that it stays full
  and as wide as before and nothing beside it moves when a choice is
  picked. With no choice current, or one in the first run, the row is as
  before, and "more" still shows all the choices.
- A `Select`, a `ComboBox` or a dropdown `Menu` opened near the bottom of
  the window could cover what it drops from, so the value it shows could
  not be seen: a menu with no room under its button was pushed up over it,
  and a list too tall for either side of its select or box was pushed back
  into the window over it. Each now opens under what it drops from while it
  fits there; over it, the same small gap away, when it fits there instead;
  and otherwise on the side with more room, cut short to fit there and
  scrolling. It never covers what it drops from. A menu that a `Bottom`
  anchor opens over its button turns under it the same way when there is
  no room above, and a menu is on its side from the first frame it is
  drawn. A list that opens over its select slides in towards it from above.

### Migrating to 0.3

Everything 0.2 code changes for 0.3: what stops it from building, and
then, marked "(builds)", what builds as before but now looks or behaves
otherwise, with what an app that worked round the old way drops. Code
still on a 0.1 name follows "Migrating to 0.2", under 0.2.0, first.

| 0.2 | 0.3 |
|---|---|
| `let (progress, hovered) = neo_chrome::hover_progress(&id, window, cx);`, then `neo_chrome::track_hover(row, hovered)` (removed) | `let row = HoverRow::new(id, window, cx);` and `row.hover_state().progress`; the row keeps its own hover (`.on_hover(f)` to hear it too), and eases its own fill (`.surface(RowSurface::Page)` or `.hover_fill(colour)` for another one) |
| `let (row, hovered, progress) = neo_settings::neo_chrome_row_state(id, active, window, cx);` (removed) | `let row = HoverRow::new(id, window, cx).selected(active);` and `let RowHover { hovered, progress } = row.hover_state();`; `.on_click(f)` makes it a button with the pointer's hand, `.focusable()` a Tab stop |
| `div().grid().grid_cols(neo_settings::neo_theme_grid_columns(content_width, rem))` round the app's own theme cards (removed) | `Appearance::extra_theme_group(title, cards)` for a group of their own under the built-in cards, or `Appearance::extra_theme_cards(cards)` among them: both in the built-in cards' columns; give the cards no width |
| `ColourMenu::new(id).selected(colour).on_pick(\|colour, alpha, window, cx\| ..)`, told an `Option<Hex>` and an `Option<f32>` (changed) | `.on_pick(\|pick: &ColourPick, window, cx\| ..)` with `pick.colour`, `pick.alpha` and `pick.from`: keep a pick from `ColourSource::Theme { column, row }` as the theme's colour at `rows[row][column]` of the rows given to `theme`, and any other as `pick.colour`; `ColourSource::Automatic` and `ColourSource::NoColour` tell the two rows apart. To mark only the swatch there is, add `.selected_from(Some(source))` beside `.selected(colour)`; a `match` on `ColourSource` needs a `_` arm |
| `select(&state)`, `select_small(&state, cx)`, `select_compact(&state, cx)` over `SelectState`, heard through `SelectEvent::Confirm` (removed) | `Select::new(id, options).selected(value).on_change(\|value: &V, ..\|)`, with `.size(SelectSize::Small)` or `.size(SelectSize::Compact)` |
| `slider(&state)` over `SliderState`, heard through `SliderEvent` (removed) | `Slider::new(id, value).range(least, most).step(step).on_change(\|value: &f32, ..\|)` |
| `.with_variant(..)` of `PageTabs`, `EmptyState` and `ErrorState`; `PageTabs::on_select(\|ix: usize, ..\|)` (removed) | `.variant(..)`; `PageTabs::on_click(\|ix: &usize, window, cx\| ..)` |
| `LoadErrorState::new(title)`, `Dialog::width(w)`, `Titlebar::is_dark(dark)` (removed) | `ErrorState::new(title)`, `Dialog::w(w)`; drop `.is_dark(..)`, as the bar reads the theme |
| `reveal_centre(..)`, `reveal_clip_bounds(..)` (removed) | nothing: the theme reveal works out its circle itself |
| any other 0.1 name under `neo_chrome` or `neo_settings` (`render_neo_titlebar`, `NeoAboutProduct`, `render_neo_appearance` and the rest; removed) | what "Migrating to 0.2", under 0.2.0, gives for it, which builds on 0.3 as well |
| `CellView { text, kind, look }` written out (a new field) | add `decoration: None`, or end the literal with `..CellView::default()`; `CellView::text(..)`, `number(..)` and the builders are unchanged |
| a `match` on `GridHit` that names every variant (now `#[non_exhaustive]`, with `CellButton`) | add a `_ => ..` arm; `GridHit::CellButton(cell)` is a press on a cell's own button, such as a filter's |
| `use neo_ui::neo_chrome::..` or `use neo_ui::neo_settings::..` for anything (the modules are gone) | the names in the rows above, at the crate's root (`neo_ui::HoverRow`, `neo_ui::settings::Appearance`) |
| a `Dialog`'s content putting room over itself to clear the title, such as a `pt_3()` on a form's first row (builds) | nothing: what a dialog holds starts a rem under its title, or under the line under it, and that line stands 4 pixels under the title |
| a test that finds a control by its English label, such as "Accent colour" or "More colours…" (builds) | the American word: "Accent color", "Behavior", "No color", "More colors…"; the translation keys are unchanged |
| `CellEdit::name()`, the name box's text, read as the range picked ("D1:D1048576" for column D) (builds) | it is the active cell now ("D1"); take the range from the selection: `a1_range(grid.selection().bounds())` |
| rows of an app's own on the appearance page that pick one short value with separate buttons (builds) | `Segmented::new(id).joined()`, as the page's light or dark, size, language, motion and backdrop are now; the rule is in `Segmented`'s docs |
| a `Select`, `ComboBox` or dropdown trigger moved up to keep its list off the window's foot (builds) | put it back: the list opens over what it drops from when there is no room under it, and never covers it |
| padding that lines a large `RibbonButton` up with a large `RibbonSplitButton` (builds) | nothing: their icons stand on one line and their names on another |
| a `RibbonGalleryItem::preview` that only draws a centered icon, with a tooltip hung on it (builds) | `RibbonGalleryItem::icon(icon)`, centered both ways, and `.tooltip(text)` for a tip longer than the name; every tile has one over its whole face, and the row shows the run that holds the current choice |
| `ColourMenu::selected(colour)` for a colour that is both a theme colour and a standard one (builds) | keep the pick's `ColourSource` with the colour and give it back with `.selected_from(..)`, which rings that swatch alone; save a `Theme { column, row }` pick as the theme's colour and any other as the colour it is |

## [0.2.0] - 2026-12-22

### Added

- A ribbon (`neo_ui::ribbon`): groups up to three rows high, split buttons,
  a panel that closes after a command, a backstage for the File tab and a
  slot for quick commands in the title bar.
- A title bar for a window with no sidebar or history.
- Controls of neo-ui's own: `Toast`, `Dialog`, `Spinner`, `Skeleton`, menus
  (split-button menus and `PointMenu`, a menu at a point), tooltips,
  popovers and `Question`; the gallery has a page for each.
- Screen-reader names for the window chrome, page tabs, progress bars, text
  fields, selects, sliders, settings tabs and the save bar;
  `Button::accessibility_expanded` and `Button::autofocus`.
- `SsrfResolver` in neo-media, for apps that build their own HTTP client.
- Keyboard access: the settings sidebar, theme cards and own accent and
  tone, the title bar's search and window buttons, breadcrumbs, quick-pick
  colours and segmented choices (arrow keys) can be reached and used from
  the keyboard; Escape closes a ribbon panel shown for the moment and a
  folded group; tabs the keyboard moves to scroll into view.
  `Choice::on_click`.
- `build_linux_protocol_desktop_entry_with_categories` and
  `ensure_url_protocol_registered_with_categories` in neo-desktop.
- `neo_ui::prelude`, to import beside `gpui_kit::*`: the menu and
  smooth-scroll traits, `Selectable`, `ActiveTheme`, `StyledExt`,
  `TypeScale`, `FluentBuilder`, `h_flex`, `v_flex`, `Icon`, `IconName` and
  the common controls (`Menu` and `MenuItem` stay out: GPUI's own app menus
  have those names).
- Modules that group the root's items by use: `neo_ui::menu` (with the
  kit's `Side`), `icon` (`Icon`, `IconName`), `input` (with the kit's
  `InputState`, `TextareaState`, `InputEvent`, `Position` and
  `InputEditorStyle`), `motion` (with the kit's `TransitionId` and
  `Interpolate`), `reveal`, `scroll`, `shortcut` and `focus`; and
  `neo_ui::Selectable`. Every item stays at the root as well.
- `Toast::show(window, cx)` and `Toast::dismiss(key, window, cx)`, and
  `Dialog::close(window, cx)`, which closes the dialog on top: neither
  needs the kit's `WindowExt` (`push_notification`, `close_dialog`) any
  more. The gallery's samples use them.
- `neo_ui::chrome`, the window's chrome under its 0.2 names (see Changed),
  with `chrome::window_options()` and `chrome::titlebar_options()` for a
  window that draws its own title bar, in place of the kit's
  `TitleBar::window_options()` and `TitleBar::title_bar_options()` (the
  same options).
- `Button::caret()`, the arrow that says a button opens a menu or a
  popover, and `CopyButton::new(id, value)`, which copies `value` and shows
  "Copied" for a moment, as the About page's copy buttons do (they share
  that code now). The gallery's button page shows both.
- `Field::control(control)`: the control the field's label is for, which a
  screen reader then calls by the label unless it has a name of its own
  (the first of two, as on the web); it looks as `child` does. Neo-ui's
  `Input`, `Textarea`, `SearchField`, `Select`, `ComboBox`, `Slider`,
  `Switch` and `Checkbox` take it (`FieldControl`). The gallery's field
  samples use it in place of a second `accessibility_label`.
- `Field::new()`, `FieldSet::new(legend)` and `Tag::new()` (a secondary
  tag), beside `field()`, `field_set(legend)` and `Tag::secondary()`; and
  `Input::plain()`, a field with no frame of its own that takes its text
  style from what holds it, for text edited in place.
- `RevealOrigin::from_click(&ClickEvent)` and
  `RevealOrigin::from_pointer(&Window)`: the origin itself, where
  `click_reveal_origin` and `pointer_reveal_origin` give its point (they
  stay, and now call these).
- Constructors for neo-desktop's configuration: `AppIdentity::new(app_id,
  slug, display_name)` and its `with_*` setters, all `const fn`;
  `CrashConfig::with_dialog_title` and `with_log_path`;
  `DesktopShortcutSpec::new(id, display_name, exe_path)` and its `with_*`
  setters. An empty `single_instance_mutex` or `ipc_socket_name` now
  stands for a name made from the identity (`Local\<app_id>.SingleInstance`,
  `<slug>.sock`; `AppIdentity::single_instance_mutex_name` and
  `ipc_socket_filename`), where it used to be taken as it was: a mutex
  with an empty name and a socket path with no file name.
- `ThemePreset::new(id, i18n_key, mode, accent, tone, roundness)` and
  `ThemePreset::custom(id, i18n_key)`, both `const fn`, for an app's own
  theme catalog; `DEFAULT_THEME_PRESETS` is built with them.
- Setters for the configuration that had none: `UrlPolicy::with_allow_http`,
  `with_allow_non_standard_ports`, `with_allow_public_ip_literals` and
  `with_max_url_len`; `ImageDecodeLimits::with_max_input_bytes`,
  `with_max_width`, `with_max_height` and `with_max_alloc_bytes` (all
  `const fn`); `EventBatch::new(events)` and `with_dropped_since_last(n)`,
  to hand a batch handler a batch in a test; `NeoThemeDocument::new(name,
  spec)`; and `IpcPayload::copydata_tag()`, `copydata_bytes()` and
  `unix_line()`.
- `NeoContact::new(id, label, value)`, with `copy_tip` ("Copy" until set),
  and `NeoAboutLink::new(id, label, url)`; the gallery's About sample uses
  the second.
- `scripts/check-guardrails.py --strict-en-style` (part of `--all-strict`):
  the English of every locale file is in British spelling, and a label in
  sentence case, but for names, keys and products.
- `scripts/check-guardrails.py --strict-no-kit-in-api` (part of
  `--all-strict`): a new public item of neo-ui names none of the kit's
  component state or event types (`SelectState`, `SliderValue`,
  `IndexPath`…); the signatures that still do are listed until the API
  unification takes them out.
- neo-look: `ZOOM_SLIDER`, `LIST_MENU_MAX` and `TYPEAHEAD_RESET`.
- `ZoomControl`, the zoom of a document window's status bar: minus, a
  slider with 100% in its middle (`zoom_to_fraction`, `fraction_to_zoom`),
  plus, and the level, which drops presets and fits; a fit button as in
  PowerPoint; a drag near the middle lands on the centre. The slider says its
  value as "120%" to a screen reader. On the gallery's Zoom page.
- `Select<V>`, a select of the owner's own options (`SelectOption`: a
  value, a label, a hint, disabled, a preview drawn in place of the label),
  kept by the owner (`selected`, `shown_text` for a value none of them is,
  `on_change`), in three sizes (`SelectSize`), searchable or not. Typing a
  choice's name goes to it, as a native select does: closed, it picks it;
  open, it moves the keys to it until Enter. Its list is a list box of
  options a screen reader reads with where each stands.
- `ComboBox`, a field that takes a value of its own or one of its
  suggestions (`ComboFilter`), committed on Enter, a pick or leaving the
  field; a commit the owner refuses keeps the text and says why. `numeric`
  selects the text on focus and steps the suggestions with Up and Down, for
  a font size box. On the gallery's new Combo box page; the Select page
  shows `Select<V>` too.
- `Slider::new(id, value)`, a slider of a value its owner keeps (`range`,
  `step`, `disabled`, `accessibility_label`, `on_change(&f32)`), as
  `Select<V>` keeps its choice: the kit's slider state is kept under its id.
  The gallery's slider samples use it.
- `neo_ui::select` and `neo_ui::slider`, modules for the select, the combo
  box and the slider (the root keeps them all).
- `DialogHandle`, what `Dialog::open` returns: `close(window, cx)` closes
  that dialog, on top or under others.
- `PopoverPanel`, handed to `Popover::content`: `dismiss(window, cx)` closes
  the panel as Escape does.
- `ContextMenuArea`, what `context_menu` returns (see Changed).
- `on_backdrop_strength_change` and `on_backdrop_blur_change` (`&u8`) on
  the Appearance page: it draws the backdrop sliders itself, at the
  strength and blur it is given.
- `ColourPicker::with_alpha(alpha)`: a strip for how opaque the colour is,
  over a chequered ground, and a field for it in per cent; the hex field
  takes eight digits (`RRGGBBAA`). `alpha()`, `show_alpha` and the
  `AlphaPicked` event. The plane and the strips take the keys as sliders
  do (arrows, Shift for ten, Page Up and Page Down, Home and End) and say
  their values to a screen reader ("Saturation 75%, brightness 80%").
- `ColourSwatches`, a grid of ready colours: one stop for Tab, the arrow
  keys in two directions, Enter or Space to pick; a radio group to a
  screen reader, each swatch called by its name.
- `ColourMenu`, what an Office colour button drops: automatic, the theme's
  colours and their shades (`theme_shades`, Office's rule), the standard
  colours, those used lately (`ColourMenu::remember`), none, and "More
  colours…", a picker in a popover with OK and Cancel. The arrow keys go on
  from one part to the next in the same column.
- neo-look: `SWATCH`, `SWATCH_GAP`, `CHECKER`, `checker_inks`,
  `standard_colours` and `theme_colours` (Office's standard colours and
  default theme).
- `SheetTabs`, the row of a workbook's sheet tabs (`SheetTab`: the owner's
  key, a name, a colour), known by keys rather than places: open, add,
  rename in place (`renaming`, `on_rename`, whose `Err` stays in the field),
  reorder by a drag or Ctrl+Shift+Left and Right (`on_reorder` with the key
  to go before, `None` for the end), Delete, and a menu per tab
  (`context_menu`, on a right click or Shift+F10). The active tab scrolls
  into view; buttons scroll the row by a tab, the wheel scrolls it
  sideways, and a menu lists every sheet. A tab list of tabs to a screen
  reader, which hears where a moved tab went. neo-look: `SHEET_TAB`,
  `SHEET_TAB_MIN`. On the gallery's new Sheet tabs page.
- `ThumbnailList<D: ThumbnailDelegate>`, a list of thumbnails as
  PowerPoint's pane of slides or a viewer's strip of pages
  (`ThumbnailAxis`): the delegate gives the count, a key that stays with
  each one, their shape, what each shows (asked only of those in view), a
  label, a number and whether it is dimmed. It keeps the chosen ones by key
  (`selection`, `set_selection`, `scroll_to`, `refresh`) and emits
  `ThumbnailEvent`s: `SelectionChanged`, `Activated` (a double click),
  `Reorder { keys, before }` (a drag of one or of all chosen, or Ctrl+Up
  and Ctrl+Down, with Shift to the ends), `Delete`, `Insert { after }`
  (Enter) and `ContextMenu` (a right click or Shift+F10). Clicks choose
  one, Ctrl+click adds or takes away, Shift a run; the list scrolls on its
  own while a drag nears an end. A multi-selectable list box to a screen
  reader. neo-look: `THUMB_GAP`, `THUMB_NUMBER`. On the gallery's new
  Thumbnails page.
- `neo_ui::grid::DataGrid<D: GridDelegate>`, a spreadsheet's grid of cells
  as Excel draws one: up to 1,048,576 rows by 16,384
  columns (`AxisSizes`: one size for all but the few set, positions in
  `f64`, exact past 2^24 px; 0 hides a line), frozen rows and columns,
  merges, zoom, gridlines, headers, `GridPaper` (white paper in a dark
  theme too) and a copied range's marquee. One element paints it and asks
  the delegate only for the cells in view (`CellView`: text, `CellKind`,
  `CellLook` with font, fill, alignment, wrap and `CellBorders`), with
  Excel's text rules: numbers right, text left, logical values and errors
  centred, text running on over empty neighbours, `#`s for a number too
  wide. Excel's keys (arrows over hidden lines and out of merges, Shift,
  Ctrl+arrows to the data's edge through `GridDelegate::data_edge`, Tab
  and Enter round a selection, Home, Ctrl+Home past frozen panes, Ctrl+End,
  Page Up and Down, Alt+Page Up and Down, Ctrl+Space, Shift+Space, Ctrl+A,
  Delete, Shift+F10); clicks, Shift and Ctrl clicks, drags that scroll at
  the edges both ways, the headers and the corner; header edges dragged to
  resize and double-clicked to fit; the wheel eased, Shift+wheel sideways,
  Ctrl+wheel to zoom. `GridSelection` (ranges, active cell, anchor),
  `GridEvent` (`SelectionChanged`, `ColumnsResized`, `RowsResized`,
  `ContextMenu`, `ZoomBy`), `view_state` and `restore` per sheet,
  `hit_test`, `cell_bounds`, `a1_column`, `a1_cell`, `a1_range`. A grid to
  a screen reader, with its counts, the active cell, the cells and headers
  in view and what is selected. neo-look: `GRID_HEADER`. On the gallery's
  new Grid page.
- Editing in a `DataGrid`'s cells, as in Excel: typing replaces a cell
  (Enter mode: the arrows keep the text and move), F2 or a double click
  edits it (Edit mode: the arrows move the caret; F2 switches), Backspace
  edits it from nothing. Enter, Shift+Enter, Tab and Shift+Tab keep the
  text through `GridDelegate::commit` (`CellCommit`) and move, Enter after
  a run of Tabs going back to where they began; Ctrl+Enter keeps it in
  every selected cell (`to_selection`, `ranges`); a click elsewhere keeps
  it; Escape lets it go; Alt+Enter breaks the line. A commit the delegate
  refuses stays in the field, its message said as an alert. The first
  character an input method composes starts editing and goes on in the
  field. A grid only read, and a cell `is_editable` refuses, are not
  edited. In a formula, an arrow or a click after an operator points at a
  cell and puts in its `reference_text` (Point mode; Shift and a drag
  stretch it); the references `formula_references` finds are outlined on
  the sheet in their colours; the `function_names` that start with the
  word being typed are offered under the field (Up and Down, Tab to put
  one in). `CellEdit` (with `EditMode`, `EditSurface`, `CellEditEvent`),
  `DataGrid::edit`, `begin_edit`, `cancel_edit`, `commit_edit`.
- `neo_ui::grid::FormulaBar`, sharing a grid's `CellEdit`: the name box (a
  `ComboBox` showing "B3", "B3:D7" or "3R × 2C" while a range is dragged;
  `on_go_to`, `names`), ✗ and ✓, fx (`on_insert_function`) and the
  formula field, one field at a time that moves between the bar and the
  cell with its text and caret; `expanded` and `on_expand_change`
  (Ctrl+Shift+U). A toolbar to a screen reader, its field 编辑栏 and its
  box 名称框. neo-look: `NAME_BOX`, `FORMULA_BAR_LINES`.
- Ctrl+C, Ctrl+X and Ctrl+V in a grid call the delegate's `copy` and
  `paste` and outline what was copied until Escape; `grid::tsv::encode`
  and `decode` write and read Excel's clipboard text (quotes, tabs, line
  breaks, CRLF). The gallery's Grid page edits its sheet, with a formula
  bar, and copies and pastes.
- A `ComboBox` with no suggestions has no arrow.
- neo-ui for AI coding assistants. `neo-ui-mcp`, an MCP server over stdio
  (the official Rust SDK, `rmcp`): `list_components`, `get_component`,
  `get_example`, `search`, `get_theme_tokens`, `get_guide` and
  `get_migration`, and the same content as `neo-ui://` resources, answered
  from a catalog built into the binary, offline and read-only. The Agent
  Skill `skills/neo-ui/`, and `llms.txt` and `llms-full.txt`. All of them
  are generated from the source (the public API, the gallery's samples,
  neo-look's tokens, the guides in `ai/guides/` and the migration table
  below) by `cargo run -p neo-ui-mcp -- generate`, and CI fails when they
  are stale (`generate --check`); `crates/ui/tests/ai_guides.rs` compiles
  every snippet the guides show and runs the testing and data grid guides'
  code. A trait's page says which methods an implementation must write and
  which have a default. Seven guides: getting started (with the Rust and the
  toolchain to build with), patterns, i18n, accessibility, testing, common
  mistakes and the data grid. `AGENTS.md`, for agents working on neo-ui.
- `scripts/check-guardrails.py --strict-skills` (part of `--all-strict`): an
  Agent Skill's frontmatter follows the Agent Skills format, its page stays
  under 500 lines, and every file it links to exists.
- Search aliases: `SelectOption::search_aliases(["SimSun", "Song"])` lets a
  searchable `Select` find an option by other names than its label, and
  `ComboBox::search_aliases(aliases)` (one list per suggestion, in their
  order) does the same for its suggestions as the user types. An alias
  filters and marks the list but is never shown or read out; a combo box
  commits the suggestion's own text, and typing a name into a select that is
  not searchable still goes by the labels. The gallery's font list finds 宋体,
  黑体 and 楷体 by their English names.

### Changed

- GPUI Kit 1.1.0 and gpui-fast 0.1.24; the patched gpui-fast-windows copy is
  gone.
- neo-ui is dual-licensed: GPL-3.0-only or a commercial license.
- A theme file with an unknown `mode` now opens as Light, the default, not
  Dark.
- `IpcPayload::new` and `IpcPayload::with_unix_line` refuse a line with a
  line break or another control character in it (they return `None`).
- The startup crash dialog speaks the app's language (`common.crash.*`)
  instead of showing Chinese and English together.
  `CrashConfig::for_identity` leaves `dialog_title` empty, which stands for
  the localized title; a title an app sets is used for a failed start only.
  On Windows the dialog runs on a thread of its own, so a panic on the UI
  thread does not have its windows handle messages while the box is open.
  A panic after startup is logged as `PANIC`, not `STARTUP_PANIC`.
- **Breaking:** neo-winres's defaults name no product of its own. Without
  `with_company_name`, CompanyName is the building package's authors (the
  names in its `authors`, without their emails, joined with ", "), where
  it was "NeoMC"; without `with_legal_copyright`, LegalCopyright is
  "Copyright (C) " and those names, where it was "Copyright (C) 2026
  EggFine". A package that lists no authors gets both empty, so an app
  that relied on the old defaults sets the two itself. The release channel
  is read from `NEO_RELEASE_CHANNEL` (`DEFAULT_CHANNEL_ENV_VAR`), where it
  was `NEOCRAFT_RELEASE_CHANNEL`; that name (`LEGACY_CHANNEL_ENV_VAR`) is
  still read when the new one is unset or blank, with a build warning, and
  only while the config keeps the default variable.
- Linux `.desktop` files carry the categories the app gives, and none by
  default, instead of `Game`.
- An unnamed `TokioBridge` keeps Tokio's own thread names.
- **Breaking:** `common.about.website` is gone from neo-i18n, and so are
  the ten strings of an updater and of text-file commands neo-ui never had:
  `common.update.downloading_stage` and `verified_stage`, and
  `common.errors.path_must_be_absolute`, `not_a_file`,
  `file_too_large_to_read`, `not_utf8_text`, `text_too_large_to_write`,
  `path_is_folder`, `target_path_empty` and `path_does_not_exist`. Nothing
  warns of it: an app that still asks for one shows the key itself
  ("common.update.downloading_stage") where the text was, with no error at
  build or run time, so an app that used them keeps them in its own
  locale file.
- Closing a collapse section or the save bar with the focus inside leaves
  the focus with the section or gives it back to where it was; a press on
  the ribbon's or the save bar's background no longer moves the focus.
- The CI workflow builds with `--locked` and pins its actions to commit
  SHAs; the workspace states `rust-version = "1.100"`, which the guardrails
  check against `rust-toolchain.toml`.
- **Breaking:** no kit component type is left in neo-ui's public
  signatures (see Migrating to 0.2):
  - `Ribbon::app_menu` is filled with neo-ui's `Menu`, as
    `RibbonSplitButton::menu` is, not the kit's `PopupMenu`.
  - `DropdownMenu` no longer stands on the kit's `DropdownMenu` trait: it
    is implemented for any `Styled + Selectable + InteractiveElement +
    IntoElement` trigger, and `Button` and `RibbonButton` no longer have the
    kit's trait, so importing both traits is no longer ambiguous.
  - `ContextMenuExt::context_menu` returns `ContextMenuArea<Self>`, not the
    kit's `ContextMenu<Self>`; it is still styled, given children and,
    now, handlers like the element.
  - `Dialog::open` returns `DialogHandle`, not the kit's `DialogId`.
  - `Popover::content` is handed `&PopoverPanel` and `&mut App`, not the
    kit's `PopoverState` and its `Context`.
- The shell's pieces are elements, built with a constructor and setters
  and given to `child` as they are, under `neo_ui::chrome` without the
  `Neo` prefix (see Migrating to 0.2; the 0.1 names are deprecated):
  - `Titlebar::new(app_name, icon)`, with a setter for each field of
    `NeoTitlebarProps` and each callback of `NeoTitlebarCallbacks`. The
    light/dark button reads `cx.theme().is_dark()` and hands
    `on_toggle_dark` a `&RevealOrigin`; `channel_badge` takes the badge,
    and `channel` the element that stands in its place. `TitlebarHistory`,
    `TITLEBAR_HEIGHT`, `CAPTION_WIDTH` and `CAPTIONS_WIDTH`.
  - `settings::About::new(icon, name, version)`, with a setter for each
    field of `NeoAboutProduct` and each slot and callback of
    `NeoAboutActions`; `channel_style` and `exporting_diagnostics` are
    setters of their own. `on_copied` is handed `&Copied { id, value }`
    (`neo_ui::Copied`, also `settings::Copied`), where `on_copy` had two
    `&str`. `Contact::new(id, label, value)` and `AboutLink::new(id, label,
    url)` take any `SharedString` id, not only a `&'static str`; the icon is
    any `Into<AboutIcon>` (an `Arc<Image>` as it is). `AboutIcon`,
    `ChannelStyle` and `os_summary()`.
  - `settings::Appearance::new(look)`, with a setter for each field of
    `NeoAppearanceState` and each callback of `NeoAppearanceCallbacks`.
    The theme, mode, accent and tone are handed `&Picked<T> { value,
    origin }`, the origin a `RevealOrigin` (the theme by its id as a
    `SharedString`); the backdrop kind, scale and motion `&T`, the language
    `&SharedString` and following the system `&bool`. `wrap_group` is
    `wrap_section`, as on `About`. `ThemeSketch::new(&look)` draws a theme
    card's miniature window; `WIDE_REMS`, `backdrop_kinds` and
    `theme_label` take the `Neo` names' places.
  - `settings::Sidebar::new(&scroll)` with `.back(label, on_back)`,
    `.items(..)`, `.on_select(|id: &SharedString, ..|)` and
    `.search_input(&input)`, where `NeoSettingsSidebar::new` took them all
    in order; without `.back` it has no way back. `NavItem::new(id, icon,
    label)`, `nav_row` (was `neo_chrome_row`), `SIDEBAR_WIDTH` and
    `search_placeholder()`.
  - `settings::Header::new(title)`, with a setter for each field of
    `NeoSettingsHeader`.
  - `settings::SettingRow::new(label)` with `.note(..)`, `.control(..)`,
    `.wide(bool)` and `.stacked()`, in place of `neo_setting_named`,
    `neo_setting_row` and `neo_setting_stacked`.
  - `chrome::ChannelPopover::new(id, badge)` with `.accessibility_label`,
    `.title`, `.body`, `.tooltip`, `.width`, `.open(bool)` and
    `.on_open_change(&bool)` (together the 0.1 `controlled_open`),
    `.show_copied_label`, `.footer`, `.contacts(Vec<Contact>)` and
    `.on_copied(&Copied)`, where `ChannelPopoverProps::new` took five
    strings in order and its id prefix only as a `&'static str`. Its copy
    rows confirm a copy as the About page does (`copy_and_flash`), which
    repaints the window by itself: `on_copied` is told once a copy, where
    `on_copy_notify` was also called at the end of the confirmation.
  - `chrome::HeroBanner` and `chrome::EntityHeader`, as `NeoHeroBanner`
    and `NeoEntityHeader` were, with `EntityIcon`, `StatusIndicator` and
    `Breadcrumb` (`Breadcrumb::new(label)`, and `.on_click(f)` for one that
    leads back, in place of `label_only` and `clickable`). Their fields are
    neo-ui's own now, set through their setters.
  - `chrome::Sparkline::new(id, samples, color)` (`max_value`, `height`,
    `fill_alpha`), an element in place of `SparklineProps` and
    `render_sparkline`; `Kpi::new(id, label, value)` in a
    `KpiStrip::new(items)`, whose sparkline is a `Sparkline` and whose cell
    is called `neo-kpi-{id}`; `SectionHeader::new(title).subtitle(..)
    .action(..)`, in place of `render_open_section_header(title, subtitle,
    actions, cx)`.
  - `chrome::TaskRow::new(id, status, title)`, with a setter for each field
    of `NeoTaskRowProps` (its sparkline a `Sparkline`); `TaskStatus`
    (`NeoTaskStatus`), `TaskStatus::progress(self, id, value)` (was
    `build_neo_task_progress`) and `TaskStatusIcon::new(id, status)` (was
    `render_neo_task_status_icon`), whose spinner is neo-ui's `Spinner`, so
    a running task's icon is heard as progress.
- `Button`, `SearchField`, the channel pill, the hero banner and the
  metrics show neo-ui's `Tooltip`, which comes in as neo-ui's tooltips do;
  `Button` and `SearchField` turn neo-ui's `Spinner` at work, which a screen
  reader hears as progress ("Loading"). A folded ribbon group, the ribbon
  gallery's "more" and the channel pill open neo-ui's `Popover`, whose panel
  takes the focus as it opens.
- `--strict-no-kit-in-api` lets a signature name a kit type neo-ui
  re-exports under a path of its own (such as `neo_ui::input::InputState`),
  also checks for `PopupMenu`, `PopupMenuItem`, `ContextMenu`, `DialogId`
  and `Notification`, and allows only deprecated shims on its list. It
  reads the `pub` fields of public structs, the variants of public enums,
  the items of public traits and `pub type`, `const` and `static` too, and
  knows a kit type by the name a file imports it as (the kit's `Button` as
  `BaseButton`) or by its path; neo-ui may not re-export the kit's menus,
  dialog ids, popover state or notifications.
- **Breaking:** the configuration, error and event types of the other
  crates are `#[non_exhaustive]`, so a field or variant added later breaks
  nothing (see Migrating to 0.2). Outside their crate they are built with
  their constructors and setters, no longer with a struct literal or
  `..Default::default()`; their fields are still read and set, and a
  `match` over one of the enums needs a `_` arm:
  - neo-desktop: `AppIdentity`, `CrashConfig`, `DesktopShortcutSpec`,
    `DesktopShortcutReport`, `TrayMenuSpec` and `WindowPlacement`;
    `IpcEvent`, `TrayEvent` and `MacOsShortcutKind`. `IpcPayload`'s fields
    are private, read with `copydata_tag()`, `copydata_bytes()` and
    `unix_line()`, so that no payload skips the checks of `new` and
    `with_unix_line`. `ipc::unix::UnixSocketPathQuery` and
    `resolve_socket_path_from` are no longer public.
  - neo-winres: `WinResConfig`.
  - neo-media: `HttpImageCacheConfig`, `UrlPolicy` and `ImageDecodeLimits`;
    `UrlValidationError`, `ImageDecodeError` and `ReadBoundedError`.
  - neo-runtime: `EventPumpConfig` and `EventBatch`; `PushError`.
  - neo-look: `ThemePreset`, `ThemeSpec` and `NeoThemeDocument`;
    `ThemeFileError`. The choice enums (`Mode`, `Accent`, `Tone`…) stay
    exhaustive.
  - neo-ui: `StateVariant`, `PageTabsVariant` and `ChannelStyle`.

### Deprecated

- `neo_ui::neo_chrome`: use `neo_ui::chrome`. Its renamed items are
  deprecated forwarders that build the new elements: `NeoTitlebarProps`,
  `NeoTitlebarCallbacks` and `render_neo_titlebar` (`Titlebar`),
  `NeoTitlebarHistory` and the `NEO_TITLEBAR_*` sizes. `keeps_the_press`,
  `hover_progress` and `track_hover` are neo-ui's own and leave the API.
  The names it shares with `chrome` (`ChannelPill`…) are re-exports there,
  which warn nothing until they go in 0.3.
- `neo_ui::neo_settings`: use `neo_ui::settings`, in the same way.
  `NeoAboutProduct`, `NeoAboutActions` and `render_neo_about` (`About`),
  `NeoContact` and `NeoAboutLink` (`Contact`, `AboutLink`), `NeoAboutIcon`,
  `NeoAboutChannelStyle`, `fallback_os_summary` (`os_summary`), and the
  callback aliases `NeoAboutActionCallback`, `NeoAboutCopyObserver` and
  `NeoAboutSectionWrapper`; `website_host` is neo-ui's own.
  `NeoAppearanceState`, `NeoAppearanceCallbacks` and `render_neo_appearance`
  (`Appearance`), their callback aliases (`NeoThemeSelectCallback`…),
  `render_theme_sketch_preview` (`ThemeSketch`), `NEO_SETTINGS_WIDE_REMS`,
  `neo_available_backdrop_kinds` and `neo_theme_preset_label`. The theme
  catalog's re-wraps give way to neo-look's own: `NeoThemePreset`,
  `NEO_THEME_CUSTOM_ID`, `neo_theme_presets`, `neo_theme_presets_slice`,
  `find_neo_theme_preset` and `active_neo_theme_preset_id` (`ThemePreset`,
  `THEME_PRESET_CUSTOM`, `theme_presets`, `find_theme_preset`,
  `active_theme_preset_id`). `click_reveal_origin` and
  `pointer_reveal_origin` give way to `RevealOrigin::from_click` and
  `from_pointer`; `neo_theme_grid_columns` is neo-ui's own.
  `NeoSettingsSidebar` and `render_settings_sidebar` (`Sidebar`),
  `NeoSettingsNavItem` (`NavItem`), `NeoSettingsHeader` and
  `render_settings_header` (`Header`), `neo_setting_named`,
  `neo_setting_row` and `neo_setting_stacked` (`SettingRow`),
  `neo_chrome_row` (`nav_row`), `NEO_SETTINGS_SIDEBAR_WIDTH`,
  `settings_search_placeholder` and the callback aliases `NeoClickCallback`
  and `NeoNavSelectCallback`; `neo_chrome_row_state` is neo-ui's own.
- In `neo_chrome`: `ChannelPopoverProps` and `render_channel_popover`
  (`ChannelPopover`), and `NeoChannelOpenChangeCallback` and
  `NeoChannelFooterBuilder`; `NeoHeroBanner`, `NeoEntityHeader`,
  `NeoEntityIcon`, `NeoStatusIndicator` and `NeoBreadcrumbItem`, aliases of
  the new names, and `render_neo_hero_banner` and
  `render_neo_entity_header` (the elements go to `child` as they are);
  `Breadcrumb::label_only` and `clickable`; `COMPACT_ENTITY_ICON_PX` is
  neo-ui's own. `SparklineProps` and `render_sparkline` (`Sparkline`),
  `NeoKpiItem` and `render_kpi_strip` (`Kpi`, `KpiStrip`),
  `render_open_section_header` (`SectionHeader`), `NeoTaskRowProps` and
  `render_neo_task_row` (`TaskRow`), `NeoTaskStatus` (`TaskStatus`),
  `render_neo_task_status_icon` (`TaskStatusIcon`) and
  `build_neo_task_progress` (`TaskStatus::progress`);
  `normalize_sparkline_samples` and `sparkline_points` are neo-ui's own.
- `select`, `select_small` and `select_compact`, over the kit's
  `SelectState`: use `Select::new(id, options)`, with
  `.size(SelectSize::Small)` or `.size(SelectSize::Compact)`.
- `slider`, over the kit's `SliderState`: use `Slider::new(id, value)`, or
  `ZoomControl` for a zoom.
- `NeoAppearanceState::backdrop_strength_slider` and `backdrop_blur_slider`,
  and their fields: use `Appearance::on_backdrop_strength_change` and
  `on_backdrop_blur_change`.

- `with_variant` on `PageTabs`, `EmptyState` and `ErrorState`: use
  `variant`, the bare setter name the rest of neo-ui has.
  `PageTabs::on_select(usize)`: use `on_click(&usize)`, as `Segmented` and
  `Switch` hand their values. `LoadErrorState`: use `ErrorState`.
  `Dialog::width`: use `w`. `neo_chrome::NeoChromeCallback`: the chrome's
  setters take `impl Fn(&mut Window, &mut App)`. `reveal_centre` and
  `reveal_clip_bounds` are neo-ui's own (`reveal_backdrop_alpha` stays, for
  an app easing its surfaces after `ThemeReveal::settle`), and
  `MotionStageElement`, the element a `MotionStage` becomes, is hidden from
  the documentation.

Deprecated items go in 0.3.

### Fixed

- Enter answers yes to a plain `Confirm`, as documented; a `Question` opens
  on its suggested answer, never on a dangerous one, and an autofocused
  button takes the focus only once.
- Dialogs run `on_close` however they close; a busy dialog ignores Enter; a
  `Question` answered with Escape no longer closes the dialog its answer
  opens.
- The title bar moves, zooms and controls the window on Linux and macOS.
- Byte sizes and download counts round into the next unit ("1.0 MB", not
  "1024 KB"); a NaN progress value draws as 0; monogram initials skip
  punctuation; ordinary words such as "Forbidden" are no longer taken for
  server errors; the search field says "1 item" and groups large counts.
- Shortcuts in tooltips use the platform's modifier names and the
  language's own brackets; a split button's arrow has a name of its own.
- Checkboxes and switches are named by their label.
- Hand-edited theme files: a version that is not a whole number is refused,
  ids are read whatever their case and spaces, and a suggested file name is
  never hidden or a Windows device name.
- Cover tints decode a chosen picture within size limits.
- A second launch on Linux and macOS only hands its payload to a socket
  this user owns.
- On Windows, a second launch no longer starts a second instance when the
  first one runs elevated: it brings that instance to the front (a deep link
  it carries is not passed to the elevated instance), and an elevated tray
  icon comes back after Explorer restarts.
- The crash dialog says the app stopped unexpectedly, not that it failed to
  start, when the crash comes after the first window opened.
- Theme file errors and network error hints name no particular product.
- Locale tests no longer fail at random when run in parallel; several tests
  and guardrails that could not fail now can.
- A screen reader hears `ErrorState` as an alert, its title and then its
  detail, as it does `InlineErrorAlert`; `ErrorState::id` names it where
  two with the same title stand side by side.
- A `Question` with one line of detail gives that line to the dialog as
  its description, which a screen reader reads after the question; it
  looks as before.
- neo-ui's English is written one way: in sentence case ("Clear search",
  "Zoom in", "Accent colour", "Open data folder") where some labels were
  in Title Case, with British spelling, as its API (`ColourPicker`,
  `colour`) and most of its text already were ("Behaviour", "Neutral
  grey", "Minimise", "Maximise"), and "folder" for a folder ("Data
  folder", not "Data Directory").
- `SidebarFold` jumps to where it goes when motion is reduced, as it does
  with motion off, where it faded the labels for 180 ms; a fold under way
  when motion is reduced or turned off ends at once. No frame is drawn in
  between.

### Security

- neo-media's image cache checks the address of every connection, every
  redirect hop and every DNS answer included, and refuses more IPv6 forms
  that reach an internal address (6to4, NAT64, Teredo and others).
- Behind a proxy, the image cache follows redirects itself and checks
  where each hop's name resolves before requesting it; the default client
  no longer refuses every image when the proxy runs on a local address.

### Migrating to 0.2

What 0.1 code names (a kit type, or a shell piece's 0.1 name), and what
takes its place. The deprecated rows still build, with a warning, until 0.3.

| 0.1 | 0.2 |
|---|---|
| `Ribbon::app_menu(\|popup: PopupMenu, window, cx: &mut Context<PopupMenu>\| popup.item(PopupMenuItem::new("Open")))` | `Ribbon::app_menu(\|menu: Menu, window, cx: &mut App\| menu.item(MenuItem::new("Open")))` |
| the kit's `dropdown_menu(\|popup: PopupMenu, ..\|)` on a neo-ui `Button` or `RibbonButton` | `neo_ui::DropdownMenu::dropdown_menu(\|menu: Menu, ..\|)` (`use neo_ui::prelude::*`) |
| `ContextMenu<E>`, the type `context_menu` returned | `neo_ui::menu::ContextMenuArea<E>`; chained calls are unchanged |
| `let id: DialogId = Dialog::open(..)`, then `window.close_dialog_by_id(id, cx)` | `let dialog: DialogHandle = Dialog::open(..)`, then `dialog.close(window, cx)` |
| `window.close_dialog(cx)` | `Dialog::close(window, cx)` |
| `window.push_notification(toast, cx)` | `toast.show(window, cx)`; `Toast::dismiss(key, window, cx)` |
| `Popover::content(\|state: &mut PopoverState, window, cx\| .. state.dismiss(window, cx) ..)` | `Popover::content(\|panel: &PopoverPanel, window, cx\| { let panel = panel.clone(); .. panel.dismiss(window, cx) .. })` |
| `select(&state)`, `select_small(&state, cx)`, `select_compact(&state, cx)` over `SelectState`, heard through `SelectEvent::Confirm` (deprecated) | `Select::new(id, options).selected(value).on_change(\|value: &V, ..\|)`, with `.size(SelectSize::Small)` or `.size(SelectSize::Compact)`; `placeholder`, `searchable`, `menu_width`, `disabled` and `accessibility_label` as before |
| `slider(&state)` over `SliderState`, heard through `SliderEvent` (deprecated) | `Slider::new(id, value).range(least, most).step(step).on_change(\|value: &f32, ..\|)`; a zoom slider with 100% in its middle is `ZoomControl` |
| `NeoAppearanceState::backdrop_strength_slider(&state)`, `backdrop_blur_slider(&state)` (deprecated) | `Appearance::on_backdrop_strength_change(\|strength: &u8, ..\|)`, `on_backdrop_blur_change(\|blur: &u8, ..\|)`; the values come from `.backdrop(kind, strength)` and `.backdrop_image_state(.., blur)` |
| `neo_chrome::render_neo_titlebar(NeoTitlebarProps::new(name, icon).is_dark(dark)…, NeoTitlebarCallbacks::new().on_back(f)…, window, cx)` (deprecated) | `chrome::Titlebar::new(name, icon)….on_back(f)…`, an element: `.child(Titlebar::new(..))`; drop `.is_dark(..)`, which the bar reads from the theme |
| `NeoTitlebarCallbacks::on_toggle_dark(\|at: Option<Point<Pixels>>, window, cx\| ..)` (deprecated) | `Titlebar::on_toggle_dark(\|origin: &RevealOrigin, window, cx\| ..)`; `RevealOrigin::from_point(at)` was the usual first line |
| `.channel_badge(Some(badge))`, `.channel_element(element)`, `.extra_right(vec![a, b])` | `.channel_badge(badge)`, `.channel(element)`, `.push_right(a).push_right(b)` |
| `NeoTitlebarHistory`, `NEO_TITLEBAR_HEIGHT`, `NEO_TITLEBAR_CAPTION_WIDTH`, `NEO_TITLEBAR_CAPTIONS_WIDTH` (deprecated) | `chrome::TitlebarHistory`, `chrome::TITLEBAR_HEIGHT`, `CAPTION_WIDTH`, `CAPTIONS_WIDTH` |
| the kit's `TitleBar::title_bar_options()`, `TitleBar::window_options()` | `neo_ui::chrome::titlebar_options()`, `neo_ui::chrome::window_options()` |
| `neo_settings::render_neo_about(NeoAboutProduct::new(NeoAboutIcon::from_image(icon), name, version)…, NeoAboutActions::new()…, window, cx)` (deprecated) | `settings::About::new(icon, name, version)…`, an element, with the actions' setters on it |
| `NeoAboutProduct::channel_badge(badge, style)`, `NeoAboutActions::on_export_diagnostics(exporting, f)` | `About::channel_badge(badge).channel_style(style)`, `About::on_export_diagnostics(f).exporting_diagnostics(exporting)` |
| `NeoAboutActions::on_copy(\|id: &str, value: &str, window, cx\| ..)` | `About::on_copied(\|copied: &Copied, window, cx\| ..)`, with `copied.id` and `copied.value` |
| `NeoContact::new(id, label, value)`, `NeoAboutLink::new(id, label, url)`, `NeoContact { id: "copy-chat", .. }` | `settings::Contact::new(id, label, value)`, `settings::AboutLink::new(id, label, url)`; their fields are neo-ui's own now |
| `NeoAboutIcon`, `NeoAboutChannelStyle`, `fallback_os_summary()` | `settings::AboutIcon`, `settings::ChannelStyle`, `settings::os_summary()` |
| `neo_settings::render_neo_appearance(NeoAppearanceState::new(look)…, NeoAppearanceCallbacks::new()…, window, cx)` (deprecated) | `settings::Appearance::new(look)…`, an element, with the callbacks' setters on it |
| `.on_select_theme(\|id: &str, at: Option<Point<Pixels>>, window, cx\| ..)`, and the same `(value, at)` for `on_select_mode`, `on_select_accent`, `on_select_tone` | `.on_select_theme(\|picked: &Picked<SharedString>, window, cx\| ..)` with `picked.value` and `picked.origin` (a `RevealOrigin`: `RevealOrigin::from_point(at)` was the usual first line); `Picked<Mode>`, `Picked<Accent>`, `Picked<Tone>` |
| `.on_select_backdrop_kind(\|kind: BackdropKind, ..\|)`, `on_select_scale(Scale)`, `on_select_motion(Motion)`, `on_toggle_follow_system(bool)`, `on_select_locale(\|tag: &'static str, ..\|)` | the same names, handed `&BackdropKind`, `&Scale`, `&Motion`, `&bool` and `&SharedString` |
| `NeoAppearanceCallbacks::wrap_group(f)` | `Appearance::wrap_section(f)` |
| `render_theme_sketch_preview(&look)` | `settings::ThemeSketch::new(&look)`, an element |
| `NeoThemePreset`, `NEO_THEME_CUSTOM_ID`, `neo_theme_presets()`, `neo_theme_presets_slice()`, `find_neo_theme_preset(id)`, `active_neo_theme_preset_id(&look)`, `neo_theme_preset_label(&preset)` | `neo_look::ThemePreset`, `neo_look::THEME_PRESET_CUSTOM`, `neo_look::theme_presets().to_vec()`, `neo_look::theme_presets()`, `neo_look::find_theme_preset(id).copied()`, `neo_look::active_theme_preset_id(&look)`, `settings::theme_label(&preset)` |
| `NEO_SETTINGS_WIDE_REMS`, `neo_available_backdrop_kinds(..)`, `click_reveal_origin(click)`, `pointer_reveal_origin(window)` | `settings::WIDE_REMS`, `settings::backdrop_kinds(..)`, `RevealOrigin::from_click(click)`, `RevealOrigin::from_pointer(window)` (the origin, not its point) |
| `neo_settings::render_settings_sidebar(NeoSettingsSidebar::new(back_label, items, &scroll, on_back, \|id: &str, ..\| ..).search_input(&input), window, cx)` (deprecated) | `settings::Sidebar::new(&scroll).back(back_label, on_back).items(items).on_select(\|id: &SharedString, ..\| ..).search_input(&input)`, an element |
| `NeoSettingsNavItem::new(id, icon, label)`, `NEO_SETTINGS_SIDEBAR_WIDTH`, `settings_search_placeholder()`, `neo_chrome_row(id, active, window, cx)` | `settings::NavItem::new(id, icon, label)`, `settings::SIDEBAR_WIDTH`, `settings::search_placeholder()`, `settings::nav_row(id, active, window, cx)` |
| `render_settings_header(NeoSettingsHeader::new(title)…, cx)` (deprecated) | `settings::Header::new(title)…`, an element |
| `neo_setting_named(label, note, cx)`, `neo_setting_row(label, note, control, wide, cx)`, `neo_setting_stacked(label, note, control, cx)` (deprecated) | `settings::SettingRow::new(label).note(note)`, `….control(control).wide(wide)`, `….control(control).stacked()`, an element (`note` takes the line itself; leave it out for none) |
| `render_channel_popover(ChannelPopoverProps::new("beta", badge, aria_label, title, body).controlled_open(open, \|open: bool, ..\| ..).on_copy_notify(f).contacts(vec![NeoContact::new(..)]))` (deprecated) | `chrome::ChannelPopover::new("beta", badge).accessibility_label(aria_label).title(title).body(body).open(open).on_open_change(\|open: &bool, ..\| ..).on_copied(\|copied: &Copied, ..\| ..).contacts(vec![Contact::new(..)])`, an element |
| `render_neo_hero_banner(NeoHeroBanner::new(headline)…, cx)`, `render_neo_entity_header(NeoEntityHeader::new(title, NeoEntityIcon::monogram(..))…, cx)` (deprecated) | `chrome::HeroBanner::new(headline)…`, `chrome::EntityHeader::new(title, EntityIcon::monogram(..))…`, as elements; reading their fields (`banner.headline`) is no longer possible |
| `NeoBreadcrumbItem::label_only(label)`, `NeoBreadcrumbItem::clickable(label, f)`, `NeoStatusIndicator::new(color)` | `chrome::Breadcrumb::new(label)`, `Breadcrumb::new(label).on_click(f)`, `chrome::StatusIndicator::new(color)` |
| `render_sparkline(id, SparklineProps::new(samples, color).height(h))` (deprecated) | `chrome::Sparkline::new(id, samples, color).height(h)`, an element |
| `render_kpi_strip(vec![NeoKpiItem::new(id, label, value).sparkline(SparklineProps::new(samples, color))], cx)` (deprecated) | `chrome::KpiStrip::new(vec![Kpi::new(id, label, value).sparkline(Sparkline::new(spark_id, samples, color))])`, an element |
| `render_open_section_header(title, Some(subtitle), vec![action.into_any_element()], cx)` (deprecated) | `chrome::SectionHeader::new(title).subtitle(subtitle).action(action)`, an element |
| `render_neo_task_row(NeoTaskRowProps::new(id, NeoTaskStatus::Running, title)….sparkline(SparklineProps::new(..)), cx)` (deprecated) | `chrome::TaskRow::new(id, TaskStatus::Running, title)….sparkline(Sparkline::new(spark_id, ..))`, an element |
| `render_neo_task_status_icon(status, cx)`, `build_neo_task_progress(id, status, value)` (deprecated) | `chrome::TaskStatusIcon::new(id, status)`, `status.progress(id, value)` |
| `.with_variant(PageTabsVariant::Compact)`, `EmptyState::with_variant(..)`, `ErrorState::with_variant(..)` (deprecated) | `.variant(PageTabsVariant::Compact)`, `.variant(..)` |
| `PageTabs::on_select(\|ix: usize, window, cx\| ..)` (deprecated) | `PageTabs::on_click(\|ix: &usize, window, cx\| ..)` |
| `LoadErrorState::new(title)`, `Dialog::width(w)` (deprecated) | `ErrorState::new(title)`, `Dialog::w(w)` |
| `AppIdentity { app_id: "com.example.notes", slug: "notes", display_name: "Example Notes", short_name: "Notes", .. }` | `AppIdentity::new("com.example.notes", "notes", "Example Notes").with_short_name("Notes")…`, all `const fn`; an empty mutex or socket name is made from the identity |
| `CrashConfig { short_name, full_name, version, dialog_title, log_path }` | `CrashConfig::for_identity(&identity, version).with_dialog_title(title).with_log_path(path)`; set another field on what it returns |
| `DesktopShortcutSpec { id, display_name, exe_path, args, .. }` | `DesktopShortcutSpec::new(id, display_name, exe_path).with_args(args)…`, a `with_*` setter for each field |
| `TrayMenuSpec { tooltip, entries }` | `TrayMenuSpec::new(tooltip, entries)` |
| `WindowPlacement { width: 900.0, ..Default::default() }`, `HttpImageCacheConfig { disk_cache_dir: Some(dir), ..Default::default() }` | `let mut placement = WindowPlacement::default(); placement.width = 900.0;`, and the same for `HttpImageCacheConfig` |
| `payload.copydata_tag`, `payload.copydata_bytes`, `payload.unix_line` (`IpcPayload`) | `payload.copydata_tag()`, `payload.copydata_bytes()`, `payload.unix_line()` (a slice) |
| `neo_desktop::ipc::unix::UnixSocketPathQuery`, `resolve_socket_path_from(&query)` | none: `claim_single_instance` finds the socket from the `AppIdentity` |
| `WinResConfig { bin_name, assembly_name, .. }` | `WinResConfig::new(bin_name, assembly_name, product_name, file_description).with_icon_path(path)…`; set `internal_name` or `original_filename` on what it returns |
| `UrlPolicy { allow_http: false, ..UrlPolicy::standard() }`, `ImageDecodeLimits { max_width: 512, ..ImageDecodeLimits::icon() }` | `UrlPolicy::standard().with_allow_http(false)`, `ImageDecodeLimits::icon().with_max_width(512)`, `const fn` both |
| `EventPumpConfig { capacity, max_batch }`, `EventBatch { events, dropped_since_last }` | `EventPumpConfig::new(capacity, max_batch)`, `EventBatch::new(events).with_dropped_since_last(dropped)` |
| `ThemePreset { id, i18n_key, mode, accent, tone, roundness, is_custom: false }`, `ThemeSpec { mode, accent, .. }`, `NeoThemeDocument { name, spec }` | `ThemePreset::new(id, i18n_key, mode, accent, tone, roundness)` (`ThemePreset::custom(id, i18n_key)` for the custom card), `ThemeSpec::from_look(&look)` and its fields set, `NeoThemeDocument::new(&name, spec)` |
| a `match` with one arm for each variant of `IpcEvent`, `TrayEvent`, `MacOsShortcutKind`, `UrlValidationError`, `ImageDecodeError`, `ReadBoundedError`, `PushError`, `ThemeFileError`, `StateVariant`, `PageTabsVariant` or `ChannelStyle` | the same `match` with a `_ =>` arm; a pattern that takes a struct above apart ends in `..` |

**`DropdownMenu` and the kit's menus.** neo-ui's `Button` and
`RibbonButton` no longer carry the kit's trait of the same name
(`gpui_kit::component::menu::DropdownMenu`): their `.dropdown_menu(..)` is
neo-ui's (`use neo_ui::prelude::*`, or `use neo_ui::DropdownMenu as _`),
filled with neo-ui's `Menu` and `MenuItem` from `neo_ui::menu`, not the
kit's `PopupMenu`. Move an app's menus over together with the buttons: a
closure that still takes a `PopupMenu` no longer builds on a neo-ui button,
and the kit's own buttons keep the kit's menus, so a window with both opens
two kinds of menu. Drop the import of the kit's trait, and write
`popup.menu(label, Box::new(action))` as
`menu.item(MenuItem::new(label).on_click(move |_, window, cx|
window.dispatch_action(action.boxed_clone(), cx)))`; `separator`, `label`,
`submenu`, `min_w`, `max_w`, `max_h`, `scrollable` and `check_side` keep
their names. Import `Menu` and `MenuItem` by name: `gpui_kit::*` brings
GPUI's application menu of the same names.

## [0.1.1] - 2026-12-21

### Added

- Shell motion for apps: `MotionStage`, `SidebarFold`, `OverlayPhase` and
  `OverlayMotion`, and `ThemeReveal` with `neo_desktop::still`.
- Screen-reader names for buttons and segmented choices.
- A Motion page in the gallery, which now moves the way the apps do.

## [0.1.0] - 2026-12-20

First release of the neo-ui Gallery.

[Unreleased]: https://github.com/EggFine/neo-ui/compare/gallery-v0.2.0...HEAD
[0.2.0]: https://github.com/EggFine/neo-ui/compare/gallery-v0.1.1...gallery-v0.2.0
[0.1.1]: https://github.com/EggFine/neo-ui/compare/gallery-v0.1.0...gallery-v0.1.1
[0.1.0]: https://github.com/EggFine/neo-ui/releases/tag/gallery-v0.1.0

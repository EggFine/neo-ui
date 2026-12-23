# The data grid

`neo_ui::grid::DataGrid` is a spreadsheet's grid of cells, drawn as Excel
draws one. The app keeps the data; the grid asks it, through a
`GridDelegate`, for the cells in view on every frame. This guide is the
smallest table: three columns, a row added by a button, only read.

## The delegate and the view

<!-- snippet: grid_basic.rs -->

- Only `GridDelegate::cell` has to be written. `column_label` and
  `row_label` default to Excel's letters and numbers; `commit` (editing),
  `copy`, `paste`, `clear` and the rest have defaults that refuse or do
  nothing. `get_component` on `GridDelegate` lists which are which.
- `cell` is asked for every cell in view on every frame: answer from data
  already in memory, never by reading a file or the network.
- `DataGrid` is an entity: make it once with `cx.new(..)` inside the view's
  constructor (it needs the `&mut Window`), keep the `Entity`, and draw it
  with `.child(grid.clone())` in a parent that has a size.
- A new grid has Excel's size, 1,048,576 rows by 16,384 columns. A table
  gives it its own with `set_rows` and `set_columns` (`AxisSizes`: a count
  and a size in pixels, with `with` for the few that differ).
- Each `set_` call draws the grid again. After a change to what the cells
  show and nothing else, call `grid.refresh(cx)`.
- Cells fall back on `neo_look::CJK_FALLBACKS` for characters their font
  lacks, so Chinese text keeps Chinese glyphs on any system;
  `set_font_fallbacks` gives another list (a Japanese sheet's), or none.
- The grid's paper is white in a dark look too (`GridPaper::Document`, as a
  workbook is). `set_paper(GridPaper::Theme, cx)` takes the theme's
  colors, so that a light and dark switch reaches the grid.
- `set_read_only(true, cx)` keeps the cells and headers as they are; leave
  it out and write `commit` to let the user type into the cells.
- A grid that is not read-only shows Excel's fill handle at the corner of
  the selection. Dragging it, or a double click on it, selects the range
  reached and sends `GridEvent::FillRequested { from, to }`: the grid
  fills nothing itself, so subscribe to its events
  (`cx.subscribe(&grid, ..)`) and fill `to` from `from` by the app's own
  rules, then push the cells or `refresh`.
- A filtered table's header cells carry Excel's filter button:
  `CellView::text("Product").decoration(CellDecoration::Filter)`, or
  `CellDecoration::Filtered` once that column's filter is on. A click on
  the button, or Alt+Down on its cell, selects nothing and sends
  `GridEvent::CellButtonPressed { cell, bounds }`: open the filter's menu
  under `bounds` (the button, in the window), for example with a
  `PointMenu` at `bounds.bottom_left()`. While a filter is on, hide the
  rows it leaves out (0 tall in `set_rows`) and pass its rows under the
  header to `set_filtered_rows(Some(first..end), cx)`: the numbers of the rows
  that show turn the accent color, as Excel's turn blue.
- `grid.read(cx).edit()` is the `CellEdit` the cells are typed through:
  subscribe to it for `CellEditEvent::CaretMoved`, and read
  `edit.read(cx).caret(cx)` (`offset`, `bounds` in the window, `surface`)
  to put a hint, such as a function's arguments, under the caret.

## Charts and pictures over the cells

The app's own things, a chart or a picture, go over the sheet as
`GridFloat`s, each pinned to a cell as Excel pins its drawings:

<!-- snippet: grid_floats.rs#place -->

- `GridFloat::new(id, anchor, size, draw)` keeps its size (Excel's one-cell
  anchor); `GridFloat::spanning(id, from, to, draw)` is pinned at two
  corners and stretches with the rows and columns between. A
  `GridAnchor` is a cell and an offset into it; offsets and sizes are
  pixels at 100%, so the zoom scales them. Each id is the item's own.
- `grid.set_floats([..], cx)` gives them all, in the order they are drawn
  (a later one over an earlier); give them again when one moves.
- The grid places each item on every frame, so it follows column widths,
  row heights, hidden lines, the zoom and the scroll. It is drawn over the
  cells and the selection and under the headers, the freeze lines, the
  scroll bars and the cell editor. One pinned in the part that scrolls is
  cut off where it passes under frozen rows or columns; one pinned in a
  frozen part stays put.
- `draw` makes the item's element, which fills its box (`size_full()`). It
  is called on every frame for the items in view only: draw from what the
  app keeps in memory. A press, a drag, the right button and hovering on it
  are the element's; the grid selects nothing there and keeps the focus,
  and the wheel still scrolls the grid. Give the element a role and a name
  for a screen reader.
- To move an item, take where the pointer is, less where it took the item
  (`float_bounds(&id)` is the item's box as last drawn), and pin it with
  `grid.anchor_at(point)`; `anchor_position(anchor)` turns an anchor back
  into a point. `float_at(point)` says which item is drawn there, and
  `hit_test` what of the grid is.

## Its words

The headers' words and the grid's name for a screen reader come from the
app's dictionary, as every other word does:

<!-- snippet: grid.yml -->

## More

The gallery's Grid page (`get_example` `grid_sheet`) is a whole budget
sheet: editing, the formula bar (`FormulaBar`, sharing the grid's
`CellEdit`), frozen rows, merges, copy and paste, the fill handle, and
pointing at cells while a formula is typed. `grid_floats` there has a
chart and a picture over a sheet with frozen panes, picked with a click
and moved with a drag.

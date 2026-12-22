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
  colours, so that a light and dark switch reaches the grid.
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
  that show turn the accent colour, as Excel's turn blue.
- `grid.read(cx).edit()` is the `CellEdit` the cells are typed through:
  subscribe to it for `CellEditEvent::CaretMoved`, and read
  `edit.read(cx).caret(cx)` (`offset`, `bounds` in the window, `surface`)
  to put a hint, such as a function's arguments, under the caret.

## Its words

The headers' words and the grid's name for a screen reader come from the
app's dictionary, as every other word does:

<!-- snippet: grid.yml -->

## More

The gallery's Grid page (`get_example` `grid_sheet`) is a whole budget
sheet: editing, the formula bar (`FormulaBar`, sharing the grid's
`CellEdit`), frozen rows, merges, copy and paste, the fill handle, and
pointing at cells while a formula is typed.

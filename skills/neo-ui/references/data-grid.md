# The data grid

`neo_ui::grid::DataGrid` is a spreadsheet's grid of cells, drawn as Excel
draws one. The app keeps the data; the grid asks it, through a
`GridDelegate`, for the cells in view on every frame. This guide is the
smallest table: three columns, a row added by a button, only read.

## The delegate and the view

```rust
use gpui_kit::*;
use neo_ui::grid::{AxisSizes, CellView, DataGrid, GridCell, GridDelegate, GridPaper};
use neo_ui::prelude::*;

// The app's text macro, from the i18n guide.
use crate::app_text;

/// One row of the table.
pub struct Expense {
    pub date: SharedString,
    pub item: SharedString,
    pub amount: f64,
}

/// What the grid asks the app for. Only `cell` has to be written; the rest
/// (`column_label`, `commit`, `copy`, `paste`…) have defaults.
pub struct Expenses {
    pub rows: Vec<Expense>,
}

impl GridDelegate for Expenses {
    fn cell(&self, at: GridCell, _: &App) -> Option<CellView> {
        let row = self.rows.get(at.row as usize)?;
        Some(match at.col {
            0 => CellView::text(row.date.clone()),
            1 => CellView::text(row.item.clone()),
            // A number is drawn on the right, as Excel draws one.
            2 => CellView::number(format!("{:.2}", row.amount)),
            _ => return None,
        })
    }

    // The headers' words; the default is Excel's A, B, C.
    fn column_label(&self, col: u32, _: &App) -> SharedString {
        match col {
            0 => app_text!("expenses.date"),
            1 => app_text!("expenses.item"),
            _ => app_text!("expenses.amount"),
        }
    }
}

/// A view holding the grid, which is an entity of its own.
pub struct Ledger {
    pub grid: Entity<DataGrid<Expenses>>,
}

impl Ledger {
    pub fn new(rows: Vec<Expense>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let count = rows.len() as u32;
        let grid = cx.new(|cx| {
            let mut grid = DataGrid::new(Expenses { rows }, window, cx)
                .accessibility_label(app_text!("expenses.title"));
            // A new grid is as big as Excel's sheet: give it the rows and
            // columns there are (and their sizes, in pixels).
            grid.set_rows(AxisSizes::uniform(count, 24.), cx);
            grid.set_columns(AxisSizes::uniform(3, 120.).with([(1, 220.)]), cx);
            // Only read: no cell is edited, no header resized.
            grid.set_read_only(true, cx);
            // The theme's colours, so that a dark look reaches the grid too;
            // the default is a workbook's white paper in either mode.
            grid.set_paper(GridPaper::Theme, cx);
            grid
        });
        Self { grid }
    }

    pub fn add_row(&mut self, expense: Expense, cx: &mut Context<Self>) {
        self.grid.update(cx, |grid, cx| {
            grid.delegate_mut().rows.push(expense);
            let count = grid.delegate().rows.len() as u32;
            // Every `set_` draws the grid again. After a change to what the
            // cells show alone, call `grid.refresh(cx)`.
            grid.set_rows(AxisSizes::uniform(count, 24.), cx);
        });
    }
}

impl Render for Ledger {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .gap_2()
            .child(
                Button::new("add-row")
                    .label(app_text!("expenses.add_row"))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        let expense = Expense {
                            date: "2026-12-22".into(),
                            item: app_text!("expenses.new_item"),
                            amount: 0.,
                        };
                        this.add_row(expense, cx);
                    })),
            )
            // The grid fills what its parent gives it: give it a size.
            .child(div().w_full().flex_1().child(self.grid.clone()))
    }
}
```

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

```yaml
_version: 2

expenses:
  title:
    en: "Expenses"
    zh-CN: "支出"
  date:
    en: "Date"
    zh-CN: "日期"
  item:
    en: "Item"
    zh-CN: "项目"
  amount:
    en: "Amount"
    zh-CN: "金额"
  add_row:
    en: "Add row"
    zh-CN: "添加一行"
  new_item:
    en: "New item"
    zh-CN: "新项目"
```

## More

The gallery's Grid page (`get_example` `grid_sheet`) is a whole budget
sheet: editing, the formula bar (`FormulaBar`, sharing the grid's
`CellEdit`), frozen rows, merges, copy and paste, the fill handle, and
pointing at cells while a formula is typed.

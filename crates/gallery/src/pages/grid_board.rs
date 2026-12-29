// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A sheet with the app's own things over its cells: a year's sales by
//! month, a bar chart of them and a picture, each pinned to cells
//! ([`GridFloat`]), with the first row and column frozen, so that scrolling
//! shows them going under the frozen panes and the headers. A click picks
//! one, a drag moves it and pins it again where it is let go of.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use neo_ui::grid::{
    AxisSizes, CellAlign, CellLook, CellView, DataGrid, GridAnchor, GridCell, GridDelegate,
    GridFloat, a1_cell,
};
use std::sync::Arc;

use crate::ui_text;

/// The items over the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    Chart,
    Picture,
}

impl Item {
    fn id(self) -> &'static str {
        match self {
            Item::Chart => "board-chart",
            Item::Picture => "board-picture",
        }
    }
}

/// What a drag of an item carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Moving(Item);

/// What follows the pointer while an item is dragged: nothing, as the item
/// itself moves.
struct Unseen;

impl Render for Unseen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// A year's sales by month, and where the chart and the picture over them
/// are pinned.
pub(crate) struct Board {
    sales: [u32; 12],
    months: Vec<SharedString>,
    /// The chart's top left; it keeps its size (a one-cell anchor).
    chart: GridAnchor,
    /// The picture's corners; it stretches with the lines between (a
    /// two-cell anchor).
    picture: (GridAnchor, GridAnchor),
    picked: Option<Item>,
    /// Where in the item the pointer took it, while it is dragged.
    grab: Point<Pixels>,
}

impl Board {
    pub(crate) fn new() -> Self {
        let months = ui_text!("sample.grid_floats.months")
            .split(',')
            .map(|month| SharedString::from(month.trim().to_owned()))
            .collect();
        Self {
            sales: [420, 380, 510, 640, 720, 690, 810, 860, 700, 620, 540, 760],
            months,
            chart: GridAnchor::new(GridCell::new(1, 3), point(px(6.), px(6.))),
            picture: (
                GridAnchor::new(GridCell::new(1, 8), point(px(10.), px(6.))),
                GridAnchor::new(GridCell::new(10, 11), point(px(30.), px(10.))),
            ),
            picked: None,
            grab: Point::default(),
        }
    }

    /// Keep the user's selection and placement when the month labels change.
    pub(crate) fn in_current_language(&self) -> Self {
        Self {
            chart: self.chart,
            picture: self.picture,
            picked: self.picked,
            ..Self::new()
        }
    }

    /// The sizes and frozen panes the sheet is shown with, and the items.
    pub(crate) fn shape(grid: &mut DataGrid<Self>, cx: &mut Context<DataGrid<Self>>) {
        grid.set_rows(AxisSizes::uniform(200, 22.), cx);
        grid.set_columns(AxisSizes::uniform(40, 64.), cx);
        grid.set_frozen(1, 1, cx);
        Self::place(grid, cx);
    }

    /// Gives the grid the chart and the picture where they are pinned now,
    /// the picked one over the other.
    fn place(grid: &mut DataGrid<Self>, cx: &mut Context<DataGrid<Self>>) {
        let this = cx.entity().downgrade();
        let board = grid.delegate();
        let size = size(px(300.), px(190.));
        let chart = GridFloat::new(Item::Chart.id(), board.chart, size, {
            let this = this.clone();
            move |_, cx| chart(&this, cx)
        });
        let (from, to) = board.picture;
        let picture = GridFloat::spanning(Item::Picture.id(), from, to, move |_, cx| {
            picture(&this, cx)
        });
        // The picked one is drawn over the other, with its handles.
        if board.picked == Some(Item::Chart) {
            grid.set_floats([picture, chart], cx);
        } else {
            grid.set_floats([chart, picture], cx);
        }
    }

    /// What the status line says: which item is picked and where it is
    /// pinned, or how to pick one.
    pub(crate) fn said(&self) -> SharedString {
        let (item, at) = match self.picked {
            None => return ui_text!("sample.grid_floats.none"),
            Some(Item::Chart) => (ui_text!("sample.grid_floats.chart"), self.chart),
            Some(Item::Picture) => (ui_text!("sample.grid_floats.picture"), self.picture.0),
        };
        ui_text!(
            "sample.grid_floats.picked",
            item = item,
            cell = a1_cell(at.cell),
            x = f32::from(at.offset.x).round(),
            y = f32::from(at.offset.y).round()
        )
    }

    /// Picks `item`, or none.
    pub(crate) fn pick(grid: &WeakEntity<DataGrid<Self>>, item: Option<Item>, cx: &mut App) {
        let _ = grid.update(cx, |grid, cx| {
            if grid.delegate().picked != item {
                grid.delegate_mut().picked = item;
                Self::place(grid, cx);
            }
        });
    }

    /// `item` dragged with the pointer at `at`: its top left goes where the
    /// pointer took it from, pinned to the cell there.
    fn moved(grid: &WeakEntity<DataGrid<Self>>, item: Item, at: Point<Pixels>, cx: &mut App) {
        let _ = grid.update(cx, |grid, cx| {
            let top_left = at - grid.delegate().grab;
            let Some(anchor) = grid.anchor_at(top_left) else {
                return;
            };
            match item {
                Item::Chart => grid.delegate_mut().chart = anchor,
                Item::Picture => {
                    // Its box as it is on screen, pinned again at both
                    // corners.
                    let id = ElementId::from(Item::Picture.id());
                    let Some(bounds) = grid.float_bounds(&id) else {
                        return;
                    };
                    let Some(corner) =
                        grid.anchor_at(top_left + point(bounds.size.width, bounds.size.height))
                    else {
                        return;
                    };
                    grid.delegate_mut().picture = (anchor, corner);
                }
            }
            Self::place(grid, cx);
        });
    }
}

/// The frame both items are drawn in: picked with a click, moved with a
/// drag, outlined in the accent while hovered or picked.
fn frame(
    item: Item,
    grid: &WeakEntity<DataGrid<Board>>,
    picked: bool,
    said: SharedString,
    cx: &App,
) -> Stateful<Div> {
    // The look's light accent, which reads on the sheet's white paper.
    let accent = neo_look::light_primary(cx);
    let (press, moving) = (grid.clone(), grid.clone());
    div()
        .id(SharedString::from(format!("{}-body", item.id())))
        .role(Role::Image)
        .aria_label(said)
        .relative()
        .size_full()
        .border_1()
        .border_color(if picked { accent } else { rgb(0xbfbfbf).into() })
        .hover(move |this| this.border_color(accent))
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            // Where in the item the pointer took it, for a drag.
            let _ = press.update(cx, |grid, _| {
                if let Some(bounds) = grid.float_bounds(&item.id().into()) {
                    grid.delegate_mut().grab = event.position - bounds.origin;
                }
            });
            Board::pick(&press, Some(item), cx)
        })
        .on_drag(Moving(item), |_, _, _, cx| cx.new(|_| Unseen))
        .on_drag_move::<Moving>(move |event, _, cx| {
            if *event.drag(cx) == Moving(item) {
                Board::moved(&moving, item, event.event.position, cx);
            }
        })
}

/// Squares on the corners of a picked item, half past it, drawn over what
/// the item shows.
fn handles(picked: bool, cx: &App) -> Vec<Div> {
    // The look's light accent, which reads on the sheet's white paper.
    let accent = neo_look::light_primary(cx);
    let side = px(7.);
    let corners = if picked {
        &[(0., 0.), (1., 0.), (0., 1.), (1., 1.)][..]
    } else {
        &[]
    };
    corners
        .iter()
        .map(|(x, y)| {
            div()
                .absolute()
                .left(relative(*x))
                .top(relative(*y))
                .ml(-side / 2.)
                .mt(-side / 2.)
                .size(side)
                .bg(rgb(0xffffff))
                .border_1()
                .border_color(accent)
        })
        .collect()
}

/// The bar chart of the sales, drawn with boxes: bars in Excel's blue,
/// scaled to the most, with the months under them, at the grid's zoom.
fn chart(grid: &WeakEntity<DataGrid<Board>>, cx: &App) -> AnyElement {
    let Some(entity) = grid.upgrade() else {
        return div().into_any_element();
    };
    let sheet = entity.read(cx);
    let zoom = sheet.zoom();
    let board = sheet.delegate();
    let most = board.sales.iter().copied().max().unwrap_or(1).max(1) as f32;
    let ink = rgb(0x404040);
    let bars = board.sales.iter().zip(&board.months).map(|(sales, month)| {
        v_flex()
            .flex_1()
            .h_full()
            .items_center()
            .justify_end()
            .gap(px(2. * zoom))
            .child(
                div()
                    .w(relative(0.6))
                    .h(relative(*sales as f32 / most * 0.85))
                    .bg(rgb(0x4472c4)),
            )
            .child(
                div()
                    .text_size(px(9. * zoom))
                    .text_color(ink)
                    .child(month.clone()),
            )
    });
    frame(
        Item::Chart,
        grid,
        board.picked == Some(Item::Chart),
        ui_text!("sample.grid_floats.chart"),
        cx,
    )
    .bg(rgb(0xffffff))
    .p(px(8. * zoom))
    .child(
        v_flex()
            .size_full()
            .gap(px(4. * zoom))
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_size(px(13. * zoom))
                    .text_color(ink)
                    .child(ui_text!("sample.grid_floats.chart")),
            )
            .child(
                h_flex()
                    .flex_1()
                    .w_full()
                    .border_b_1()
                    .border_color(rgb(0xd9d9d9))
                    .children(bars),
            ),
    )
    .children(handles(board.picked == Some(Item::Chart), cx))
    .into_any_element()
}

/// A picture, drawn with boxes: a sky, a sun and a hill, with its caption.
fn picture(grid: &WeakEntity<DataGrid<Board>>, cx: &App) -> AnyElement {
    let Some(entity) = grid.upgrade() else {
        return div().into_any_element();
    };
    let sheet = entity.read(cx);
    let zoom = sheet.zoom();
    let picked = sheet.delegate().picked == Some(Item::Picture);
    frame(
        Item::Picture,
        grid,
        picked,
        ui_text!("sample.grid_floats.picture"),
        cx,
    )
    .child(
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .bg(rgb(0xbfe3f5))
            .child(
                div()
                    .absolute()
                    .top(relative(0.14))
                    .right(relative(0.14))
                    .size(px(28. * zoom))
                    .rounded_full()
                    .bg(rgb(0xffd966)),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(-0.2))
                    .bottom(relative(-0.5))
                    .w(relative(1.0))
                    .h(relative(0.95))
                    .rounded_full()
                    .bg(rgb(0x8fbf7a)),
            )
            .child(
                div()
                    .absolute()
                    .right(relative(-0.3))
                    .bottom(relative(-0.6))
                    .w(relative(1.1))
                    .h(relative(0.95))
                    .rounded_full()
                    .bg(rgb(0x6fa35c)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .px(px(6. * zoom))
                    .py(px(2. * zoom))
                    .bg(rgba(0x00000066))
                    .text_size(px(11. * zoom))
                    .text_color(rgb(0xffffff))
                    .child(ui_text!("sample.grid_floats.picture")),
            ),
    )
    .children(handles(picked, cx))
    .into_any_element()
}

impl GridDelegate for Board {
    fn cell(&self, at: GridCell, _: &App) -> Option<CellView> {
        let heading = || {
            Arc::new(CellLook {
                bold: true,
                fill: Some(rgb(0xf2f2f2).into()),
                align: CellAlign::Center,
                ..CellLook::default()
            })
        };
        match (at.row, at.col) {
            (0, 0) => Some(CellView::text(ui_text!("sample.grid_floats.month")).look(heading())),
            (0, 1) => Some(CellView::text(ui_text!("sample.grid_floats.sales")).look(heading())),
            (row @ 1..=12, 0) => self
                .months
                .get(row as usize - 1)
                .map(|month| CellView::text(month.clone())),
            (row @ 1..=12, 1) => Some(CellView::number(self.sales[row as usize - 1].to_string())),
            _ => None,
        }
    }
}

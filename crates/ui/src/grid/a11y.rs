// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a screen reader hears of a grid that is painted, not built of
//! elements: the cells and headers in view as nodes of their own beside the
//! active cell (a real element the grid's focus points at), a cell's
//! button said after it with its key, and a polite line that says what is
//! selected.

use gpui_kit::accesskit::{self, HasPopup, Live, Node, Role};
use gpui_kit::{A11ySubtreeBuilder, App, Bounds, Pixels, SharedString};

use super::DataGrid;
use super::delegate::GridDelegate;
use super::frame::shown;
use super::hit::Geometry;
use super::types::{GridCell, GridRange, a1_range};
use crate::ui_text;

/// One node a frame adds: what it is, what it says, where.
pub(crate) struct A11yNode {
    key: (u8, u32, u32),
    role: Role,
    label: SharedString,
    row: Option<usize>,
    col: Option<usize>,
    selected: Option<bool>,
    live: bool,
    bounds: Option<Bounds<Pixels>>,
    /// What a cell's button opens, said after the cell, and its key.
    button: Option<SharedString>,
}

/// The key that opens a cell's button, as a screen reader names keys.
pub(crate) const BUTTON_KEY: &str = "Alt+ArrowDown";

impl<D: GridDelegate> DataGrid<D> {
    /// The nodes for the cells and headers in view (all but the active
    /// cell, which is an element of its own) and the line on the selection.
    pub(crate) fn a11y_nodes(
        &self,
        geometry: &Geometry,
        scale: f32,
        cx: &App,
    ) -> (f32, Vec<A11yNode>) {
        let mut nodes = Vec::new();
        let header = usize::from(self.headers);
        let active = self.selection.active();
        let active_range = self.merges.at(active).unwrap_or(GridRange::cell(active));
        let panes = geometry.panes(&self.rows, &self.cols);
        for pane in &panes {
            for row in shown(&self.rows, pane.rows.clone()) {
                for col in shown(&self.cols, pane.cols.clone()) {
                    let at = GridCell::new(row, col);
                    if active_range.contains(at) || self.merges.covers(at) {
                        continue;
                    }
                    let range = self.merges.at(at).unwrap_or(GridRange::cell(at));
                    let button = self.drawn_button(range.start);
                    nodes.push(A11yNode {
                        key: (0, row, col),
                        role: Role::GridCell,
                        label: self.delegate.cell_label(at, cx),
                        row: Some(row as usize + header),
                        col: Some(col as usize + header),
                        selected: Some(self.selection.contains(at)),
                        live: false,
                        bounds: Some(geometry.range_bounds(&self.rows, &self.cols, range)),
                        button,
                    });
                }
            }
        }
        if self.headers {
            let mut cols_seen = Vec::new();
            let mut rows_seen = Vec::new();
            for pane in &panes {
                if !cols_seen.contains(&pane.cols) {
                    cols_seen.push(pane.cols.clone());
                    for col in shown(&self.cols, pane.cols.clone()) {
                        nodes.push(A11yNode {
                            key: (1, 0, col),
                            role: Role::ColumnHeader,
                            label: self.delegate.column_label(col, cx),
                            row: Some(0),
                            col: Some(col as usize + header),
                            selected: None,
                            live: false,
                            bounds: None,
                            button: None,
                        });
                    }
                }
                if !rows_seen.contains(&pane.rows) {
                    rows_seen.push(pane.rows.clone());
                    for row in shown(&self.rows, pane.rows.clone()) {
                        nodes.push(A11yNode {
                            key: (2, row, 0),
                            role: Role::RowHeader,
                            label: self.delegate.row_label(row, cx),
                            row: Some(row as usize + header),
                            col: Some(0),
                            selected: None,
                            live: false,
                            bounds: None,
                            button: None,
                        });
                    }
                }
            }
        }
        let bounds = self.selection.bounds();
        let said = if self.selection.is_single(&self.merges) {
            SharedString::default()
        } else if self.selection.ranges().len() == 1 {
            ui_text!("grid.selected", range = a1_range(bounds))
        } else {
            let ranges: Vec<String> = self
                .selection
                .ranges()
                .iter()
                .map(|range| a1_range(*range).to_string())
                .collect();
            ui_text!("grid.selected", range = ranges.join(", "))
        };
        nodes.push(A11yNode {
            key: (3, 0, 0),
            role: Role::Status,
            label: said,
            row: None,
            col: None,
            selected: None,
            live: true,
            bounds: None,
            button: None,
        });
        (scale, nodes)
    }
}

/// Adds `nodes` under the grid's own node, their bounds in device pixels
/// at `scale`.
pub(crate) fn push((scale, nodes): (f32, Vec<A11yNode>), builder: &mut A11ySubtreeBuilder) {
    // Ctrl+click selects more than one range.
    builder.parent_node().set_multiselectable();
    for made in nodes {
        let id = builder.synthetic_node_id(made.key);
        let mut node = Node::new(made.role);
        if !made.label.is_empty() {
            node.set_label(made.label.to_string());
        }
        if let Some(row) = made.row {
            node.set_row_index(row);
        }
        if let Some(col) = made.col {
            node.set_column_index(col);
        }
        if let Some(selected) = made.selected {
            node.set_selected(selected);
        }
        if made.live {
            node.set_live(Live::Polite);
        }
        if let Some(button) = made.button {
            node.set_has_popup(HasPopup::Menu);
            node.set_description(button.to_string());
            node.set_keyboard_shortcut(BUTTON_KEY);
        }
        if let Some(bounds) = made.bounds {
            let scale = f64::from(scale);
            node.set_bounds(accesskit::Rect {
                x0: f64::from(bounds.left()) * scale,
                y0: f64::from(bounds.top()) * scale,
                x1: f64::from(bounds.right()) * scale,
                y1: f64::from(bounds.bottom()) * scale,
            });
        }
        builder.push_child(id, node);
    }
}

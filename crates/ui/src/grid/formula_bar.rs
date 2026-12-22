// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The bar over a sheet: the name box, ✗ and ✓ while editing, fx, and the
//! active cell's contents, edited there as in the cell.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{InputBase, RoleOverride, TestSupportExt as _, Textarea as BaseTextarea};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CONTROL_SM, FORMULA_BAR_LINES, NAME_BOX};

use super::edit::{CellEdit, EDITOR_CONTEXT, EditAsk, EditSurface, with_editor_keys};
use super::types::CommitMove;
use crate::input::field_accessibility;
use crate::select::{ComboBox, ComboFilter, SelectSize};
use crate::{Button, ui_text};

/// The key context of the bar.
const BAR_CONTEXT: &str = "FormulaBar";

actions!(formula_bar, [ExpandBar]);

/// Binds Ctrl+Shift+U in the bar, which expands or collapses it. Once,
/// from the grid's.
pub(crate) fn bind_bar_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "ctrl-shift-u",
        ExpandBar,
        Some(BAR_CONTEXT),
    )]);
}

type GoTo = Rc<dyn Fn(&str, &mut Window, &mut App) -> Result<(), SharedString>>;
type Expand = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// The formula bar over a [`DataGrid`](super::DataGrid), sharing its
/// [`CellEdit`]: one text field, here or over the cell, never both.
///
/// The name box shows the active cell ("B3"), or the size of the range
/// being dragged ("3R × 2C") until the button is let go, as Excel's does; a
/// name typed into it goes to [`FormulaBar::on_go_to`]. ✗ and ✓ let go of and keep what is being
/// typed; fx asks for a function. The field shows the active cell's
/// contents, its formula with the `=`; a click in it edits the cell there.
/// While the cell is edited over itself, the field shows what is typed,
/// and a click moves the typing here with its text and caret.
///
/// Keys in the field: Enter keeps the text and moves down, Tab right (with
/// Shift up and left), Ctrl+Enter keeps it in every selected cell, Escape
/// lets it go and gives the grid the focus, Alt+Enter breaks the line, and
/// Ctrl+Shift+U anywhere in the bar expands or collapses it.
#[derive(IntoElement)]
pub struct FormulaBar {
    id: ElementId,
    edit: Entity<CellEdit>,
    on_go_to: Option<GoTo>,
    names: Rc<[SharedString]>,
    on_insert_function: Option<Act>,
    expanded: bool,
    on_expand_change: Option<Expand>,
    style: StyleRefinement,
}

impl FormulaBar {
    /// The bar for the grid whose [`DataGrid::edit`](super::DataGrid::edit)
    /// is `edit`.
    pub fn new(id: impl Into<ElementId>, edit: &Entity<CellEdit>) -> Self {
        Self {
            id: id.into(),
            edit: edit.clone(),
            on_go_to: None,
            names: Rc::from(Vec::new()),
            on_insert_function: None,
            expanded: false,
            on_expand_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// What a name typed into the name box, with Enter, does: the owner
    /// selects the cell, range or name it means. `Err` says why it can't:
    /// the text stays, the message shows under the box. On `Ok` the grid
    /// takes the focus.
    pub fn on_go_to(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) -> Result<(), SharedString> + 'static,
    ) -> Self {
        self.on_go_to = Some(Rc::new(handler));
        self
    }

    /// The defined names the name box lists; with none it has no arrow.
    pub fn names(mut self, names: Rc<[SharedString]>) -> Self {
        self.names = names;
        self
    }

    /// What fx does: the owner offers the functions.
    pub fn on_insert_function(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_insert_function = Some(Rc::new(handler));
        self
    }

    /// Whether the field shows several lines: the owner keeps it.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Called with the expanded state the user asks for: the arrow at the
    /// end, or Ctrl+Shift+U.
    pub fn on_expand_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_expand_change = Some(Rc::new(handler));
        self
    }

    fn part(&self, part: &'static str) -> ElementId {
        (self.id.clone(), part).into()
    }
}

impl Styled for FormulaBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for FormulaBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let edit = self.edit.clone();
        let (editing, surface, name, input) = {
            let edit = edit.read(cx);
            (
                edit.is_editing(),
                edit.surface(),
                edit.name(),
                edit.input().clone(),
            )
        };
        let theme = cx.theme();
        let (border, quiet, background) = (theme.border, theme.muted_foreground, theme.background);
        let foreground = theme.foreground;
        let expanded = self.expanded;
        let lines = if expanded { FORMULA_BAR_LINES } else { 1 };

        // The name box.
        let go_to = self.on_go_to.clone();
        let home = edit.clone();
        let cancel_home = edit.clone();
        let name_box = ComboBox::new(self.part("name-box"), name)
            .suggestions(self.names.clone())
            .filter(ComboFilter::Prefix)
            .size(SelectSize::Small)
            .accessibility_label(ui_text!("grid.name_box"))
            .on_commit(move |typed, window, cx| {
                let went = match &go_to {
                    Some(go_to) => go_to(typed, window, cx),
                    None => Ok(()),
                };
                if went.is_ok() {
                    CellEdit::focus_home(&home, window, cx);
                }
                went
            })
            .on_cancel(move |window, cx| CellEdit::focus_home(&cancel_home, window, cx));

        // ✗, ✓ and fx.
        let cancel_edit = edit.clone();
        let cancel = Button::new(self.part("cancel"))
            .ghost()
            .xsmall()
            .icon(IconName::X)
            .accessibility_label(ui_text!("grid.cancel"))
            .tooltip(ui_text!("grid.cancel"))
            .disabled(!editing)
            .on_click(move |_, window, cx| {
                CellEdit::ask(&cancel_edit, EditAsk::Cancel, window, cx)
            });
        let enter_edit = edit.clone();
        let enter = Button::new(self.part("enter"))
            .ghost()
            .xsmall()
            .icon(IconName::Check)
            .accessibility_label(ui_text!("grid.enter"))
            .tooltip(ui_text!("grid.enter"))
            .disabled(!editing)
            .on_click(move |_, window, cx| {
                let ask = EditAsk::Commit {
                    then: CommitMove::Stay,
                    to_selection: false,
                };
                CellEdit::ask(&enter_edit, ask, window, cx)
            });
        let insert = self.on_insert_function.clone();
        let function = Button::new(self.part("function"))
            .ghost()
            .xsmall()
            .accessibility_label(ui_text!("grid.insert_function"))
            .tooltip(ui_text!("grid.insert_function"))
            .disabled(insert.is_none())
            .child(div().italic().child("fx"))
            .on_click(move |_, window, cx| {
                if let Some(insert) = &insert {
                    insert(window, cx);
                }
            });

        // The field, while it is here; else what the cell is typing.
        let here = !editing || surface == Some(EditSurface::Bar);
        let field = if here {
            edit.update(cx, |edit, cx| {
                edit.show_in_field(window, cx);
                edit.set_rows(lines, lines, cx);
            });
            // The references in the colours of their boxes, readable on the
            // bar; none while nothing is edited.
            CellEdit::colour_field(&edit, background, foreground, cx);
            let focused = input.read(cx).focus_handle(cx).is_focused(window);
            input.update(cx, |state, _| {
                let accessibility = field_accessibility(
                    &state.presentation(),
                    Role::TextInput,
                    Some(ui_text!("grid.formula")),
                );
                state.set_accessibility(accessibility);
            });
            with_editor_keys(
                div()
                    .id(self.part("formula"))
                    .test_support()
                    .key_context(EDITOR_CONTEXT)
                    .flex_1()
                    .min_w_0(),
                &edit,
            )
            .child(
                InputBase::new((self.id.clone(), "formula-field"))
                    .focused(focused)
                    .w_full()
                    .min_w_0()
                    .flex()
                    .role(RoleOverride::Presentational)
                    .child(BaseTextarea::new(&input)),
            )
            .into_any_element()
        } else {
            let to_bar = edit.clone();
            div()
                .id(self.part("formula-mirror"))
                .test_support()
                .flex_1()
                .min_w_0()
                .cursor_text()
                .when(!expanded, |this| this.whitespace_nowrap().overflow_hidden())
                .child(edit.read(cx).mirror(background, foreground, cx))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    CellEdit::ask(&to_bar, EditAsk::Surface(EditSurface::Bar), window, cx);
                })
                .into_any_element()
        };

        let change = self.on_expand_change.clone();
        let flip = change.clone();
        let toggle = Button::new(self.part("expand"))
            .ghost()
            .xsmall()
            .icon(if expanded {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            })
            .accessibility_label(if expanded {
                ui_text!("grid.collapse")
            } else {
                ui_text!("grid.expand")
            })
            .accessibility_expanded(expanded)
            .disabled(change.is_none())
            .on_click(move |_, window, cx| {
                if let Some(change) = &change {
                    change(!expanded, window, cx);
                }
            });

        let rule = || div().w(px(1.)).self_stretch().my_1().bg(border);
        let mut bar = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Toolbar)
            .aria_label(ui_text!("grid.formula_bar"))
            .key_context(BAR_CONTEXT)
            .on_action(move |_: &ExpandBar, window, cx| {
                if let Some(flip) = &flip {
                    flip(!expanded, window, cx);
                }
            })
            .flex()
            .items_start()
            .gap_1()
            .w_full()
            .min_h(CONTROL_SM)
            .px_1()
            .py(px(2.))
            .bg(background)
            .border_b_1()
            .border_color(border)
            .text_size(BODY)
            .child(div().w(NAME_BOX).flex_shrink_0().child(name_box))
            .child(rule())
            // Each part is as tall as the name box at least and centres what
            // it holds, so that one line of the formula, the name and the
            // buttons sit on one line; the bar keeps to the top as it opens.
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .min_h(CONTROL_SM)
                    .text_color(quiet)
                    .child(cancel)
                    .child(enter)
                    .child(function),
            )
            .child(rule())
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .min_h(CONTROL_SM)
                    .items_center()
                    .px_1()
                    .line_height(relative(1.45))
                    .child(field),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .min_h(CONTROL_SM)
                    .child(toggle),
            );
        bar.style().refine(&self.style);
        bar
    }
}

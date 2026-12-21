// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A ribbon group: its commands over its name, a rule after it, and the
//! button its commands fold into when the window is too narrow for them.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, RIBBON_BODY, RIBBON_LABEL, RIBBON_LAUNCHER, RIBBON_ROW};

use super::button::RibbonButton;
use crate::Button;

type Launch = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
pub(super) type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Small controls stacked in the rows of a group's body, each child one row,
/// as Word stacks cut, copy and the format painter. Three rows fill the
/// body; two, such as the font list over bold and italic, sit evenly spaced
/// in it.
pub fn ribbon_rows() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .h(RIBBON_BODY)
        .justify_evenly()
}

/// One row of small controls, the height of a `compact` button.
pub fn ribbon_row() -> Div {
    div()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .h(RIBBON_ROW)
        .gap_0p5()
}

/// One group of a ribbon tab: the commands it shows, in a row, and its name
/// under them. When the ribbon is too narrow, the group folds into a large
/// button named after it that opens the same commands.
pub struct RibbonGroup {
    pub(super) id: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    launcher: Option<(SharedString, Launch)>,
    pub(super) fold_order: Option<usize>,
    children: Vec<AnyElement>,
}

impl RibbonGroup {
    /// `id` must differ from the other groups of the same tab.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            launcher: None,
            fold_order: None,
            children: Vec::new(),
        }
    }

    /// The icon of the button the group folds into.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// The small button at the end of the group's name that opens the dialog
    /// with all of its settings; `tooltip` names that dialog.
    pub fn launcher(
        mut self,
        tooltip: impl Into<SharedString>,
        open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.launcher = Some((tooltip.into(), Rc::new(open)));
        self
    }

    /// When the group folds, among the groups given an order: the lowest
    /// first. Groups without one fold after them, from the last to the first.
    pub fn fold_order(mut self, order: usize) -> Self {
        self.fold_order = Some(order);
        self
    }

    pub(super) fn element_id(&self, part: &str) -> ElementId {
        ElementId::Name(SharedString::from(format!(
            "ribbon-group-{}{part}",
            self.id
        )))
    }

    /// The group with its commands showing.
    pub(super) fn render_open(self, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let id = self.element_id("");
        let launcher_id = self.element_id("-launcher");
        let launcher = self.launcher.map(|(tooltip, open)| {
            Button::new(launcher_id)
                .ghost()
                .xsmall()
                .icon(Icon::new(IconName::SquareArrowOutDownRight).size(rems(0.625)))
                .accessibility_label(tooltip.clone())
                .tooltip(tooltip)
                .h(RIBBON_LAUNCHER)
                .w(RIBBON_LAUNCHER)
                .on_click(move |event, window, cx| open(event, window, cx))
        });
        div()
            .id(id)
            .role(Role::Group)
            .aria_label(self.label.clone())
            .test_support()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .px_1p5()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_shrink_0()
                    .h(RIBBON_BODY)
                    .items_center()
                    .gap_1()
                    .children(self.children),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_row()
                    .h(RIBBON_LABEL)
                    .items_center()
                    .justify_center()
                    // Room for the launcher at the end, on both sides so the
                    // name stays centred.
                    .when(launcher.is_some(), |line| line.px(RIBBON_LAUNCHER))
                    .text_size(CAPTION)
                    .text_color(theme.muted_foreground)
                    .whitespace_nowrap()
                    .child(self.label)
                    .when_some(launcher, |line, launcher| {
                        line.child(div().absolute().right_0().child(launcher))
                    }),
            )
            .into_any_element()
    }

    /// The group folded into one large button that opens it. Whether it is
    /// open is the ribbon's, which closes it once a command has run.
    pub(super) fn render_folded(
        self,
        shown: bool,
        on_open_change: OpenChange,
        cx: &App,
    ) -> AnyElement {
        let id = self.element_id("-folded");
        let button_id = self.element_id("-fold");
        let label = self.label.clone();
        let icon = self
            .icon
            .clone()
            .unwrap_or_else(|| Icon::new(IconName::LayoutGrid));
        let popover_id = self.element_id("-popover");
        let open = self.render_open(cx);
        div()
            .id(id)
            .flex()
            .flex_shrink_0()
            .px_1p5()
            .child(
                Popover::new(popover_id)
                    .open(shown)
                    .on_open_change(move |open, window, cx| on_open_change(open, window, cx))
                    .p_1()
                    .trigger(
                        RibbonButton::new(button_id, icon, label)
                            .caret()
                            .h(RIBBON_BODY + RIBBON_LABEL),
                    )
                    .child(open),
            )
            .into_any_element()
    }
}

impl ParentElement for RibbonGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

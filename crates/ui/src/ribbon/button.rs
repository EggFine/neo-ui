// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A ribbon's own buttons: the large one, an icon over its label as tall as
//! the group, and the split one, whose body runs a command and whose arrow
//! opens choices for it. Small buttons are the ordinary [`crate::Button`],
//! `compact` and `ghost`, three to a column.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::{Icon, Selectable};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, RIBBON_ARROW, RIBBON_BODY, RIBBON_ICON, RIBBON_LARGE_MIN, RIBBON_ROW};

use crate::{Button, Menu};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type MenuBuilder = Rc<dyn Fn(Menu, &mut Window, &mut App) -> Menu>;
type ArrowWrapper = Box<dyn FnOnce(Button) -> AnyElement>;

/// The little arrow that says a button opens something.
fn caret() -> Icon {
    Icon::new(IconName::ChevronDown)
        .size(rems(0.75))
        .flex_shrink_0()
}

/// A label under a large icon, with the arrow after it when the button opens
/// something.
fn label_line(label: SharedString, caret_shown: bool) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_0p5()
        .text_size(CAPTION)
        .whitespace_nowrap()
        .child(label)
        .when(caret_shown, |line| line.child(caret()))
}

/// A large ribbon button: its icon over its label, the height of the group's
/// body. Give it [`RibbonButton::caret`] when it opens a menu
/// (`.dropdown_menu(...)`) or a popover rather than running a command.
#[derive(IntoElement)]
pub struct RibbonButton {
    button: Button,
    icon: Icon,
    label: SharedString,
    caret: bool,
}

impl RibbonButton {
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl Into<Icon>,
        label: impl Into<SharedString>,
    ) -> Self {
        let label = label.into();
        Self {
            button: Button::new(id)
                .ghost()
                .xsmall()
                .accessibility_label(label.clone()),
            icon: icon.into(),
            label,
            caret: false,
        }
    }

    /// Shows the arrow that says the button opens a menu or a popover.
    pub fn caret(mut self) -> Self {
        self.caret = true;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip(tooltip);
        self
    }

    /// The name a screen reader gives it, when not its label.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.button = self.button.accessibility_label(said);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    /// Whether it is on, for a command that toggles, or its menu is open.
    pub fn selected(mut self, selected: bool) -> Self {
        self.button = self.button.selected(selected);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }
}

impl Selectable for RibbonButton {
    fn selected(self, selected: bool) -> Self {
        RibbonButton::selected(self, selected)
    }

    fn is_selected(&self) -> bool {
        self.button.is_selected()
    }
}

impl Styled for RibbonButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}

impl InteractiveElement for RibbonButton {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.button.interactivity()
    }
}

impl DropdownMenu for RibbonButton {}

impl RenderOnce for RibbonButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut button = self.button;
        // What the caller styled wins over the shape set here.
        let asked = std::mem::take(button.style());
        let mut button = button
            .h(RIBBON_BODY)
            .min_w(RIBBON_LARGE_MIN)
            .px_1()
            .flex_col()
            .justify_start()
            .pt_1()
            .gap_1()
            .child(self.icon.size(RIBBON_ICON).flex_shrink_0())
            .child(label_line(self.label, self.caret));
        button.style().refine(&asked);
        button
    }
}

/// A split button, as Word's paste and font colour are: the body runs the
/// command, the arrow beside or under it opens its choices. Small, it is an
/// icon and an arrow in a row of small controls; [`RibbonSplitButton::large`],
/// an icon over its label with the arrow, as tall as the group.
#[derive(IntoElement)]
pub struct RibbonSplitButton {
    id: SharedString,
    icon: Icon,
    label: SharedString,
    large: bool,
    tooltip: Option<SharedString>,
    arrow_label: Option<SharedString>,
    disabled: bool,
    selected: bool,
    on_click: Option<ClickHandler>,
    arrow: Option<ArrowWrapper>,
}

impl RibbonSplitButton {
    /// `label` names the command; a small split button shows only its icon.
    /// The body's id is `id`, the arrow's `{id}-arrow`.
    pub fn new(
        id: impl Into<SharedString>,
        icon: impl Into<Icon>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            label: label.into(),
            large: false,
            tooltip: None,
            arrow_label: None,
            disabled: false,
            selected: false,
            on_click: None,
            arrow: None,
        }
    }

    /// Icon over label, as tall as the group's body.
    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    /// What pointing at the body says, such as its shortcut.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// The arrow's name and tooltip; by default "<label> options", so a screen
    /// reader can tell the two halves apart.
    pub fn arrow_label(mut self, label: impl Into<SharedString>) -> Self {
        self.arrow_label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the command is on, for one that toggles.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// The arrow drops the [`Menu`] `builder` fills, as
    /// [`crate::DropdownMenu::dropdown_menu`] does: said afresh each time it
    /// opens, and a command runs once it has closed.
    pub fn menu(self, builder: impl Fn(Menu, &mut Window, &mut App) -> Menu + 'static) -> Self {
        let builder: MenuBuilder = Rc::new(builder);
        self.with_arrow(move |arrow| {
            crate::DropdownMenu::dropdown_menu(arrow, move |menu, window, cx| {
                builder(menu, window, cx)
            })
            .into_any_element()
        })
    }

    /// The arrow, as `wrap` makes it: such as the trigger of a popover of
    /// colours, `|arrow| Popover::new("colours").trigger(arrow).child(...)`.
    pub fn with_arrow(mut self, wrap: impl FnOnce(Button) -> AnyElement + 'static) -> Self {
        self.arrow = Some(Box::new(wrap));
        self
    }
}

impl RenderOnce for RibbonSplitButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let arrow_label = self
            .arrow_label
            .unwrap_or_else(|| split_arrow_label(&self.label));
        let body_id = ElementId::Name(self.id.clone());
        let arrow_id = ElementId::Name(format!("{}-arrow", self.id).into());
        let disabled = self.disabled;
        let body = Button::new(body_id)
            .ghost()
            .compact()
            .accessibility_label(self.label.clone())
            .disabled(disabled)
            .selected(self.selected)
            .when_some(self.tooltip, |body, tooltip| body.tooltip(tooltip))
            .when_some(self.on_click, |body, on_click| {
                body.on_click(move |event, window, cx| on_click(event, window, cx))
            });
        let arrow = Button::new(arrow_id)
            .ghost()
            .compact()
            .accessibility_label(arrow_label.clone())
            .tooltip(arrow_label)
            .disabled(disabled);

        let (body, arrow) = if self.large {
            (
                body.w_full()
                    .h(RIBBON_BODY - RIBBON_ROW)
                    .rounded_bl(px(0.))
                    .rounded_br(px(0.))
                    .child(self.icon.size(RIBBON_ICON).flex_shrink_0()),
                arrow
                    .w_full()
                    .px_1()
                    .rounded_tl(px(0.))
                    .rounded_tr(px(0.))
                    .child(label_line(self.label, true)),
            )
        } else {
            (
                body.w(RIBBON_ROW)
                    .px_0()
                    .rounded_tr(px(0.))
                    .rounded_br(px(0.))
                    .child(self.icon.size(rems(0.875)).flex_shrink_0()),
                arrow
                    .w(RIBBON_ARROW)
                    .px_0()
                    .rounded_tl(px(0.))
                    .rounded_bl(px(0.))
                    .child(caret()),
            )
        };
        let arrow = match self.arrow {
            Some(wrap) => wrap(arrow),
            None => arrow.into_any_element(),
        };
        div()
            .id(ElementId::Name(format!("{}-split", self.id).into()))
            .flex()
            .flex_shrink_0()
            .when(self.large, |split| {
                split.flex_col().h(RIBBON_BODY).min_w(RIBBON_LARGE_MIN)
            })
            .when(!self.large, |split| split.flex_row().h(RIBBON_ROW))
            .child(body)
            .child(arrow)
    }
}

/// The name a split button's arrow gets when the app gives it none.
fn split_arrow_label(label: &str) -> SharedString {
    SharedString::from(rust_i18n::t!("ribbon.split_options", label = label).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn the_arrow_of_a_split_button_has_a_name_of_its_own() {
        let locale = crate::test_locale("en");
        assert_eq!(
            split_arrow_label("Font Color").as_ref(),
            "Font Color options"
        );
        locale.set("zh-CN");
        assert_eq!(split_arrow_label("字体颜色").as_ref(), "字体颜色选项");
    }
}

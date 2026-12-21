// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A backstage: the page a ribbon's application tab opens, as Word's 文件
//! does. It covers the window under the title bar: on the left, a column of
//! commands that starts with a back arrow; on the right, the chosen page
//! under its name.
//!
//! - A page item ([`BackstageItem::page`]) shows its page; a command item
//!   ([`BackstageItem::command`]) runs at once, as Word's 保存 does.
//! - The back arrow and Escape go back to the document
//!   ([`Backstage::on_back`]).
//! - The application owns whether the backstage is open and which page
//!   shows, and builds only that page's content, as the backstage's
//!   children. Give it a focus handle ([`Backstage::focus`]) and focus it on
//!   opening, so that Escape reaches it; on going back, give the focus back
//!   to the document.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BACKSTAGE_NAV, BODY, CONTROL_LG, PAGE_TITLE};

use crate::{Button, ui_text};

type BackHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One entry in a backstage's column: a page it shows, or a command it runs
/// at once.
pub struct BackstageItem {
    id: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    tooltip: Option<SharedString>,
    disabled: bool,
    command: Option<ClickHandler>,
}

impl BackstageItem {
    /// A page: choosing it shows it, under its label. Its button's id is
    /// `{backstage}-{id}`.
    pub fn page(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            tooltip: None,
            disabled: false,
            command: None,
        }
    }

    /// A command, run at once, with no page of its own.
    pub fn command(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            command: Some(Rc::new(on_click)),
            ..Self::page(id, label)
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// What pointing at it says, such as its shortcut.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

enum Entry {
    Item(Box<BackstageItem>),
    Separator,
}

/// The page a ribbon's application tab opens; see the module's description.
#[derive(IntoElement)]
pub struct Backstage {
    id: SharedString,
    entries: Vec<Entry>,
    selected: Option<SharedString>,
    focus: Option<FocusHandle>,
    on_back: Option<BackHandler>,
    on_select: Option<SelectHandler>,
    children: Vec<AnyElement>,
}

impl Backstage {
    /// The backstage's id; its back arrow's is `{id}-back`, and the page's
    /// `{id}-page`.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            entries: Vec::new(),
            selected: None,
            focus: None,
            on_back: None,
            on_select: None,
            children: Vec::new(),
        }
    }

    pub fn item(mut self, item: BackstageItem) -> Self {
        self.entries.push(Entry::Item(Box::new(item)));
        self
    }

    /// A line between two runs of items, as Word has between 打印 and
    /// 共享.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// The page showing, by its item's id.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// Where the focus is while the backstage is open, for Escape to reach
    /// it. Clicking an empty part of it takes the focus back there.
    pub fn focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// The back arrow or Escape: back to the document.
    pub fn on_back(mut self, on_back: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(on_back));
        self
    }

    /// A page item was chosen, with its id.
    pub fn on_select(
        mut self,
        on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }
}

impl ParentElement for Backstage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Backstage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (nav_background, page_background, border) =
            (theme.sidebar, theme.background, theme.border);
        let id = self.id;
        let back_label = ui_text!("ribbon.back");
        let title = self.selected.as_ref().and_then(|selected| {
            self.entries.iter().find_map(|entry| match entry {
                Entry::Item(item) if &item.id == selected && item.command.is_none() => {
                    Some(item.label.clone())
                }
                _ => None,
            })
        });

        let on_back = self.on_back;
        let back = Button::new(SharedString::from(format!("{id}-back")))
            .ghost()
            .icon(IconName::ArrowLeft)
            .accessibility_label(back_label.clone())
            .tooltip(crate::with_shortcut(&back_label, "Esc"))
            .size(CONTROL_LG)
            .when_some(on_back.clone(), |button, on_back| {
                button.on_click(move |_, window, cx| on_back(window, cx))
            });

        let selected = self.selected;
        let on_select = self.on_select;
        let items = self.entries.into_iter().map(|entry| match entry {
            Entry::Separator => div().h_px().mx_4().my_2().bg(border).into_any_element(),
            Entry::Item(item) => {
                let item = *item;
                let shown = item.command.is_none() && selected.as_ref() == Some(&item.id);
                let page = item.id.clone();
                let command = item.command;
                let on_select = on_select.clone();
                Button::new(SharedString::from(format!("{id}-{}", item.id)))
                    .ghost()
                    .when_some(item.icon, |button, icon| button.icon(icon))
                    .label(item.label)
                    .selected(shown)
                    .when(command.is_none(), |button| button.aria_selected(shown))
                    .disabled(item.disabled)
                    .when_some(item.tooltip, |button, tooltip| button.tooltip(tooltip))
                    .h(CONTROL_LG)
                    .w_full()
                    .justify_start()
                    .px_4()
                    .on_click(move |event, window, cx| match (&command, &on_select) {
                        (Some(command), _) => command(event, window, cx),
                        (None, Some(on_select)) => on_select(&page, window, cx),
                        (None, None) => {}
                    })
                    .into_any_element()
            }
        });

        let nav = v_flex()
            .id(SharedString::from(format!("{id}-nav")))
            .w(BACKSTAGE_NAV)
            .h_full()
            .flex_shrink_0()
            .overflow_y_scroll()
            .bg(nav_background)
            .border_r_1()
            .border_color(border)
            .px_2()
            .py_3()
            .gap_1()
            .child(div().pb_2().child(back))
            .children(items)
            .test_support();

        let page = v_flex()
            .id(SharedString::from(format!("{id}-page")))
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .px_10()
            .py_8()
            .gap_6()
            .when_some(title, |page, title| {
                page.child(
                    div()
                        .text_size(PAGE_TITLE)
                        .line_height(rems(2.25))
                        .child(title),
                )
            })
            .children(self.children)
            .test_support();

        let focus = self.focus;
        h_flex()
            .id(id)
            .size_full()
            .items_start()
            .bg(page_background)
            .text_size(BODY)
            .when_some(focus, |this, focus| {
                this.track_focus(&focus)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if !focus.contains_focused(window, cx) {
                            window.focus(&focus, cx);
                        }
                    })
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape"
                    && !event.keystroke.modifiers.modified()
                    && let Some(on_back) = &on_back
                {
                    cx.stop_propagation();
                    on_back(window, cx);
                }
            })
            .child(nav)
            .child(page)
            .test_support()
    }
}

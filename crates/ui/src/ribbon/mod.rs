// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A ribbon, the band of commands a word processor has across its top, as
//! Word has it: a row of tabs, and under it the selected tab's commands in
//! named groups.
//!
//! - The application tab (Word's "File") runs a command of its own, such as
//!   opening a menu or a [`Backstage`], and never shows a panel.
//! - A contextual tab, in the accent colour, shows only while what it is for
//!   is at hand, such as a table's tab while the cursor is in a table.
//! - Folded (`collapsed`), only the tabs show; clicking one shows its panel
//!   over the page, and its pin unfolds the ribbon again. The panel closes
//!   when what the commands act on gets the focus back
//!   ([`Ribbon::content_focus`]), as after a command or a click on the page,
//!   but not while a list, palette or dialog it opened has it. Double-clicking
//!   a tab folds and unfolds it. The application owns whether it is folded.
//! - When the window is too narrow for every group, groups fold one by one
//!   into a button that opens them, the last first unless given an order.
//!   Nothing wraps, and nothing is cut off: past folding everything, the
//!   panel scrolls sideways.
//!
//! The application builds only the selected tab's groups.

mod backstage;
mod button;
mod fit;
mod gallery;
mod group;
#[cfg(test)]
mod tests;

pub use backstage::{Backstage, BackstageItem};
pub use button::{RibbonButton, RibbonSplitButton};
pub use gallery::{RibbonGallery, RibbonGalleryItem};
pub use group::{RibbonGroup, ribbon_row, ribbon_rows};

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::{ElementExt as _, ScrollableMask, Tab as BaseTab, Tabs as BaseTabs};
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CONTROL_XS, FAST, RIBBON_BODY, RIBBON_LABEL, RIBBON_TAB, radius_md};

use crate::motion::transition_color;
use crate::{Button, DropdownMenu as _, Menu, keyboard_focus, ui_text};
use fit::{SharedFit, Widths};
use group::OpenChange;

type TabHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type AppHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type CollapseHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type MenuBuilder = Rc<dyn Fn(Menu, &mut Window, &mut App) -> Menu>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TabKind {
    Normal,
    App,
    Contextual,
}

/// One tab of a [`Ribbon`].
pub struct RibbonTab {
    id: SharedString,
    label: SharedString,
    kind: TabKind,
    hidden: bool,
}

impl RibbonTab {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: TabKind::Normal,
            hidden: false,
        }
    }

    /// The application tab, Word's "File": clicking it calls
    /// [`Ribbon::on_app`], or opens [`Ribbon::app_menu`], and never selects it.
    pub fn app(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            kind: TabKind::App,
            ..Self::new(id, label)
        }
    }

    /// A tab that shows only while what it is for is at hand, written in the
    /// accent colour. Showing it does not select it.
    pub fn contextual(mut self) -> Self {
        self.kind = TabKind::Contextual;
        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
}

/// A ribbon: tabs over the selected tab's groups of commands.
#[derive(IntoElement)]
pub struct Ribbon {
    id: ElementId,
    tabs: Vec<RibbonTab>,
    selected: Option<SharedString>,
    collapsed: bool,
    collapse_shortcut: Option<SharedString>,
    groups: Vec<RibbonGroup>,
    on_select: Option<TabHandler>,
    on_app: Option<AppHandler>,
    app_menu: Option<MenuBuilder>,
    on_collapse: Option<CollapseHandler>,
    content_focus: Option<FocusHandle>,
    style: StyleRefinement,
}

impl Ribbon {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            selected: None,
            collapsed: false,
            collapse_shortcut: None,
            groups: Vec::new(),
            on_select: None,
            on_app: None,
            app_menu: None,
            on_collapse: None,
            content_focus: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn tab(mut self, tab: RibbonTab) -> Self {
        self.tabs.push(tab);
        self
    }

    pub fn tabs(mut self, tabs: impl IntoIterator<Item = RibbonTab>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    /// The tab whose groups show, by its id.
    pub fn selected(mut self, id: impl Into<SharedString>) -> Self {
        self.selected = Some(id.into());
        self
    }

    /// The selected tab's groups, left to right.
    pub fn group(mut self, group: RibbonGroup) -> Self {
        self.groups.push(group);
        self
    }

    pub fn groups(mut self, groups: impl IntoIterator<Item = RibbonGroup>) -> Self {
        self.groups.extend(groups);
        self
    }

    /// Whether only the tabs show.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// The key that folds and unfolds the ribbon, as its button's tooltip
    /// shows it, such as "Ctrl+F1". The application binds it.
    pub fn collapse_shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.collapse_shortcut = Some(shortcut.into());
        self
    }

    /// Called with a tab's id when it is clicked.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Called when the application tab is clicked.
    pub fn on_app(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_app = Some(Rc::new(handler));
        self
    }

    /// The [`Menu`] the application tab drops, in place of
    /// [`Ribbon::on_app`]: said afresh each time it opens, as
    /// [`crate::DropdownMenu::dropdown_menu`] says one, and a command runs
    /// once it has closed.
    pub fn app_menu(
        mut self,
        builder: impl Fn(Menu, &mut Window, &mut App) -> Menu + 'static,
    ) -> Self {
        self.app_menu = Some(Rc::new(builder));
        self
    }

    /// Called with whether the ribbon should fold, from a double-click on a
    /// tab or its fold and pin buttons.
    pub fn on_collapse(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_collapse = Some(Rc::new(handler));
        self
    }

    /// The focus of what the commands act on, such as the document. A folded
    /// ribbon's panel, shown for the moment, closes once it has the focus
    /// again, as Word's does after a command: the application puts the focus
    /// back there when a command is done. Without it the panel closes on the
    /// next click outside it.
    pub fn content_focus(mut self, focus: &FocusHandle) -> Self {
        self.content_focus = Some(focus.clone());
        self
    }
}

impl Styled for Ribbon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The ribbon's own passing state: whether a folded ribbon shows its panel,
/// and whether the content has lost the focus since it opened, so that its
/// getting it back closes the panel.
#[derive(Default)]
struct Peek {
    open: bool,
    away: bool,
}

/// Which folded group's commands show, and whether the content has lost the
/// focus since they opened, so that its getting it back, as after a command,
/// closes them as it closes the panel.
#[derive(Default)]
struct FoldOpen {
    group: Option<SharedString>,
    away: bool,
}

/// What a tab looks like: a quiet pill under the pointer, the selected one
/// underlined, a contextual one in the accent colour.
struct TabLook {
    text: Hsla,
    pill: Hsla,
    underline: Option<Hsla>,
}

fn tab_look(kind: TabKind, selected: bool, hovered: bool, cx: &App) -> TabLook {
    let theme = cx.theme();
    let (foreground, muted, primary) = (theme.foreground, theme.muted, theme.primary);
    let pill_hover = if theme.is_dark() {
        muted.opacity(0.5)
    } else {
        muted
    };
    let text = match kind {
        TabKind::Contextual => primary,
        _ if selected || hovered => foreground,
        _ => theme.muted_foreground,
    };
    TabLook {
        text,
        pill: if hovered && !selected {
            pill_hover
        } else {
            gpui_kit::transparent_black()
        },
        underline: selected.then_some(primary),
    }
}

impl Ribbon {
    fn tab_id(&self, tab: &SharedString) -> ElementId {
        ElementId::Name(SharedString::from(format!("ribbon-tab-{tab}")))
    }

    /// Selects `id`, and on a folded ribbon shows its panel; a double-click
    /// folds or unfolds the ribbon.
    fn tab_click(
        id: SharedString,
        collapsed: bool,
        peek: Entity<Peek>,
        content: Option<FocusHandle>,
        on_select: Option<TabHandler>,
        on_collapse: Option<CollapseHandler>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        move |event, window, cx| {
            if event.click_count() >= 2 {
                peek.update(cx, |peek, cx| {
                    peek.open = false;
                    cx.notify();
                });
                if let Some(on_collapse) = &on_collapse {
                    on_collapse(&!collapsed, window, cx);
                }
                return;
            }
            if collapsed {
                let away = content
                    .as_ref()
                    .is_none_or(|content| !content.contains_focused(window, cx));
                peek.update(cx, |peek, cx| {
                    peek.open = true;
                    peek.away = away;
                    cx.notify();
                });
            }
            if let Some(on_select) = &on_select {
                on_select(&id, window, cx);
            }
        }
    }

    fn render_tabs(
        &self,
        peek: &Entity<Peek>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Option<AnyElement>, AnyElement) {
        let radius = radius_md(cx);
        let ring = cx.theme().ring;
        let visible: Vec<&RibbonTab> = self.tabs.iter().filter(|tab| !tab.hidden).collect();
        let listed: Vec<&&RibbonTab> = visible
            .iter()
            .filter(|tab| tab.kind != TabKind::App)
            .collect();
        let count = listed.len();

        let app = visible
            .iter()
            .find(|tab| tab.kind == TabKind::App)
            .map(|tab| {
                let look = tab_look(TabKind::App, false, false, cx);
                let button = Button::new(self.tab_id(&tab.id))
                    .ghost()
                    .xsmall()
                    .label(tab.label.clone())
                    .text_size(BODY)
                    .text_color(look.text)
                    .h(CONTROL_XS)
                    .px_2();
                match (&self.app_menu, &self.on_app) {
                    (Some(menu), _) => {
                        let menu = menu.clone();
                        button
                            .dropdown_menu(move |items, window, cx| menu(items, window, cx))
                            .into_any_element()
                    }
                    (None, Some(on_app)) => {
                        let on_app = on_app.clone();
                        button
                            .on_click(move |event, window, cx| on_app(event, window, cx))
                            .into_any_element()
                    }
                    (None, None) => button.into_any_element(),
                }
            });

        // Each tab sits in a slot whose focus holds the tab's, so that the tab
        // the keyboard has moved to can be told and scrolled into view: the
        // tabs scroll sideways when the window is too narrow for them.
        let slots: Vec<FocusHandle> = listed
            .iter()
            .map(|tab| {
                let slot = ElementId::from((self.tab_id(&tab.id), "slot"));
                keyboard_focus(&slot, window, cx).0.tab_stop(false)
            })
            .collect();
        let scroll = window
            .use_keyed_state((self.id.clone(), "tab-scroll"), cx, |_, _| {
                ScrollHandle::new()
            })
            .read(cx)
            .clone();
        let reached = slots
            .iter()
            .position(|slot| slot.contains_focused(window, cx));
        let shown = window.use_keyed_state((self.id.clone(), "tab-reached"), cx, |_, _| None);
        if *shown.read(cx) != reached {
            shown.update(cx, |shown, _| *shown = reached);
            if let Some(ix) = reached
                && window.last_input_was_keyboard()
            {
                scroll.scroll_to_item(ix);
            }
        }
        let tabs = listed
            .into_iter()
            .zip(slots)
            .enumerate()
            .map(|(ix, (tab, slot))| {
                let selected = self.selected.as_ref() == Some(&tab.id);
                let element_id = self.tab_id(&tab.id);
                let hovered =
                    window.use_keyed_state((element_id.clone(), "hover"), cx, |_, _| false);
                let look = tab_look(tab.kind, selected, *hovered.read(cx), cx);
                let text =
                    transition_color((element_id.clone(), "fg"), look.text, FAST, window, cx);
                let pill =
                    transition_color((element_id.clone(), "pill"), look.pill, FAST, window, cx);
                let click = Self::tab_click(
                    tab.id.clone(),
                    self.collapsed,
                    peek.clone(),
                    self.content_focus.clone(),
                    self.on_select.clone(),
                    self.on_collapse.clone(),
                );
                let tab = BaseTab::new(element_id)
                    .selected(selected)
                    .set_position(ix + 1, count)
                    .accessibility_label(tab.label.clone())
                    .relative()
                    .h_full()
                    .px_2p5()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_size(BODY)
                    .line_height(relative(1.45))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(text)
                    .on_hover(move |over, _, cx| {
                        hovered.update(cx, |hovered, cx| {
                            if *hovered != *over {
                                *hovered = *over;
                                cx.notify();
                            }
                        })
                    })
                    .on_click(click)
                    .child(
                        div()
                            .absolute()
                            .left_1()
                            .right_1()
                            .top_1()
                            .bottom_1()
                            .rounded(radius)
                            .bg(pill),
                    )
                    .child(div().relative().child(tab.label.clone()))
                    .when_some(look.underline, |tab, colour| {
                        tab.child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_2()
                                .right_2()
                                .h(px(2.))
                                .rounded_full()
                                .bg(colour),
                        )
                    })
                    .focus_visible(move |style| {
                        style.shadow(vec![BoxShadow {
                            color: ring,
                            offset: point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(2.),
                            inset: true,
                        }])
                    });
                div().h_full().flex_shrink_0().track_focus(&slot).child(tab)
            });
        let list = BaseTabs::new((self.id.clone(), "tabs"))
            .h_full()
            .min_w_0()
            .flex()
            .flex_row()
            .items_center()
            .overflow_x_scroll()
            .track_scroll(&scroll)
            .children(tabs)
            .into_any_element();
        (app, list)
    }

    /// The selected tab's groups, each open or folded so that they fit.
    fn render_groups(
        groups: Vec<RibbonGroup>,
        tab: SharedString,
        fit: &SharedFit,
        fold_open: &Entity<FoldOpen>,
        content: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let border = cx.theme().border;
        let viewport = window.viewport_size().width;
        let room = fit::room_now(&fit.borrow(), viewport);
        let unseen_fold = window.rem_size() * 4.5;
        let widths: Vec<Widths> = {
            let fit = fit.borrow();
            groups
                .iter()
                .map(|group| {
                    let key = (tab.clone(), group.id.clone());
                    Widths {
                        open: fit.open.get(&key).copied(),
                        // Until seen folded, about a large button's width.
                        folded: fit.folded.get(&key).copied().unwrap_or(unseen_fold),
                    }
                })
                .collect()
        };
        let orders: Vec<Option<usize>> = groups.iter().map(|group| group.fold_order).collect();
        let folded = fit::fold(room, &widths, &fit::fold_order(&orders));
        // Commands that no longer show folded are closed, so that they do
        // not open of themselves when their group folds again.
        let open_group = fold_open.read(cx).group.clone();
        let still_folded = groups
            .iter()
            .zip(&folded)
            .any(|(group, folded)| *folded && open_group.as_ref() == Some(&group.id));
        if open_group.is_some() && !still_folded {
            fold_open.update(cx, |open, _| open.group = None);
        }
        groups
            .into_iter()
            .zip(folded)
            .map(|(group, folded)| {
                let key = (tab.clone(), group.id.clone());
                let fit = fit.clone();
                let shown = if folded {
                    let open = open_group.as_ref() == Some(&group.id);
                    let on_open_change = Self::fold_open_change(
                        group.id.clone(),
                        fold_open.clone(),
                        content.clone(),
                    );
                    group.render_folded(open, on_open_change, cx)
                } else {
                    group.render_open(cx)
                };
                div()
                    .flex()
                    .flex_shrink_0()
                    .border_r_1()
                    .border_color(border)
                    .child(shown)
                    .on_prepaint(move |bounds, window, _| {
                        let width = bounds.size.width;
                        let mut fit = fit.borrow_mut();
                        let seen = if folded {
                            &mut fit.folded
                        } else {
                            &mut fit.open
                        };
                        let changed = seen
                            .insert(key, width)
                            .is_none_or(|before| (before - width).abs() > px(0.5));
                        if changed {
                            window.refresh();
                        }
                    })
                    .into_any_element()
            })
            .collect()
    }

    /// Opens or closes a folded group's commands as the pointer or Escape
    /// asks, noting whether the content had the focus when they opened.
    fn fold_open_change(
        group: SharedString,
        fold_open: Entity<FoldOpen>,
        content: Option<FocusHandle>,
    ) -> OpenChange {
        Rc::new(move |open, window, cx| {
            let away = content
                .as_ref()
                .is_none_or(|content| !content.contains_focused(window, cx));
            fold_open.update(cx, |state, cx| {
                if *open {
                    state.group = Some(group.clone());
                    state.away = away;
                } else if state.group.as_ref() == Some(&group) {
                    state.group = None;
                }
                cx.notify();
            });
        })
    }

    /// The fold button at the end of an open panel, or the pin at the end of
    /// one shown over the page.
    fn fold_button(&self, peeking: bool, peek: &Entity<Peek>) -> Button {
        let (id, icon, label) = if peeking {
            ("ribbon-pin", IconName::Pin, ui_text!("ribbon.pin"))
        } else {
            (
                "ribbon-collapse",
                IconName::ChevronUp,
                ui_text!("ribbon.collapse"),
            )
        };
        let tooltip = match &self.collapse_shortcut {
            Some(shortcut) => crate::with_shortcut(&label, shortcut),
            None => label.clone(),
        };
        let on_collapse = self.on_collapse.clone();
        let peek = peek.clone();
        Button::new(id)
            .ghost()
            .xsmall()
            .icon(Icon::new(icon).size(rems(0.75)))
            .accessibility_label(label)
            .tooltip(tooltip)
            .on_click(move |_, window, cx| {
                peek.update(cx, |peek, cx| {
                    peek.open = false;
                    cx.notify();
                });
                if let Some(on_collapse) = &on_collapse {
                    on_collapse(&!peeking, window, cx);
                }
            })
    }
}

impl RenderOnce for Ribbon {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (background, border) = (theme.background, theme.border);
        let peek = window.use_keyed_state((self.id.clone(), "peek"), cx, |_, _| Peek::default());
        let fit: SharedFit = window
            .use_keyed_state((self.id.clone(), "fit"), cx, |_, _| SharedFit::default())
            .read(cx)
            .clone();
        let scroll = window
            .use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        if !self.collapsed && peek.read(cx).open {
            peek.update(cx, |peek, _| peek.open = false);
        }
        // The panel shown for the moment closes once the content has the
        // focus back, after losing it to the panel.
        if self.collapsed
            && peek.read(cx).open
            && let Some(content) = &self.content_focus
        {
            let focused = content.contains_focused(window, cx);
            peek.update(cx, |peek, _| {
                if !focused {
                    peek.away = true;
                } else if peek.away {
                    peek.open = false;
                }
            });
        }
        let fold_open = window.use_keyed_state((self.id.clone(), "fold-open"), cx, |_, _| {
            FoldOpen::default()
        });
        if fold_open.read(cx).group.is_some()
            && let Some(content) = &self.content_focus
        {
            let focused = content.contains_focused(window, cx);
            fold_open.update(cx, |open, _| {
                if !focused {
                    open.away = true;
                } else if open.away {
                    open.group = None;
                }
            });
        }
        let peeking = self.collapsed && peek.read(cx).open;
        let panel_shown = !self.collapsed || peeking;
        // The focus the ribbon keeps for itself, out of the Tab order: where
        // Escape leaves it, when the panel it closes had it and there is no
        // content to give it back to.
        let own_focus = keyboard_focus(&ElementId::from((self.id.clone(), "focus")), window, cx)
            .0
            .tab_stop(false);
        let panel_focus = keyboard_focus(
            &ElementId::from((self.id.clone(), "panel-focus")),
            window,
            cx,
        )
        .0
        .tab_stop(false);

        let (app, tabs) = self.render_tabs(&peek, window, cx);
        let strip = div()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .h(RIBBON_TAB)
            .px_1()
            .gap_0p5()
            .children(app)
            .child(tabs)
            .when(!panel_shown, |strip| {
                strip.border_b_1().border_color(border)
            });

        let selected_label = self
            .tabs
            .iter()
            .find(|tab| self.selected.as_ref() == Some(&tab.id))
            .map(|tab| tab.label.clone())
            .unwrap_or_default();
        let panel = panel_shown.then(|| {
            let groups = std::mem::take(&mut self.groups);
            let tab = self.selected.clone().unwrap_or_default();
            let content = self.content_focus.clone();
            let groups = Self::render_groups(groups, tab, &fit, &fold_open, content, window, cx);
            let fold = self.fold_button(peeking, &peek);
            let fit_for_room = fit.clone();
            div()
                .id("ribbon-panel")
                .role(Role::TabPanel)
                .aria_label(selected_label)
                .test_support()
                .track_focus(&panel_focus)
                // A press on the panel itself leaves the focus where it was.
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .relative()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .w_full()
                .bg(background)
                .border_b_1()
                .border_color(border)
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .overflow_x_hidden()
                        .child(
                            div()
                                .id((self.id.clone(), "groups"))
                                .flex()
                                .flex_row()
                                .py_1()
                                .px_0p5()
                                .overflow_x_scroll()
                                .track_scroll(&scroll)
                                .children(groups),
                        )
                        .child(ScrollableMask::vertical_wheel(&scroll))
                        .on_prepaint(move |bounds, window, _| {
                            let room = bounds.size.width;
                            let viewport = window.viewport_size().width;
                            let mut fit = fit_for_room.borrow_mut();
                            fit.viewport = viewport;
                            if (fit.room - room).abs() > px(0.5) {
                                fit.room = room;
                                window.refresh();
                            }
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_shrink_0()
                        .justify_end()
                        .h(RIBBON_BODY + RIBBON_LABEL)
                        .my_1()
                        .px_1()
                        .child(fold),
                )
        });

        let peek_for_close = peek.clone();
        let peek_for_escape = peek.clone();
        let closes_on_focus = self.content_focus.is_some();
        let content_for_escape = self.content_focus.clone();
        let own_focus_for_escape = own_focus.clone();
        let mut ribbon = div()
            .id(self.id.clone())
            .track_focus(&own_focus)
            // A press on the ribbon itself leaves the focus where it was.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            // Escape closes the panel shown for the moment, unless something
            // opened from it, such as a menu, takes the key first, and gives
            // the content the focus back, as Word does.
            .when(peeking, |ribbon| {
                ribbon.on_key_down(move |event, window, cx| {
                    if event.keystroke.key != "escape" || event.keystroke.modifiers.modified() {
                        return;
                    }
                    peek_for_escape.update(cx, |peek, cx| {
                        peek.open = false;
                        cx.notify();
                    });
                    match &content_for_escape {
                        Some(content) => window.focus(content, cx),
                        // The panel goes, and its focus with it.
                        None if panel_focus.contains_focused(window, cx) => {
                            window.focus(&own_focus_for_escape, cx)
                        }
                        None => {}
                    }
                    cx.stop_propagation();
                })
            })
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w_full()
            .min_w_0()
            .bg(background)
            .child(strip)
            .map(|ribbon| match panel {
                // Folded, the panel shows over the page below until the
                // content has the focus back, or, not knowing the content,
                // until the next click elsewhere.
                Some(panel) if peeking => ribbon.child(deferred(
                    div()
                        .absolute()
                        .top(RIBBON_TAB)
                        .left_0()
                        .right_0()
                        .occlude()
                        .shadow_md()
                        .when(!closes_on_focus, |panel| {
                            panel.on_mouse_down_out(move |_, _, cx| {
                                peek_for_close.update(cx, |peek, cx| {
                                    peek.open = false;
                                    cx.notify();
                                })
                            })
                        })
                        .child(panel),
                )),
                Some(panel) => ribbon.child(panel),
                None => ribbon,
            });
        ribbon.style().refine(&self.style);
        ribbon
    }
}

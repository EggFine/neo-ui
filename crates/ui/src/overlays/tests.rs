// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Menus, tooltips and popovers driven as a person drives them: pressed,
//! right-clicked, pointed at, left with Escape; and what a screen reader
//! hears of each.

use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::test::{TestQueryExt, TestSupportExt, TestWindowExt};
use gpui_kit::{
    Anchor, AnyWindowHandle, AppContext, Bounds, Context, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role,
    StatefulInteractiveElement, Styled, TestAppContext, WeakEntity, Window, WindowBounds,
    WindowOptions, div, px, size,
};
use neo_look::{BASE, Look, Motion};

use super::{
    ContextMenuExt as _, DropdownMenu as _, Menu, MenuItem, PointMenu, Popover, menu_picker,
    more_button, tooltip, track_open_row,
};
use crate::{Button, ui_text};

/// A window with what opens menus, a popover and a tooltip, and what their
/// commands did.
struct Harness {
    document: FocusHandle,
    ran: Vec<&'static str>,
    row_presses: usize,
    open_row: Option<&'static str>,
    sort: &'static str,
}

impl Harness {
    fn new(cx: &mut Context<Self>) -> Self {
        Harness {
            document: cx.focus_handle(),
            ran: Vec::new(),
            row_presses: 0,
            open_row: None,
            sort: "name",
        }
    }
}

/// A command noting that it ran.
fn command(
    view: &WeakEntity<Harness>,
    id: &'static str,
) -> impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static {
    let view = view.clone();
    move |_, _, cx| {
        view.update(cx, |this, cx| {
            this.ran.push(id);
            cx.notify();
        })
        .ok();
    }
}

fn row_menu(view: &WeakEntity<Harness>, menu: Menu) -> Menu {
    menu.accessibility_label("这一行")
        .item(
            MenuItem::new("重命名")
                .icon(IconName::Pencil)
                .on_click(command(view, "rename")),
        )
        .item(
            MenuItem::new("使用")
                .hint("双击")
                .on_click(command(view, "use")),
        )
        .item(
            MenuItem::new("导出")
                .description("存成一个文件")
                .on_click(command(view, "export")),
        )
        .item(
            MenuItem::new("复制")
                .disabled(true)
                .on_click(command(view, "copy")),
        )
        .separator()
        .item(
            MenuItem::new("删除")
                .danger()
                .on_click(command(view, "delete")),
        )
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        let sort = self.sort;
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .child(
                div()
                    .id("row")
                    .test_support()
                    .flex()
                    .gap_2()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.row_presses += 1;
                        cx.notify();
                    }))
                    .child("一行")
                    .child(
                        more_button("more")
                            .xsmall()
                            .dropdown_menu_with_anchor(Anchor::TopRight, {
                                let view = view.clone();
                                move |menu, _, _| row_menu(&view, menu)
                            })
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                track_open_row(&mut this.open_row, "row", *open);
                                cx.notify();
                            })),
                    ),
            )
            .child(div().id("area-holder").test_support().w(px(240.)).child(
                div().id("area").w(px(240.)).h(px(60.)).context_menu({
                    let view = view.clone();
                    move |menu, _, _| {
                        let pick = |id: &'static str, label: &'static str| {
                            let view = view.clone();
                            MenuItem::new(label)
                                .checked(sort == id)
                                .on_click(move |_, _, cx| {
                                    view.update(cx, |this, cx| {
                                        this.sort = id;
                                        cx.notify();
                                    })
                                    .ok();
                                })
                        };
                        menu.label("排序")
                            .item(pick("name", "名称"))
                            .item(pick("date", "日期"))
                            .separator()
                            .submenu("视图", |menu, _, _| menu.item("详细信息").item("大图标"))
                    }
                }),
            ))
            .child(menu_picker("picker", "列表", cx).w(px(160.)).dropdown_menu(
                move |menu, _, _| {
                    menu.check_side(gpui_kit::component::Side::Right)
                        .item(MenuItem::new("列表").checked(true))
                        .item(MenuItem::new("网格"))
                },
            ))
            .child(
                Popover::new("display")
                    .title("显示")
                    .trigger(Button::new("display-trigger").label("显示选项"))
                    .child(Button::new("display-inside").label("紧凑")),
            )
            .child(
                div()
                    .id("tipped")
                    .test_support()
                    .w(px(60.))
                    .h(px(20.))
                    .tooltip(tooltip("完整的名字")),
            )
            .child(
                div()
                    .id("document")
                    .test_support()
                    .track_focus(&self.document)
                    .flex_1()
                    .w_full(),
            )
    }
}

async fn open(motion: Motion, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(motion), cx);
    });
    let harness = cx.new(Harness::new);
    let view = harness.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(720.), px(560.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, _| view,
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    (window, harness)
}

/// Draws a few frames, running what they set off.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..4 {
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
            .expect("window is open");
        cx.run_until_parked();
    }
}

/// Lets `time` pass on the test clock, then draws.
fn wait(window: AnyWindowHandle, time: Duration, cx: &mut TestAppContext) {
    cx.executor().advance_clock(time);
    settle(window, cx);
}

/// The menu item saying `label`, wherever a button says the same.
fn item(window: &Window, label: &str) -> gpui_kit::test::ElementSnapshot {
    let mut items: Vec<_> = window
        .find_all_by_label(label)
        .into_iter()
        .filter(|found| found.role() == Some(Role::MenuItem))
        .collect();
    assert_eq!(items.len(), 1, "one menu item says {label}");
    items.remove(0)
}

fn menu_is_open(window: &Window) -> bool {
    !window.find_all_by_role(Role::Menu).is_empty()
}

/// Chooses the item of the open menu at `place`, counting its separators.
fn choose(window: AnyWindowHandle, place: usize, cx: &mut TestAppContext) {
    cx.update_window(window, |_, window, cx| {
        window.within("popup-menu").click(place, cx);
    })
    .expect("window is open");
    settle(window, cx);
}

#[gpui_kit::test]
async fn the_more_button_drops_its_menu_and_keeps_the_press_from_its_row(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| {
        assert_eq!(
            window.find("more").label(),
            Some(ui_text!("menu.more").as_ref())
        );
        assert!(!menu_is_open(window));
        window.click("more", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        let menu = window.find_all_by_role(Role::Menu);
        assert_eq!(menu.len(), 1, "one menu is open");
        assert_eq!(menu[0].label(), Some("这一行"));
    })
    .expect("window is open");
    cx.update(|cx| {
        let harness = harness.read(cx);
        assert_eq!(harness.row_presses, 0, "the press stopped at the button");
        assert_eq!(harness.open_row, Some("row"));
    });
}

#[gpui_kit::test]
async fn a_command_runs_once_the_menu_has_closed(cx: &mut TestAppContext) {
    let (window, harness) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| window.click("more", cx))
        .expect("window is open");
    settle(window, cx);
    choose(window, 0, cx);
    cx.update_window(window, |_, window, _| assert!(!menu_is_open(window)))
        .expect("window is open");
    cx.update(|cx| {
        let harness = harness.read(cx);
        assert_eq!(harness.ran, ["rename"]);
        assert_eq!(harness.open_row, None, "closing it forgot the row");
    });
}

#[gpui_kit::test]
async fn a_disabled_item_does_nothing(cx: &mut TestAppContext) {
    let (window, harness) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| window.click("more", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(item(window, "复制").disabled(), Some(true));
    })
    .expect("window is open");
    choose(window, 3, cx);
    cx.update_window(window, |_, window, _| assert!(menu_is_open(window)))
        .expect("window is open");
    cx.update(|cx| assert!(harness.read(cx).ran.is_empty()));
}

#[gpui_kit::test]
async fn every_item_is_named_with_its_hint_or_description(cx: &mut TestAppContext) {
    let (window, harness) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| window.click("more", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        for said in ["重命名", "使用, 双击", "导出, 存成一个文件", "复制", "删除"]
        {
            assert_eq!(
                item(window, said).role(),
                Some(Role::MenuItem),
                "{said} is a menu item"
            );
        }
    })
    .expect("window is open");
    // A row drawn with its hint is still chosen like any other.
    choose(window, 1, cx);
    cx.update(|cx| assert_eq!(harness.read(cx).ran, ["use"]));
}

#[gpui_kit::test]
async fn escape_closes_the_menu(cx: &mut TestAppContext) {
    let (window, harness) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| window.click("more", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| window.press("escape", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| assert!(!menu_is_open(window)))
        .expect("window is open");
    cx.update(|cx| {
        let harness = harness.read(cx);
        assert!(harness.ran.is_empty());
        assert_eq!(harness.open_row, None);
    });
}

#[gpui_kit::test]
async fn a_right_click_opens_the_context_menu_with_its_checks_and_submenu(cx: &mut TestAppContext) {
    let (window, harness) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| {
        window.right_click("area-holder", cx)
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(menu_is_open(window));
        assert_eq!(item(window, "名称").checked(), Some(true));
        assert_eq!(
            item(window, "视图").role(),
            Some(Role::MenuItem),
            "the submenu's item"
        );
    })
    .expect("window is open");
    // Rows: the heading, two choices, the line, the submenu.
    choose(window, 2, cx);
    cx.update(|cx| assert_eq!(harness.read(cx).sort, "date"));
    cx.update_window(window, |_, window, cx| {
        window.right_click("area-holder", cx)
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert_eq!(item(window, "日期").checked(), Some(true));
        window.within("popup-menu").hover(4usize, cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(
            window.find_all_by_role(Role::Menu).len(),
            2,
            "the submenu is open"
        );
        assert!(window.try_find_by_label("大图标").is_some());
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn a_picker_is_named_by_what_is_picked(cx: &mut TestAppContext) {
    let (window, _) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find("picker").label(), Some("列表"));
        window.click("picker", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(item(window, "列表").checked(), Some(true));
    })
    .expect("window is open");
}

fn panel_id() -> ElementId {
    ElementId::from((ElementId::from("display"), "neo-popover-panel"))
}

#[gpui_kit::test]
async fn a_popover_opens_named_by_its_title_and_takes_the_focus(cx: &mut TestAppContext) {
    let (window, _) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find(panel_id()).is_none());
        window.click("display-trigger", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        let panel = window.find(panel_id());
        assert_eq!(panel.role(), Some(Role::Group));
        assert_eq!(panel.label(), Some("显示"));
        assert_eq!(panel.focused(), Some(true));
        assert!(window.try_find("display-inside").is_some());
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn escape_or_a_click_outside_closes_the_popover(cx: &mut TestAppContext) {
    let (window, _) = open(Motion::Off, cx).await;
    for close in ["escape", "click outside"] {
        cx.update_window(window, |_, window, cx| window.click("display-trigger", cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            assert!(
                window.try_find(panel_id()).is_some(),
                "opened before {close}"
            );
            if close == "escape" {
                window.press("escape", cx);
            } else {
                window.click("document", cx);
            }
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            assert!(window.try_find(panel_id()).is_none(), "{close} closed it");
        })
        .expect("window is open");
    }
}

/// Where the open panel's top is, the frame it opens and once it has had
/// time to settle.
async fn panel_tops(motion: Motion, cx: &mut TestAppContext) -> (Pixels, Pixels) {
    let (window, _) = open(motion, cx).await;
    cx.update_window(window, |_, window, cx| window.click("display-trigger", cx))
        .expect("window is open");
    cx.update_window(window, |_, window, cx| window.render_frame(cx))
        .expect("window is open");
    let first = cx
        .update_window(window, |_, window, _| {
            window.find(panel_id()).bounds().top()
        })
        .expect("window is open");
    wait(window, BASE * 3, cx);
    let settled = cx
        .update_window(window, |_, window, _| {
            window.find(panel_id()).bounds().top()
        })
        .expect("window is open");
    (first, settled)
}

#[gpui_kit::test]
async fn a_popover_rises_into_place_as_it_opens(cx: &mut TestAppContext) {
    let (first, settled) = panel_tops(Motion::Full, cx).await;
    assert!(first > settled, "from {first:?} up to {settled:?}");
    assert!(first - settled <= px(4.5), "a quarter of a rem at most");
}

#[gpui_kit::test]
async fn a_popover_does_not_move_with_motion_reduced(cx: &mut TestAppContext) {
    let (first, settled) = panel_tops(Motion::Reduced, cx).await;
    assert_eq!(first, settled, "it only fades");
}

#[gpui_kit::test]
async fn a_tooltip_shows_after_a_rest_and_is_known_as_one(cx: &mut TestAppContext) {
    let (window, _) = open(Motion::Off, cx).await;
    cx.update_window(window, |_, window, cx| window.hover("tipped", cx))
        .expect("window is open");
    wait(window, Duration::from_millis(600), cx);
    cx.update_window(window, |_, window, _| {
        let note = window.find("neo-tooltip");
        assert_eq!(note.role(), Some(Role::Tooltip));
        assert_eq!(note.label(), Some("完整的名字"));
        // Shown for a pointer on the middle of a control, it clears the
        // control rather than touching its lower edge.
        let (tipped, note) = (window.find("tipped").bounds(), note.bounds());
        assert!(
            note.top() >= tipped.bottom() + px(8.),
            "the tooltip {note:?} stands off {tipped:?}"
        );
    })
    .expect("window is open");
}

#[::core::prelude::v1::test]
fn a_row_closing_late_leaves_the_row_now_open() {
    let mut open = None;
    track_open_row(&mut open, "a", true);
    assert_eq!(open, Some("a"));
    // "b" opens, and only then does "a" hear that it closed.
    track_open_row(&mut open, "b", true);
    track_open_row(&mut open, "a", false);
    assert_eq!(open, Some("b"));
    track_open_row(&mut open, "b", false);
    assert_eq!(open, None);
}

/// A window whose owner opens a menu at a point it chooses, and what came
/// of it.
struct PointOwner {
    menu: Option<PointMenu>,
    ran: Vec<&'static str>,
    dismissed: usize,
}

impl Render for PointOwner {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .children(self.menu.as_ref().map(PointMenu::render))
    }
}

async fn open_owner(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<PointOwner>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let owner = cx.new(|_| PointOwner {
        menu: None,
        ran: Vec::new(),
        dismissed: 0,
    });
    let view = owner.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(720.), px(560.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, _| view,
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    (window, owner)
}

/// Opens the owner's menu at `at`: two commands and a submenu.
fn open_at(
    window: AnyWindowHandle,
    owner: &Entity<PointOwner>,
    at: gpui_kit::Point<Pixels>,
    cx: &mut TestAppContext,
) {
    cx.update_window(window, |_, window, cx| {
        owner.update(cx, |this, cx| {
            let view = cx.weak_entity();
            let did = move |id: &'static str| {
                let view = view.clone();
                move |_: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut gpui_kit::App| {
                    view.update(cx, |this, cx| {
                        this.ran.push(id);
                        cx.notify();
                    })
                    .ok();
                }
            };
            this.menu = Some(PointMenu::open(
                at,
                window,
                cx,
                move |menu, _, _| {
                    menu.accessibility_label("文档")
                        .item(MenuItem::new("剪切").on_click(did("cut")))
                        .item(MenuItem::new("复制").on_click(did("copy")))
                        .submenu("插入", |menu, _, _| menu.item("行").item("列"))
                },
                |this, _, cx| {
                    this.menu = None;
                    this.dismissed += 1;
                    cx.notify();
                },
            ));
            cx.notify();
        })
    })
    .expect("window is open");
    settle(window, cx);
}

#[gpui_kit::test]
async fn a_point_menu_opens_where_it_is_told_and_its_command_runs_once_it_closed(
    cx: &mut TestAppContext,
) {
    let (window, owner) = open_owner(cx).await;
    let at = gpui_kit::point(px(300.), px(200.));
    open_at(window, &owner, at, cx);
    cx.update_window(window, |_, window, _| {
        let menu = window.find_all_by_role(Role::Menu);
        assert_eq!(menu.len(), 1, "one menu is open");
        assert_eq!(menu[0].label(), Some("文档"));
        assert_eq!(menu[0].focused(), Some(true), "it took the focus");
        let corner = window.find("popup-menu").bounds().origin;
        assert!(
            (corner.x - at.x).abs() <= px(1.) && (corner.y - at.y).abs() <= px(1.),
            "it opened at {at:?}, not {corner:?}"
        );
        assert_eq!(item(window, "插入").role(), Some(Role::MenuItem));
    })
    .expect("window is open");
    cx.update(|cx| {
        let position = owner.read(cx).menu.as_ref().map(PointMenu::position);
        assert_eq!(position, Some(at));
    });
    choose(window, 1, cx);
    cx.update_window(window, |_, window, _| assert!(!menu_is_open(window)))
        .expect("window is open");
    cx.update(|cx| {
        let owner = owner.read(cx);
        assert_eq!(owner.ran, ["copy"]);
        assert_eq!(owner.dismissed, 1, "its owner let it go");
        assert!(owner.menu.is_none());
    });
}

#[gpui_kit::test]
async fn a_point_menu_near_the_edge_stays_in_the_window(cx: &mut TestAppContext) {
    let (window, owner) = open_owner(cx).await;
    open_at(window, &owner, gpui_kit::point(px(715.), px(555.)), cx);
    cx.update_window(window, |_, window, _| {
        let shown = window.find("popup-menu").bounds();
        let edge = window.viewport_size();
        assert!(shown.right() <= edge.width, "{shown:?} inside {edge:?}");
        assert!(shown.bottom() <= edge.height, "{shown:?} inside {edge:?}");
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn escape_closes_a_point_menu_and_tells_its_owner(cx: &mut TestAppContext) {
    let (window, owner) = open_owner(cx).await;
    open_at(window, &owner, gpui_kit::point(px(100.), px(100.)), cx);
    cx.update_window(window, |_, window, cx| window.press("escape", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| assert!(!menu_is_open(window)))
        .expect("window is open");
    cx.update(|cx| {
        let owner = owner.read(cx);
        assert!(owner.ran.is_empty());
        assert_eq!(owner.dismissed, 1);
        assert!(owner.menu.is_none());
    });
}

/// A trigger of an application's own, whose being selected (the current
/// view) and being open (its menu showing) are two things, as a sidebar row
/// has them.
#[derive(IntoElement)]
struct OwnTrigger {
    base: gpui_kit::Stateful<gpui_kit::Div>,
    selected: bool,
    open: bool,
}

impl OwnTrigger {
    fn new(id: &'static str) -> Self {
        Self {
            base: div().id(id),
            selected: false,
            open: false,
        }
    }
}

impl gpui_kit::component::Selectable for OwnTrigger {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }

    fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    fn is_open(&self) -> bool {
        self.open
    }
}

impl Styled for OwnTrigger {
    fn style(&mut self) -> &mut gpui_kit::StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for OwnTrigger {
    fn interactivity(&mut self) -> &mut gpui_kit::Interactivity {
        self.base.interactivity()
    }
}

impl gpui_kit::RenderOnce for OwnTrigger {
    fn render(self, _: &mut Window, _: &mut gpui_kit::App) -> impl IntoElement {
        use gpui_kit::prelude::FluentBuilder as _;
        self.base
            .w(px(120.))
            .h(px(24.))
            .child("自己的")
            .when(self.open, |this| {
                this.child(div().id("own-open").test_support().size(px(4.)))
            })
            .when(self.selected, |this| {
                this.child(div().id("own-selected").test_support().size(px(4.)))
            })
            .test_support()
    }
}

struct OwnHarness {
    ran: usize,
}

impl Render for OwnHarness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        div()
            .size_full()
            .p_4()
            .child(OwnTrigger::new("own").dropdown_menu(move |menu, _, _| {
                let view = view.clone();
                menu.item(MenuItem::new("打开").on_click(move |_, _, cx| {
                    view.update(cx, |this, cx| {
                        this.ran += 1;
                        cx.notify();
                    })
                    .ok();
                }))
            }))
    }
}

#[gpui_kit::test]
async fn any_trigger_drops_a_menu_and_is_told_it_is_open(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let view = cx.new(|_| OwnHarness { ran: 0 });
    let shown = view.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(480.), px(320.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, _| shown,
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("own-open").is_none());
        window.click("own", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(menu_is_open(window));
        assert!(window.try_find("own-open").is_some(), "told it is open");
        assert!(
            window.try_find("own-selected").is_none(),
            "being open is not being selected"
        );
    })
    .expect("window is open");
    choose(window, 0, cx);
    cx.update_window(window, |_, window, _| {
        assert!(!menu_is_open(window));
        assert!(window.try_find("own-open").is_none());
    })
    .expect("window is open");
    cx.update(|cx| assert_eq!(view.read(cx).ran, 1));
}

/// With the kit's menu trait in scope as well, a neo-ui button's
/// `dropdown_menu` is neo-ui's alone: the button no longer has the kit's, so
/// the call is not ambiguous (E0034) and takes a [`Menu`].
#[::core::prelude::v1::test]
fn the_kits_menu_trait_in_scope_leaves_dropdown_menu_neo_uis() {
    #[allow(unused_imports)]
    use gpui_kit::component::menu::DropdownMenu as _;

    let _dropdown: super::DropdownMenuPopover<Button> = Button::new("both")
        .label("两个")
        .dropdown_menu(|menu: Menu, _, _| menu.item("一"));
    let _ribbon: super::DropdownMenuPopover<crate::ribbon::RibbonButton> =
        crate::ribbon::RibbonButton::new("both-ribbon", IconName::Square, "两个")
            .dropdown_menu(|menu: Menu, _, _| menu.item("一"));
}

/// Right-click areas: two with no id side by side, one given its handler
/// and size after its menu, and one holding a button.
struct Areas {
    clicks: usize,
}

impl Render for Areas {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .id("pair")
                    .test_support()
                    .flex()
                    .w(px(200.))
                    .h(px(40.))
                    .child(div().w(px(100.)).h(px(40.)).context_menu(|menu, _, _| {
                        menu.accessibility_label("左边").item("左边的命令")
                    }))
                    .child(div().w(px(100.)).h(px(40.)).context_menu(|menu, _, _| {
                        menu.accessibility_label("右边").item("右边的命令")
                    })),
            )
            .child(
                div()
                    .id("clickable")
                    .test_support()
                    .context_menu(|menu, _, _| menu.item("属性"))
                    .w(px(120.))
                    .h(px(30.))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("keyed")
                    .w(px(160.))
                    .context_menu(|menu, _, _| menu.accessibility_label("按键").item("打开"))
                    .child(Button::new("inside").label("里面")),
            )
    }
}

async fn open_areas(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Areas>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let view = cx.new(|_| Areas { clicks: 0 });
    let shown = view.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(480.), px(360.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, _| shown,
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    (window, view)
}

/// The label of the one menu open.
fn open_menu(window: &Window) -> Option<String> {
    let menus = window.find_all_by_role(Role::Menu);
    assert!(menus.len() <= 1, "one menu at most is open");
    menus
        .first()
        .and_then(|menu| menu.label().map(str::to_owned))
}

fn right_click_at(window: AnyWindowHandle, x: f32, cx: &mut TestAppContext) {
    cx.update_window(window, |_, window, cx| {
        let options = gpui_kit::test::ClickOptions::new()
            .with_offset(gpui_kit::point(px(x), px(20.)))
            .with_button(gpui_kit::MouseButton::Right);
        window.click_with_options("pair", options, cx);
    })
    .expect("window is open");
    settle(window, cx);
}

#[gpui_kit::test]
async fn areas_with_no_id_keep_menus_of_their_own(cx: &mut TestAppContext) {
    let (window, _) = open_areas(cx).await;
    right_click_at(window, 50., cx);
    cx.update_window(window, |_, window, cx| {
        assert_eq!(open_menu(window).as_deref(), Some("左边"));
        window.press("escape", cx);
    })
    .expect("window is open");
    settle(window, cx);
    right_click_at(window, 150., cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(open_menu(window).as_deref(), Some("右边"));
        assert!(window.try_find_by_label("右边的命令").is_some());
        assert!(window.try_find_by_label("左边的命令").is_none());
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn an_area_takes_handlers_and_styles_after_its_menu(cx: &mut TestAppContext) {
    let (window, view) = open_areas(cx).await;
    cx.update_window(window, |_, window, cx| {
        let bounds = window.find("clickable").bounds();
        assert_eq!(bounds.size.width, px(120.));
        window.click("clickable", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert_eq!(view.read(cx).clicks, 1));
    cx.update_window(window, |_, window, cx| window.right_click("clickable", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find_by_label("属性").is_some());
    })
    .expect("window is open");
    cx.update(|cx| assert_eq!(view.read(cx).clicks, 1, "a right click is no click"));
}

#[gpui_kit::test]
async fn shift_f10_opens_the_menu_of_the_area_with_the_focus(cx: &mut TestAppContext) {
    let (window, _) = open_areas(cx).await;
    cx.update_window(window, |_, window, cx| window.click("inside", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert_eq!(open_menu(window), None);
        window.press("shift-f10", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(open_menu(window).as_deref(), Some("按键"));
    })
    .expect("window is open");
}

/// An area is known by where `context_menu` was called, through the trait
/// as well: what names the menu of an element with no id.
#[::core::prelude::v1::test]
fn an_area_is_known_by_where_its_menu_was_given() {
    use gpui_kit::Element as _;

    let line = line!() + 1;
    let area = div().context_menu(|menu, _, _| menu.item("一"));
    let caller = area.source_location().expect("an area knows its caller");
    assert_eq!((caller.file(), caller.line()), (file!(), line));
}

/// A popover whose content closes it, and what it heard of opening and
/// closing.
struct Palette {
    picked: Option<&'static str>,
    open_changes: Vec<bool>,
}

impl Render for Palette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        div().size_full().p_4().child(
            Popover::new("palette")
                .title("颜色")
                .trigger(Button::new("palette-trigger").label("颜色"))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open_changes.push(*open);
                    cx.notify();
                }))
                .content(move |panel, _, _| {
                    let (panel, view) = (panel.clone(), view.clone());
                    Button::new("palette-red")
                        .label("红")
                        .on_click(move |_, window, cx| {
                            view.update(cx, |this, cx| {
                                this.picked = Some("red");
                                cx.notify();
                            })
                            .ok();
                            panel.dismiss(window, cx);
                        })
                }),
        )
    }
}

#[gpui_kit::test]
async fn what_a_popover_holds_can_close_it(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let view = cx.new(|_| Palette {
        picked: None,
        open_changes: Vec::new(),
    });
    let shown = view.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(480.), px(320.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, _| shown,
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| window.click("palette-trigger", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(
            window.try_find("palette-red").is_some(),
            "the panel is open"
        );
        window.click("palette-red", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("palette-red").is_none(), "and closed");
        assert_eq!(
            window.find("palette-trigger").focused(),
            Some(true),
            "the focus is back on its trigger"
        );
    })
    .expect("window is open");
    cx.update(|cx| {
        let view = view.read(cx);
        assert_eq!(view.picked, Some("red"));
        assert_eq!(view.open_changes, [true, false]);
    });
}

/// A button dropping a menu of `items` commands from its `anchor` corner,
/// at the top of a window or at its foot.
struct Dropping {
    low: bool,
    items: usize,
    anchor: Anchor,
}

impl Render for Dropping {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::prelude::FluentBuilder as _;
        let items = self.items;
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .when(self.low, |this| this.justify_end())
            .child(Button::new("drop").label("文件").dropdown_menu_with_anchor(
                self.anchor,
                move |menu, _, _| {
                    menu.items((0..items).map(|n| MenuItem::new(format!("第 {n} 项"))))
                },
            ))
    }
}

/// A window `height` tall with a [`Dropping`] in it.
async fn open_dropping(view: Dropping, height: f32, cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(480.), px(height)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| view),
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    window
}

/// Presses the button, draws `frames` frames, and says where the button and
/// its menu were drawn in the last of them.
fn drop_menu(
    window: AnyWindowHandle,
    frames: usize,
    cx: &mut TestAppContext,
) -> (Bounds<Pixels>, Bounds<Pixels>) {
    cx.update_window(window, |_, window, cx| window.click("drop", cx))
        .expect("window is open");
    for _ in 0..frames {
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
            .expect("window is open");
    }
    cx.run_until_parked();
    cx.update_window(window, |_, window, _| {
        assert!(menu_is_open(window));
        (
            window.find("drop").bounds(),
            window.find("popup-menu").bounds(),
        )
    })
    .expect("window is open")
}

/// The gap between a trigger and its menu, whichever side the menu is on.
fn gap_ok(gap: Pixels) -> bool {
    gap >= px(3.) && gap <= px(6.)
}

/// Near the foot of a short window, a menu with no room under its button
/// opens over it, as far above it as it stands below one with room, and
/// already there on the first frame it is drawn.
#[gpui_kit::test]
async fn a_menu_with_no_room_below_opens_over_its_button(cx: &mut TestAppContext) {
    let view = Dropping {
        low: true,
        items: 4,
        anchor: Anchor::TopLeft,
    };
    let window = open_dropping(view, 320., cx).await;
    let (button, menu) = drop_menu(window, 1, cx);
    assert!(
        gap_ok(button.top() - menu.bottom()),
        "on its first frame the menu {menu:?} is over {button:?}"
    );
    settle(window, cx);
    let (button, menu) = cx
        .update_window(window, |_, window, _| {
            (
                window.find("drop").bounds(),
                window.find("popup-menu").bounds(),
            )
        })
        .expect("window is open");
    assert!(
        gap_ok(button.top() - menu.bottom()),
        "and stays there: {menu:?} over {button:?}"
    );
}

/// With room under its button, a menu still opens there; one asked to open
/// over its button with no room there opens under it.
#[gpui_kit::test]
async fn a_menu_with_room_below_opens_under_its_button(cx: &mut TestAppContext) {
    let view = Dropping {
        low: false,
        items: 4,
        anchor: Anchor::TopLeft,
    };
    let window = open_dropping(view, 320., cx).await;
    let (button, menu) = drop_menu(window, 2, cx);
    assert!(
        gap_ok(menu.top() - button.bottom()),
        "the menu {menu:?} is under {button:?}"
    );
    let view = Dropping {
        low: false,
        items: 4,
        anchor: Anchor::BottomLeft,
    };
    let window = open_dropping(view, 320., cx).await;
    let (button, menu) = drop_menu(window, 2, cx);
    assert!(
        gap_ok(menu.top() - button.bottom()),
        "with no room over it, the menu {menu:?} is under {button:?}"
    );
}

/// A menu too tall for either side of its button opens where there is more
/// room and scrolls there, covering no part of the button.
#[gpui_kit::test]
async fn a_menu_too_tall_for_either_side_scrolls_clear_of_its_button(cx: &mut TestAppContext) {
    let view = Dropping {
        low: true,
        items: 16,
        anchor: Anchor::TopLeft,
    };
    let window = open_dropping(view, 320., cx).await;
    drop_menu(window, 2, cx);
    settle(window, cx);
    let (button, menu) = cx
        .update_window(window, |_, window, _| {
            (
                window.find("drop").bounds(),
                window.find("popup-menu").bounds(),
            )
        })
        .expect("window is open");
    assert!(
        gap_ok(button.top() - menu.bottom()),
        "the menu {menu:?} is over {button:?}"
    );
    assert!(menu.top() >= px(7.5), "inside the window: {menu:?}");
    cx.update_window(window, |_, window, _| {
        assert_eq!(
            window.find_all_by_role(Role::MenuItem).len(),
            16,
            "every item is still in the menu"
        );
    })
    .expect("window is open");
}

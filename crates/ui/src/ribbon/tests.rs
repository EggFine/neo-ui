// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The ribbon driven as a person drives it: tabs, the application tab,
//! folding, groups folding on a narrow window, launchers and names.

use gpui_kit::assets::IconName;
use gpui_kit::test::{TestEventExt, TestQueryExt, TestSupportExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, SharedString, Styled, TestAppContext, Window,
    WindowBounds, WindowOptions, div, px, size,
};
use neo_look::{Look, Motion};

use super::{
    Backstage, BackstageItem, Ribbon, RibbonButton, RibbonGallery, RibbonGalleryItem, RibbonGroup,
    RibbonSplitButton, RibbonTab, ribbon_row, ribbon_rows,
};
use crate::{Button, MenuItem};

/// A window with a ribbon over a document, and what its commands did.
struct Harness {
    document: FocusHandle,
    tab: SharedString,
    collapsed: bool,
    in_table: bool,
    app_clicks: usize,
    launched: usize,
    style: SharedString,
    ran: Vec<&'static str>,
}

impl Harness {
    fn new(cx: &mut Context<Self>) -> Self {
        Harness {
            document: cx.focus_handle(),
            tab: "home".into(),
            collapsed: false,
            in_table: false,
            app_clicks: 0,
            launched: 0,
            style: "normal".into(),
            ran: Vec::new(),
        }
    }
}

fn command(
    id: &'static str,
    cx: &mut Context<Harness>,
) -> impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static {
    // As an application does, a command gives the document the focus back.
    cx.listener(move |this, _, window, cx| {
        this.ran.push(id);
        window.focus(&this.document, cx);
        cx.notify();
    })
}

fn small(id: &'static str, label: &'static str, cx: &mut Context<Harness>) -> Button {
    Button::new(id)
        .ghost()
        .compact()
        .icon(IconName::Square)
        .accessibility_label(label)
        .tooltip(label)
        .on_click(command(id, cx))
}

impl Harness {
    fn home(&self, cx: &mut Context<Self>) -> Vec<RibbonGroup> {
        let styles = [
            "normal", "title", "heading1", "heading2", "heading3", "quote",
        ];
        vec![
            RibbonGroup::new("clipboard", "剪贴板")
                .icon(IconName::Clipboard)
                .child(
                    RibbonButton::new("paste", IconName::Clipboard, "粘贴")
                        .on_click(command("paste", cx)),
                )
                .child(
                    ribbon_rows()
                        .child(ribbon_row().child(small("cut", "剪切", cx)))
                        .child(ribbon_row().child(small("copy", "复制", cx)))
                        .child(ribbon_row().child(small("painter", "格式刷", cx))),
                ),
            RibbonGroup::new("font", "字体").icon(IconName::Type).child(
                ribbon_rows()
                    .child(ribbon_row().child(div().w(px(180.)).h(px(20.))))
                    .child(
                        ribbon_row()
                            .child(small("bold", "加粗", cx))
                            .child(small("italic", "倾斜", cx))
                            .child(
                                RibbonSplitButton::new("color", IconName::Baseline, "字体颜色")
                                    .arrow_label("字体颜色选项")
                                    .on_click(command("color", cx))
                                    .menu({
                                        let blue = std::rc::Rc::new(command("blue", cx));
                                        move |menu, _, _| {
                                            let blue = blue.clone();
                                            menu.label("红色").item(MenuItem::new("蓝色").on_click(
                                                move |event, window, cx| blue(event, window, cx),
                                            ))
                                        }
                                    }),
                            ),
                    ),
            ),
            RibbonGroup::new("paragraph", "段落")
                .icon(IconName::Pilcrow)
                .launcher(
                    "段落设置",
                    cx.listener(|this, _, _, cx| {
                        this.launched += 1;
                        cx.notify();
                    }),
                )
                .child(
                    ribbon_rows()
                        .child(ribbon_row().child(small("bullets", "项目符号", cx)))
                        .child(ribbon_row().child(small("align-left", "左对齐", cx))),
                ),
            RibbonGroup::new("styles", "样式")
                .icon(IconName::Palette)
                .child(
                    RibbonGallery::new("styles-gallery", "样式")
                        .visible(3)
                        .items(styles.map(|id| RibbonGalleryItem::new(id, id)))
                        .selected(Some(self.style.clone()))
                        .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                            this.style = id.clone();
                            cx.notify();
                        })),
                ),
            RibbonGroup::new("editing", "编辑")
                .icon(IconName::Search)
                .child(
                    RibbonButton::new("find", IconName::Search, "查找")
                        .on_click(command("find", cx)),
                ),
        ]
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let groups = match self.tab.as_ref() {
            "home" => self.home(cx),
            "insert" => vec![
                RibbonGroup::new("pages", "页面").child(
                    RibbonButton::new("page-break", IconName::File, "分页")
                        .on_click(command("page-break", cx)),
                ),
            ],
            _ => vec![
                RibbonGroup::new("rows", "行和列").child(
                    RibbonButton::new("insert-above", IconName::ArrowUp, "在上方插入")
                        .on_click(command("insert-above", cx)),
                ),
            ],
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                Ribbon::new("ribbon")
                    .tab(RibbonTab::app("file", "文件"))
                    .tab(RibbonTab::new("home", "开始"))
                    .tab(RibbonTab::new("insert", "插入"))
                    .tab(
                        RibbonTab::new("table", "表布局")
                            .contextual()
                            .hidden(!self.in_table),
                    )
                    .selected(self.tab.clone())
                    .collapsed(self.collapsed)
                    .collapse_shortcut("Ctrl+F1")
                    .content_focus(&self.document)
                    .groups(groups)
                    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                        this.tab = id.clone();
                        cx.notify();
                    }))
                    .on_app(cx.listener(|this, _, _, cx| {
                        this.app_clicks += 1;
                        cx.notify();
                    }))
                    .on_collapse(cx.listener(|this, collapsed: &bool, _, cx| {
                        this.collapsed = *collapsed;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("document")
                    .track_focus(&self.document)
                    .flex_1()
                    .w_full()
                    .test_support(),
            )
    }
}

async fn open(width: f32, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let harness = cx.new(Harness::new);
    let view = harness.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(width), px(400.)),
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

/// Draws until the ribbon has measured its groups and folded what it must.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..6 {
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
            .expect("window is open");
        cx.run_until_parked();
    }
}

const GROUPS: [&str; 5] = ["clipboard", "font", "paragraph", "styles", "editing"];

fn open_groups(window: &Window) -> Vec<&'static str> {
    GROUPS
        .into_iter()
        .filter(|id| window.try_find(format!("ribbon-group-{id}")).is_some())
        .collect()
}

fn folded_groups(window: &Window) -> Vec<&'static str> {
    GROUPS
        .into_iter()
        .filter(|id| window.try_find(format!("ribbon-group-{id}-fold")).is_some())
        .collect()
}

#[gpui_kit::test]
async fn clicking_a_tab_shows_its_groups(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find("ribbon-tab-home").selected(), Some(true));
        assert!(window.try_find("ribbon-group-clipboard").is_some());
        window.click("ribbon-tab-insert", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find("ribbon-tab-insert").selected(), Some(true));
        assert!(window.try_find("ribbon-group-clipboard").is_none());
        window.click("page-break", cx);
    })
    .expect("window is open");
    cx.update(|cx| assert_eq!(harness.read(cx).ran, ["page-break"]));
}

#[gpui_kit::test]
async fn the_application_tab_runs_its_command_and_selects_nothing(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.update_window(window, |_, window, cx| window.click("ribbon-tab-file", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update(|cx| {
        assert_eq!(harness.read(cx).app_clicks, 1);
        assert_eq!(harness.read(cx).tab.as_ref(), "home");
    });
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("ribbon-group-clipboard").is_some());
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn a_contextual_tab_comes_and_goes_without_taking_the_selection(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("ribbon-tab-table").is_none());
    })
    .expect("window is open");
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.in_table = true;
            cx.notify();
        })
    });
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        let tab = window.find("ribbon-tab-table");
        assert_eq!(tab.label(), Some("表布局"));
        assert_eq!(tab.selected(), Some(false));
        assert_eq!(window.find("ribbon-tab-home").selected(), Some(true));
        window.click("ribbon-tab-table", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        window.click("insert-above", cx);
    })
    .expect("window is open");
    cx.update(|cx| assert_eq!(harness.read(cx).ran, ["insert-above"]));
}

#[gpui_kit::test]
async fn folding_leaves_the_tabs_and_a_click_shows_the_panel_over_the_page(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(1100., cx).await;
    // Double-clicking a tab folds the ribbon.
    cx.update_window(window, |_, window, cx| {
        window.double_click("ribbon-tab-home", cx)
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert!(harness.read(cx).collapsed));
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("ribbon-panel").is_none());
        assert!(window.try_find("ribbon-tab-insert").is_some());
        // A click on a tab shows its panel for the moment, and runs commands.
        window.click("ribbon-tab-home", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("ribbon-panel").is_some());
        window.click("cut", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| {
        assert_eq!(harness.read(cx).ran, ["cut"]);
        assert!(harness.read(cx).collapsed, "a command does not unfold it");
    });
    // The command gave the document the focus back, which closes the panel.
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("ribbon-panel").is_none());
        window.click("ribbon-tab-home", cx);
    })
    .expect("window is open");
    settle(window, cx);
    // Its pin unfolds the ribbon for good.
    cx.update_window(window, |_, window, cx| {
        let pin = crate::ui_text!("ribbon.pin");
        assert_eq!(window.find("ribbon-pin").label(), Some(pin.as_ref()));
        window.click("ribbon-pin", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert!(!harness.read(cx).collapsed));
    // The fold button folds it again, and a double-click unfolds it.
    cx.update_window(window, |_, window, cx| window.click("ribbon-collapse", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert!(harness.read(cx).collapsed));
    cx.update_window(window, |_, window, cx| {
        window.double_click("ribbon-tab-insert", cx)
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert!(!harness.read(cx).collapsed));
}

#[gpui_kit::test]
async fn a_narrow_window_folds_groups_from_the_right_and_keeps_their_commands(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(1100., cx).await;
    cx.update_window(window, |_, window, _| {
        assert_eq!(open_groups(window), GROUPS);
        assert!(folded_groups(window).is_empty());
    })
    .expect("window is open");

    cx.simulate_window_resize(window, size(px(480.), px(400.)));
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        let folded = folded_groups(window);
        assert!(
            folded.contains(&"editing"),
            "the last group folds first: {folded:?}"
        );
        assert!(!folded.contains(&"clipboard") || folded.len() == GROUPS.len());
        // Nothing reaches past the panel.
        let panel = window.find("ribbon-panel").bounds();
        for id in folded {
            let bounds = window.find(format!("ribbon-group-{id}-fold")).bounds();
            assert!(bounds.right() <= panel.right() + px(0.5), "{id} is cut off");
            assert!(bounds.size.width > px(0.));
        }
        // The folded group opens its commands, which still work.
        window.click("ribbon-group-editing-fold", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("ribbon-group-editing").is_some());
        window.click("find", cx);
    })
    .expect("window is open");
    cx.update(|cx| assert_eq!(harness.read(cx).ran, ["find"]));

    // Widening the window unfolds them again.
    cx.simulate_window_resize(window, size(px(1100.), px(400.)));
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(
            folded_groups(window).is_empty(),
            "{:?}",
            folded_groups(window)
        );
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn groups_fit_at_every_width_between(cx: &mut TestAppContext) {
    let (window, _) = open(1100., cx).await;
    let mut width = 1100.;
    while width >= 480. {
        cx.simulate_window_resize(window, size(px(width), px(400.)));
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            let panel = window.find("ribbon-panel").bounds();
            let mut right_edge = Pixels::ZERO;
            for id in GROUPS {
                for part in ["", "-folded"] {
                    if let Some(group) = window.try_find(format!("ribbon-group-{id}{part}")) {
                        right_edge = right_edge.max(group.bounds().right());
                    }
                }
            }
            assert!(
                right_edge <= panel.right() + px(0.5),
                "at {width}px the groups reach {right_edge:?}, past {:?}",
                panel.right()
            );
        })
        .expect("window is open");
        width -= 40.;
    }
}

#[gpui_kit::test]
async fn the_launcher_opens_its_dialog(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.update_window(window, |_, window, cx| {
        let launcher = window.find("ribbon-group-paragraph-launcher");
        assert_eq!(launcher.label(), Some("段落设置"));
        window.click("ribbon-group-paragraph-launcher", cx);
    })
    .expect("window is open");
    cx.update(|cx| assert_eq!(harness.read(cx).launched, 1));
}

#[gpui_kit::test]
async fn the_gallery_marks_and_picks_a_choice(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(1100., cx).await;
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find("styles-gallery-normal").selected(), Some(true));
        // Three show; the rest are under "more".
        assert!(window.try_find("styles-gallery-heading2").is_none());
        let more = crate::ui_text!("ribbon.more");
        assert_eq!(
            window.find("styles-gallery-more").label(),
            Some(more.as_ref())
        );
        window.click("styles-gallery-title", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert_eq!(harness.read(cx).style.as_ref(), "title"));
    cx.update_window(window, |_, window, cx| {
        window.click("styles-gallery-more", cx)
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert_eq!(
            window.find("styles-gallery-all-title").selected(),
            Some(true)
        );
        window.click("styles-gallery-all-quote", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert_eq!(harness.read(cx).style.as_ref(), "quote"));
    cx.update_window(window, |_, window, _| {
        assert!(
            window.try_find("styles-gallery-all-quote").is_none(),
            "picking closes it"
        );
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn every_part_is_named(cx: &mut TestAppContext) {
    let (window, _) = open(1100., cx).await;
    cx.update_window(window, |_, window, _| {
        let named = |id: &'static str| window.find(id).label().map(str::to_owned);
        assert_eq!(named("ribbon-tab-file").as_deref(), Some("文件"));
        assert_eq!(named("ribbon-tab-home").as_deref(), Some("开始"));
        assert_eq!(named("ribbon-group-font").as_deref(), Some("字体"));
        assert_eq!(named("ribbon-group-styles").as_deref(), Some("样式"));
        assert_eq!(named("paste").as_deref(), Some("粘贴"));
        assert_eq!(named("cut").as_deref(), Some("剪切"));
        assert_eq!(named("color").as_deref(), Some("字体颜色"));
        assert_eq!(named("color-arrow").as_deref(), Some("字体颜色选项"));
        assert_eq!(named("styles-gallery").as_deref(), Some("样式"));
        assert!(named("ribbon-collapse").is_some_and(|name| !name.is_empty()));
    })
    .expect("window is open");
    cx.simulate_window_resize(window, size(px(480.), px(400.)));
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(
            window.find("ribbon-group-editing-fold").label(),
            Some("编辑")
        );
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn the_split_buttons_parts_do_their_own_things(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.update_window(window, |_, window, cx| {
        window.click("color", cx);
    })
    .expect("window is open");
    cx.update(|cx| assert_eq!(harness.read(cx).ran, ["color"]));
    cx.update_window(window, |_, window, cx| window.click("color-arrow", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update(|cx| {
        assert_eq!(
            harness.read(cx).ran,
            ["color"],
            "the arrow only opens its menu"
        )
    });
}

#[gpui_kit::test]
async fn the_split_buttons_arrow_drops_a_menu_whose_commands_run(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.update_window(window, |_, window, cx| window.click("color-arrow", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find_all_by_role(gpui_kit::Role::Menu).len(), 1);
        let blue = window
            .find_all_by_label("蓝色")
            .into_iter()
            .find(|found| found.role() == Some(gpui_kit::Role::MenuItem));
        assert!(blue.is_some(), "the menu holds its item");
        // Rows: the heading, then the item.
        window.within("popup-menu").click(1usize, cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.find_all_by_role(gpui_kit::Role::Menu).is_empty());
    })
    .expect("window is open");
    cx.update(|cx| assert_eq!(harness.read(cx).ran, ["blue"]));
}

#[gpui_kit::test]
async fn the_panel_shown_for_the_moment_stays_while_its_menu_is_open(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.collapsed = true;
            cx.notify();
        })
    });
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        window.click("document", cx);
        window.click("ribbon-tab-home", cx);
    })
    .expect("window is open");
    settle(window, cx);
    // Opening the colour's menu takes the focus to the menu: the panel stays.
    cx.update_window(window, |_, window, cx| window.click("color-arrow", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("ribbon-panel").is_some());
        assert!(window.try_find("color").is_some());
        // A click on the page closes it.
        window.click("document", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("ribbon-panel").is_none());
    })
    .expect("window is open");
    cx.update(|cx| assert!(harness.read(cx).ran.is_empty()));
}

#[gpui_kit::test]
async fn a_group_stacks_three_rows_beside_a_large_button(cx: &mut TestAppContext) {
    let (window, _) = open(1100., cx).await;
    cx.update_window(window, |_, window, _| {
        let rem = window.rem_size();
        let paste = window.find("paste").bounds();
        let rows = ["cut", "copy", "painter"].map(|id| window.find(id).bounds());
        // The large button fills the body, three rows high.
        assert!((paste.size.height - rem * neo_look::RIBBON_BODY.0).abs() < px(0.5));
        for row in &rows {
            assert!((row.size.height - rem * neo_look::RIBBON_ROW.0).abs() < px(0.5));
        }
        // The three rows fill it from top to bottom, without overlapping.
        assert!(
            (rows[0].top() - paste.top()).abs() < px(0.5),
            "{rows:?} {paste:?}"
        );
        assert!(rows[0].bottom() <= rows[1].top() + px(0.5));
        assert!(rows[1].bottom() <= rows[2].top() + px(0.5));
        assert!((rows[2].bottom() - paste.bottom()).abs() < px(0.5));
        // Two rows sit evenly in the same height.
        let bold = window.find("bold").bounds();
        let font_row_gap = bold.top() - paste.top();
        assert!(
            font_row_gap > px(0.),
            "the font group's second row is not at the top"
        );
        assert!(
            (paste.bottom()
                - bold.bottom()
                - (rem * neo_look::RIBBON_BODY.0 - rem * neo_look::RIBBON_ROW.0 * 2.) / 3.)
                .abs()
                < px(1.)
        );
    })
    .expect("window is open");
}

// ----- The backstage ----------------------------------------------------------

/// A window that shows a backstage over its document, and what it did.
struct Backstaged {
    document: FocusHandle,
    backstage: FocusHandle,
    open: bool,
    page: SharedString,
    ran: Vec<&'static str>,
}

impl Render for Backstaged {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        let _ = window;
        let mut root = div().id("window").size_full().track_focus(&self.document);
        if self.open {
            root = root.child(
                Backstage::new("backstage")
                    .focus(&self.backstage)
                    .item(BackstageItem::page("open", "打开").icon(IconName::FolderOpen))
                    .item(BackstageItem::page("info", "信息"))
                    .item(BackstageItem::command(
                        "save",
                        "保存",
                        cx.listener(|this, _, _, cx| {
                            this.ran.push("save");
                            cx.notify();
                        }),
                    ))
                    .separator()
                    .item(BackstageItem::page("export", "导出").disabled(true))
                    .selected(self.page.clone())
                    .on_select(cx.listener(|this, page: &SharedString, _, cx| {
                        this.page = page.clone();
                        cx.notify();
                    }))
                    .on_back(move |window, cx| {
                        let _ = this.update(cx, |this, cx| {
                            this.open = false;
                            window.focus(&this.document, cx);
                            cx.notify();
                        });
                    })
                    .child(div().id("page-content").test_support().child("内容")),
            );
        }
        root
    }
}

async fn open_backstage(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Backstaged>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let view = cx.new(|cx| Backstaged {
        document: cx.focus_handle(),
        backstage: cx.focus_handle(),
        open: true,
        page: "open".into(),
        ran: Vec::new(),
    });
    let shown = view.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(900.), px(600.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, _| shown,
            )
        })
        .await
        .expect("open test window");
    // As an application does on opening it.
    cx.update_window(window, |_, window, cx| {
        let focus = view.read(cx).backstage.clone();
        window.focus(&focus, cx);
    })
    .expect("window is open");
    settle(window, cx);
    (window, view)
}

#[gpui_kit::test]
async fn the_backstage_shows_the_chosen_page_and_runs_commands_at_once(cx: &mut TestAppContext) {
    let (window, view) = open_backstage(cx).await;
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find("backstage-open").selected(), Some(true));
        assert_eq!(window.find("backstage-info").selected(), Some(false));
        assert!(window.try_find("page-content").is_some());
        window.click("backstage-info", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert_eq!(view.read(cx).page.as_ref(), "info"));
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find("backstage-info").selected(), Some(true));
        // A command runs, and the page stays.
        window.click("backstage-save", cx);
        // A disabled page cannot be chosen.
        window.click("backstage-export", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| {
        assert_eq!(view.read(cx).ran, ["save"]);
        assert_eq!(view.read(cx).page.as_ref(), "info");
    });
}

#[gpui_kit::test]
async fn escape_and_the_back_arrow_go_back_to_the_document(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, view) = open_backstage(cx).await;
    cx.update_window(window, |_, window, cx| window.press("escape", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(!view.read(cx).open, "Escape went back");
        assert!(view.read(cx).document.is_focused(window), "to the document");
        assert!(window.try_find("backstage").is_none());
    })
    .expect("window is open");

    cx.update(|cx| {
        view.update(cx, |view, cx| {
            view.open = true;
            cx.notify();
        })
    });
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        let back = window.find("backstage-back");
        assert_eq!(back.label(), Some("返回"));
        window.click("backstage-back", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert!(!view.read(cx).open, "the arrow went back"));
}

#[gpui_kit::test]
async fn a_click_on_the_page_keeps_escape_working(cx: &mut TestAppContext) {
    let (window, view) = open_backstage(cx).await;
    cx.update_window(window, |_, window, cx| {
        // Nothing has the focus, as after a click elsewhere.
        window.blur(cx);
        let page = window.find("backstage-page").bounds();
        let at = gpui_kit::point(page.right() - px(20.), page.bottom() - px(20.));
        window.pointer_down(at, gpui_kit::MouseButton::Left, cx);
        window.pointer_up(at, gpui_kit::MouseButton::Left, cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| window.press("escape", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert!(!view.read(cx).open));
}

// ----- The keyboard -----------------------------------------------------------

fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(window, |_, window, cx| window.press(key, cx))
        .expect("window is open");
    settle(window, cx);
}

fn focused(id: &'static str, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    cx.update_window(window, |_, window, _| {
        window.try_find(id).and_then(|found| found.focused()) == Some(true)
    })
    .expect("window is open")
}

#[gpui_kit::test]
async fn escape_closes_the_panel_shown_for_the_moment_and_gives_the_document_the_focus(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(1100., cx).await;
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.collapsed = true;
            cx.notify();
        })
    });
    settle(window, cx);
    cx.update_window(window, |_, window, cx| window.click("ribbon-tab-home", cx))
        .expect("window is open");
    settle(window, cx);
    // Into the panel, as Tab goes from the tabs.
    for _ in 0..12 {
        if focused("paste", window, cx) {
            break;
        }
        press("tab", window, cx);
    }
    assert!(
        focused("paste", window, cx),
        "Tab reaches the panel's commands"
    );
    press("escape", window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(
            window.try_find("ribbon-panel").is_none(),
            "Escape closed it"
        );
        assert!(
            harness.read(cx).document.is_focused(window),
            "the document has the focus back"
        );
    })
    .expect("window is open");
    cx.update(|cx| {
        assert!(harness.read(cx).collapsed, "and the ribbon stays folded");
        assert!(harness.read(cx).ran.is_empty());
    });
}

#[gpui_kit::test]
async fn a_folded_group_closes_on_escape_and_after_its_command(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.simulate_window_resize(window, size(px(480.), px(400.)));
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        window.click("ribbon-group-editing-fold", cx)
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("find").is_some(), "it opened");
    })
    .expect("window is open");
    press("escape", window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("find").is_none(), "Escape closed it");
        window.click("ribbon-group-editing-fold", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| window.click("find", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert_eq!(harness.read(cx).ran, ["find"]));
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("find").is_none(), "its command closed it");
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn a_tab_the_keyboard_moves_to_scrolls_into_view(cx: &mut TestAppContext) {
    let (window, harness) = open(1100., cx).await;
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.in_table = true;
            cx.notify();
        })
    });
    cx.simulate_window_resize(window, size(px(150.), px(400.)));
    settle(window, cx);
    let past_the_edge = |window: &Window| {
        let tab = window.find("ribbon-tab-table").bounds();
        tab.right() > window.viewport_size().width + px(0.5)
    };
    cx.update_window(window, |_, window, _| {
        assert!(
            past_the_edge(window),
            "the window is too narrow for every tab"
        );
    })
    .expect("window is open");
    for _ in 0..4 {
        if focused("ribbon-tab-home", window, cx) {
            break;
        }
        press("tab", window, cx);
    }
    assert!(focused("ribbon-tab-home", window, cx));
    press("end", window, cx);
    assert!(focused("ribbon-tab-table", window, cx));
    cx.update_window(window, |_, window, _| {
        assert!(!past_the_edge(window), "the tab came into view");
    })
    .expect("window is open");
}

/// A folded ribbon told nothing of what its commands act on.
struct Unaware {
    ran: usize,
}

impl Render for Unaware {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            Ribbon::new("ribbon")
                .tab(RibbonTab::new("home", "开始"))
                .tab(RibbonTab::new("insert", "插入"))
                .selected("home")
                .collapsed(true)
                .group(RibbonGroup::new("pages", "页面").child(
                    RibbonButton::new("page-break", IconName::File, "分页").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.ran += 1;
                            cx.notify();
                        },
                    )),
                )),
        )
    }
}

#[gpui_kit::test]
async fn without_the_content_escape_leaves_the_focus_on_the_ribbon(cx: &mut TestAppContext) {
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
                        size(px(900.), px(400.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Unaware { ran: 0 }),
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    // From the tab that showed it, Escape closes the panel and the tab
    // keeps the focus.
    cx.update_window(window, |_, window, cx| window.click("ribbon-tab-home", cx))
        .expect("window is open");
    settle(window, cx);
    press("escape", window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("ribbon-panel").is_none());
    })
    .expect("window is open");
    assert!(focused("ribbon-tab-home", window, cx));
    // From a command in it, the focus stays with the ribbon, not lost with
    // the panel.
    cx.update_window(window, |_, window, cx| window.click("ribbon-tab-home", cx))
        .expect("window is open");
    settle(window, cx);
    press("tab", window, cx);
    assert!(focused("page-break", window, cx));
    press("escape", window, cx);
    cx.update_window(window, |_, window, cx| {
        assert!(window.try_find("ribbon-panel").is_none());
        assert!(window.focused(cx).is_some(), "the focus is not lost");
    })
    .expect("window is open");
    press("tab", window, cx);
    assert!(
        focused("ribbon-tab-home", window, cx),
        "Tab goes on from the ribbon"
    );
}

/// A ribbon whose application tab drops a menu.
struct WithAppMenu {
    ran: Vec<&'static str>,
}

impl Render for WithAppMenu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let save = std::rc::Rc::new(cx.listener(|this: &mut Self, _, _, cx| {
            this.ran.push("save");
            cx.notify();
        }));
        div().size_full().child(
            Ribbon::new("ribbon")
                .tab(RibbonTab::app("file", "文件"))
                .tab(RibbonTab::new("home", "开始"))
                .selected("home")
                .app_menu(move |menu, _, _| {
                    let save = save.clone();
                    menu.accessibility_label("文件")
                        .item(
                            MenuItem::new("保存")
                                .on_click(move |event, window, cx| save(event, window, cx)),
                        )
                        .separator()
                        .item(MenuItem::new("关闭").disabled(true))
                })
                .group(RibbonGroup::new("pages", "页面").child(div().w(px(40.)).h(px(20.)))),
        )
    }
}

#[gpui_kit::test]
async fn the_application_tab_drops_its_menu_whose_commands_run(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let view = cx.new(|_| WithAppMenu { ran: Vec::new() });
    let shown = view.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(900.), px(400.)),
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
    cx.update_window(window, |_, window, cx| window.click("ribbon-tab-file", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        let menus = window.find_all_by_role(gpui_kit::Role::Menu);
        assert_eq!(menus.len(), 1, "the tab dropped its menu");
        assert_eq!(menus[0].label(), Some("文件"));
        let close = window
            .find_all_by_label("关闭")
            .into_iter()
            .find(|found| found.role() == Some(gpui_kit::Role::MenuItem));
        assert!(close.is_some(), "the menu holds every item");
        window.within("popup-menu").click(0usize, cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.find_all_by_role(gpui_kit::Role::Menu).is_empty());
    })
    .expect("window is open");
    cx.update(|cx| {
        assert_eq!(view.read(cx).ran, ["save"]);
    });
}

// ----- A gallery of icons -----------------------------------------------------

/// A window with a slide transition's gallery: each choice an icon over its
/// name, and one with a preview as well.
struct Transitions {
    picked: SharedString,
}

const TRANSITIONS: [(&str, &str, IconName); 5] = [
    ("none", "无", IconName::Ban),
    ("fade", "淡出", IconName::Blend),
    ("push", "推进", IconName::ArrowRightToLine),
    ("wipe", "擦除", IconName::Eraser),
    ("split", "分割", IconName::SquareSplitHorizontal),
];

impl Render for Transitions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items =
            TRANSITIONS.map(|(id, label, icon)| RibbonGalleryItem::new(id, label).icon(icon));
        let drawn = RibbonGalleryItem::new("drawn", "自定义")
            .icon(IconName::Zap)
            .preview(|_, _| div().size(px(20.)).into_any_element());
        div().size_full().p_4().child(
            RibbonGallery::new("transitions", "切换效果")
                .visible(3)
                .items(items)
                .item(drawn)
                .selected(Some(self.picked.clone()))
                .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                    this.picked = id.clone();
                    cx.notify();
                })),
        )
    }
}

async fn open_transitions(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Transitions>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let view = cx.new(|_| Transitions {
        picked: "fade".into(),
    });
    let shown = view.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(900.), px(500.)),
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

/// Where a tile and its icon and label were drawn in the last frame.
fn icon_tile(
    tile: &'static str,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> (
    Bounds<Pixels>,
    Option<Bounds<Pixels>>,
    Option<Bounds<Pixels>>,
) {
    let bounds = cx
        .update_window(window, |_, window, _| window.find(tile).bounds())
        .expect("window is open");
    let mut visual = gpui_kit::VisualTestContext::from_window(window, cx);
    let icon = visual.debug_bounds(format!("{tile}-icon").leak());
    let label = visual.debug_bounds(format!("{tile}-label").leak());
    (bounds, icon, label)
}

/// An icon centered over a name centered under it, the two centered as one
/// top to bottom, in the row and among all the choices, at a large ribbon
/// button's icon size in a tile as tall as the ribbon's body.
fn assert_centered_icon_over_name(
    tile: &'static str,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) {
    let (bounds, icon, label) = icon_tile(tile, window, cx);
    let icon = icon.unwrap_or_else(|| panic!("{tile} draws its icon"));
    let label = label.unwrap_or_else(|| panic!("{tile} draws its label"));
    let middle = bounds.center().x;
    assert!(
        (icon.center().x - middle).abs() < px(0.5),
        "{tile}: the icon is centered, {icon:?} in {bounds:?}"
    );
    assert!(
        (label.center().x - middle).abs() < px(0.5),
        "{tile}: the label is centered, {label:?} in {bounds:?}"
    );
    assert!(
        label.size.width < bounds.size.width - px(16.),
        "{tile}: the label is as wide as its words, {label:?}"
    );
    let rem = cx
        .update_window(window, |_, window, _| window.rem_size())
        .expect("window is open");
    let side = neo_look::RIBBON_ICON.to_pixels(rem);
    assert_eq!(icon.size, size(side, side), "{tile}: a large button's icon");
    assert_eq!(
        bounds.size.height,
        neo_look::RIBBON_BODY.to_pixels(rem),
        "{tile}: as tall as the ribbon's body"
    );
    assert!(
        icon.bottom() <= label.top(),
        "{tile}: the icon is over its name"
    );
    // The icon and its name, as one, sit in the middle of the tile top to
    // bottom, with as much room over the icon as under the name.
    let group = (icon.top() + label.bottom()) / 2.;
    assert!(
        (group - bounds.center().y).abs() <= px(0.5),
        "{tile}: the icon and its name are centered top to bottom, from {:?} to {:?} in {bounds:?}",
        icon.top(),
        label.bottom()
    );
}

#[gpui_kit::test]
async fn an_icon_tile_centers_its_icon_over_its_name(cx: &mut TestAppContext) {
    let (window, _) = open_transitions(cx).await;
    for tile in ["transitions-none", "transitions-fade", "transitions-push"] {
        assert_centered_icon_over_name(tile, window, cx);
    }
    cx.update_window(window, |_, window, cx| window.click("transitions-more", cx))
        .expect("window is open");
    settle(window, cx);
    for tile in [
        "transitions-all-none",
        "transitions-all-wipe",
        "transitions-all-split",
    ] {
        assert_centered_icon_over_name(tile, window, cx);
    }
    // A preview wins over an icon.
    let (_, icon, label) = icon_tile("transitions-all-drawn", window, cx);
    assert_eq!(icon, None, "the preview is drawn, not the icon");
    assert!(label.is_some());
}

#[gpui_kit::test]
async fn an_icon_tile_is_named_and_marked_and_picks_its_choice(cx: &mut TestAppContext) {
    let (window, view) = open_transitions(cx).await;
    cx.update_window(window, |_, window, cx| {
        let fade = window.find("transitions-fade");
        assert_eq!(fade.label(), Some("淡出"), "a screen reader says its name");
        assert_eq!(fade.selected(), Some(true));
        assert_eq!(window.find("transitions-none").selected(), Some(false));
        window.click("transitions-push", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert_eq!(view.read(cx).picked.as_ref(), "push"));
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find("transitions-push").selected(), Some(true));
        assert_eq!(window.find("transitions-fade").selected(), Some(false));
        window.click("transitions-more", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| {
        let push = window.find("transitions-all-push");
        assert_eq!(push.selected(), Some(true), "marked among all of them too");
        assert_eq!(window.find("transitions-all-split").label(), Some("分割"));
        window.click("transitions-all-split", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert_eq!(view.read(cx).picked.as_ref(), "split"));
}

// ----- The row follows the current choice ------------------------------------

/// A gallery of `count` choices, `c1` to `c{count}`, four to a row.
struct Choices {
    count: usize,
    picked: Option<SharedString>,
}

impl Render for Choices {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items = (1..=self.count).map(|at| {
            let id = format!("c{at}");
            RibbonGalleryItem::new(id.clone(), id)
        });
        div().size_full().p_4().child(
            RibbonGallery::new("choices", "选项")
                .visible(4)
                .items(items)
                .selected(self.picked.clone())
                .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                    this.picked = Some(id.clone());
                    cx.notify();
                })),
        )
    }
}

async fn open_choices(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Choices>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let view = cx.new(|_| Choices {
        count: 12,
        picked: None,
    });
    let shown = view.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(900.), px(500.)),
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

/// Shows `count` choices with `picked` current.
fn show_choices(
    count: usize,
    picked: Option<&str>,
    window: AnyWindowHandle,
    view: &Entity<Choices>,
    cx: &mut TestAppContext,
) {
    view.update(cx, |view, cx| {
        view.count = count;
        view.picked = picked.map(SharedString::from);
        cx.notify();
    });
    settle(window, cx);
}

/// The choices the row shows, in order.
fn row_of_choices(window: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<String> {
    cx.update_window(window, |_, window, _| {
        (1..=12)
            .map(|at| format!("c{at}"))
            .filter(|id| window.try_find(format!("choices-{id}")).is_some())
            .collect()
    })
    .expect("window is open")
}

#[gpui_kit::test]
async fn the_row_shows_the_run_of_choices_with_the_current_one(cx: &mut TestAppContext) {
    let (window, view) = open_choices(cx).await;
    // The tenth of twelve is in the third run of four.
    show_choices(12, Some("c10"), window, &view, cx);
    assert_eq!(row_of_choices(window, cx), ["c9", "c10", "c11", "c12"]);
    cx.update_window(window, |_, window, cx| {
        assert_eq!(window.find("choices-c10").selected(), Some(true));
        assert_eq!(window.find("choices-c9").selected(), Some(false));
        window.click("choices-more", cx);
    })
    .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        for at in 1..=12 {
            assert!(
                window.try_find(format!("choices-all-c{at}")).is_some(),
                "\"more\" still shows all of them, c{at} too"
            );
        }
        assert_eq!(window.find("choices-all-c10").selected(), Some(true));
    })
    .expect("window is open");

    // In the first run, with none current or with one that is not there,
    // the row is the first four, as before.
    for picked in [Some("c2"), Some("c4"), None, Some("gone")] {
        show_choices(12, picked, window, &view, cx);
        assert_eq!(
            row_of_choices(window, cx),
            ["c1", "c2", "c3", "c4"],
            "with {picked:?} current"
        );
    }
    show_choices(12, Some("c5"), window, &view, cx);
    assert_eq!(row_of_choices(window, cx), ["c5", "c6", "c7", "c8"]);
}

#[gpui_kit::test]
async fn a_short_last_run_shows_the_last_full_row(cx: &mut TestAppContext) {
    let (window, view) = open_choices(cx).await;
    // Ten choices: the last run, c9 and c10, would leave the row half
    // empty and narrower, so the row is the last four.
    for picked in ["c9", "c10"] {
        show_choices(10, Some(picked), window, &view, cx);
        assert_eq!(
            row_of_choices(window, cx),
            ["c7", "c8", "c9", "c10"],
            "with {picked} current"
        );
        cx.update_window(window, |_, window, _| {
            assert_eq!(
                window.find(format!("choices-{picked}")).selected(),
                Some(true)
            );
        })
        .expect("window is open");
    }
    // Four choices or fewer need no "more", and show as they are.
    show_choices(3, Some("c3"), window, &view, cx);
    assert_eq!(row_of_choices(window, cx), ["c1", "c2", "c3"]);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find("choices-more").is_none());
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn a_choice_picked_among_all_of_them_comes_into_the_row(cx: &mut TestAppContext) {
    let (window, view) = open_choices(cx).await;
    show_choices(12, Some("c2"), window, &view, cx);
    cx.update_window(window, |_, window, cx| window.click("choices-more", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, cx| window.click("choices-all-c11", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update(|cx| assert_eq!(view.read(cx).picked.as_deref(), Some("c11")));
    assert_eq!(row_of_choices(window, cx), ["c9", "c10", "c11", "c12"]);
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("choices-c11").selected(), Some(true));
    })
    .expect("window is open");
}

// ----- A tile's tip -----------------------------------------------------------

/// A gallery whose choices tell their tip: their name, or a longer text
/// given for them, with an icon, a preview or neither, three to a row.
struct Tips;

const PUSH_TIP: &str = "推进：下一张从右边推进来";
const FACET_TIP: &str = "平面：标题用等线 Light，正文用等线";

impl Render for Tips {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let swatch =
            |_: &mut Window, _: &mut gpui_kit::App| div().w(px(40.)).h(px(24.)).into_any_element();
        div().size_full().p_4().child(
            RibbonGallery::new("tips", "主题")
                .visible(3)
                .item(RibbonGalleryItem::new("fade", "淡出").icon(IconName::Blend))
                .item(RibbonGalleryItem::new("office", "Office").preview(swatch))
                .item(
                    RibbonGalleryItem::new("facet", "平面")
                        .preview(swatch)
                        .tooltip(FACET_TIP),
                )
                .item(
                    RibbonGalleryItem::new("push", "推进")
                        .icon(IconName::ArrowRightToLine)
                        .tooltip(PUSH_TIP),
                )
                .item(RibbonGalleryItem::new("plain", "正文")),
        )
    }
}

async fn open_tips(cx: &mut TestAppContext) -> AnyWindowHandle {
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
                        size(px(900.), px(500.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Tips),
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    window
}

/// Moves the pointer to `at` and lets it rest there longer than a tooltip
/// waits.
fn rest_pointer(at: gpui_kit::Point<Pixels>, window: AnyWindowHandle, cx: &mut TestAppContext) {
    gpui_kit::VisualTestContext::from_window(window, cx).simulate_mouse_move(
        at,
        None,
        gpui_kit::Modifiers::none(),
    );
    settle(window, cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(1200));
    settle(window, cx);
}

/// The tooltip shown while the pointer rests on the name of `tile`, under
/// its icon or its preview, if any.
fn tip_over_name(
    tile: &'static str,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> Option<String> {
    // Away first, so that no other tile's tip is still showing.
    rest_pointer(gpui_kit::point(px(880.), px(480.)), window, cx);
    let shown = cx
        .update_window(window, |_, window, _| {
            window.try_find("neo-tooltip").is_some()
        })
        .expect("window is open");
    assert!(!shown, "no tip with the pointer away");
    let name = gpui_kit::VisualTestContext::from_window(window, cx)
        .debug_bounds(format!("{tile}-label").leak())
        .unwrap_or_else(|| panic!("{tile} draws its name"));
    rest_pointer(name.center(), window, cx);
    cx.update_window(window, |_, window, _| {
        window.try_find("neo-tooltip").map(|note| {
            assert_eq!(note.role(), Some(gpui_kit::Role::Tooltip), "neo-ui's own");
            note.label().unwrap_or_default().to_owned()
        })
    })
    .expect("window is open")
}

#[gpui_kit::test]
async fn a_tile_shows_its_tip_over_its_name_too(cx: &mut TestAppContext) {
    let window = open_tips(cx).await;
    // In the row: an icon's tile and a preview's, by their names, and a
    // preview's with a longer text.
    assert_eq!(
        tip_over_name("tips-fade", window, cx).as_deref(),
        Some("淡出")
    );
    assert_eq!(
        tip_over_name("tips-office", window, cx).as_deref(),
        Some("Office")
    );
    assert_eq!(
        tip_over_name("tips-facet", window, cx).as_deref(),
        Some(FACET_TIP)
    );
    // A screen reader still says the name, not the tip.
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("tips-facet").label(), Some("平面"));
    })
    .expect("window is open");

    // Among all of them, under "more".
    cx.update_window(window, |_, window, cx| window.click("tips-more", cx))
        .expect("window is open");
    settle(window, cx);
    assert_eq!(
        tip_over_name("tips-all-push", window, cx).as_deref(),
        Some(PUSH_TIP)
    );
    assert_eq!(
        tip_over_name("tips-all-office", window, cx).as_deref(),
        Some("Office")
    );
    assert_eq!(
        tip_over_name("tips-all-plain", window, cx).as_deref(),
        Some("正文")
    );
}

/// Large buttons of both kinds side by side with an icon gallery, as a
/// ribbon's group of review commands mixes them.
struct LargeFaces;

impl Render for LargeFaces {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui_kit::component::h_flex()
            .items_start()
            .gap_2()
            .child(RibbonButton::new(
                "plain",
                IconName::MessageSquarePlus,
                "新建批注",
            ))
            .child(RibbonButton::new("drop", IconName::Eye, "显示批注").caret())
            .child(
                RibbonSplitButton::new("split", IconName::ClipboardPaste, "粘贴")
                    .large()
                    .menu(|menu, _, _| menu.item("只保留文本")),
            )
            .child(
                RibbonGallery::new("lines", "样式")
                    .item(RibbonGalleryItem::new("a", "淡出").icon(IconName::Blend))
                    .item(RibbonGalleryItem::new("b", "推进").icon(IconName::ArrowRightToLine)),
            )
    }
}

#[gpui_kit::test]
async fn large_faces_put_their_icons_on_one_line_and_their_names_on_another(
    cx: &mut TestAppContext,
) {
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
                        size(px(900.), px(300.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| LargeFaces),
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    let found = |id: &'static str, cx: &mut TestAppContext| {
        cx.update_window(window, |_, window, _| window.find(id).bounds())
            .expect("window is open")
    };
    let (plain, drop) = (found("plain", cx), found("drop", cx));
    let (body, arrow) = (found("split", cx), found("split-arrow", cx));
    let tile = found("lines-a", cx);
    let mut visual = gpui_kit::VisualTestContext::from_window(window, cx);
    let mut part = |name: &'static str| {
        visual
            .debug_bounds(name)
            .unwrap_or_else(|| panic!("{name} is drawn"))
    };
    let icons = [
        part("plain-icon"),
        part("drop-icon"),
        part("split-icon"),
        part("lines-a-icon"),
    ];
    let names = [
        part("plain-label"),
        part("drop-label"),
        part("split-label"),
        part("lines-a-label"),
    ];
    for icon in &icons[1..] {
        assert!(
            (icon.top() - icons[0].top()).abs() <= px(0.5),
            "every large icon stands on one line: {icons:?}"
        );
    }
    for name in &names[1..] {
        assert!(
            (name.top() - names[0].top()).abs() <= px(0.5)
                && (name.bottom() - names[0].bottom()).abs() <= px(0.5),
            "every name stands on one line: {names:?}"
        );
    }
    // What lights up on hover or when chosen spans the same height: a large
    // button whole, a split button its body and its arrow together.
    for bounds in [drop, tile] {
        assert_eq!(bounds.top(), plain.top(), "{bounds:?} against {plain:?}");
        assert_eq!(bounds.size.height, plain.size.height);
    }
    assert_eq!(body.top(), plain.top());
    assert_eq!(
        body.bottom(),
        arrow.top(),
        "the arrow starts where the body ends"
    );
    assert_eq!(arrow.bottom(), plain.bottom());
    assert!(
        body.bottom() > icons[2].bottom() && body.bottom() < names[2].top(),
        "the split button's body holds its icon and its arrow its name"
    );
}

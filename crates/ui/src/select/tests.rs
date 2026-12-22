// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Selects and combo boxes driven as a person drives them: from the keys,
//! by typing a name, with the pointer; and what a screen reader hears.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::test::{ElementSnapshot, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, ElementId, Entity, InteractiveElement,
    IntoElement, ParentElement, Render, Role, SharedString, Styled, TestAppContext, Window,
    WindowBounds, WindowOptions, div, px, rems, size,
};
use neo_look::{Look, Motion};

use super::{ComboBox, ComboFilter, Select, SelectOption, found};

/// A form with a select of fruit, a searchable one of fonts and a font size
/// box, kept here as an owner keeps them.
struct Harness {
    fruit: Option<&'static str>,
    fruit_shown: Option<&'static str>,
    picked: Vec<&'static str>,
    font: Option<&'static str>,
    size: SharedString,
    committed: Vec<String>,
    cancelled: usize,
    fruits: Rc<[SelectOption<&'static str>]>,
    fonts: Rc<[SelectOption<&'static str>]>,
    sizes: Rc<[SharedString]>,
    face: SharedString,
    faces: Rc<[SharedString]>,
    face_aliases: Rc<[Rc<[SharedString]>]>,
}

impl Harness {
    fn new() -> Self {
        Self {
            fruit: Some("banana"),
            fruit_shown: None,
            picked: Vec::new(),
            font: Some("song"),
            size: "12".into(),
            committed: Vec::new(),
            cancelled: 0,
            fruits: Rc::from(vec![
                SelectOption::new("apple", "Apple"),
                SelectOption::new("apricot", "Apricot").hint("杏"),
                SelectOption::new("banana", "Banana"),
                SelectOption::new("blueberry", "Blueberry").disabled(true),
                SelectOption::new("cherry", "Cherry"),
                SelectOption::new("bilberry", "Bilberry"),
            ]),
            fonts: Rc::from(vec![
                SelectOption::new("song", "宋体").search_aliases(["SimSun", "Song"]),
                SelectOption::new("hei", "黑体").search_aliases(["SimHei"]),
                SelectOption::new("arial", "Arial").preview(|_, _| div().child("Arial Aa")),
                SelectOption::new("calibri", "Calibri"),
            ]),
            sizes: ["8", "9", "10", "10.5", "12", "14", "72"]
                .into_iter()
                .map(SharedString::from)
                .collect(),
            face: "Arial".into(),
            faces: ["宋体", "黑体", "Arial"]
                .into_iter()
                .map(SharedString::from)
                .collect(),
            // Arial has none: the list is shorter than the suggestions.
            face_aliases: Rc::from(vec![
                Rc::from(vec![SharedString::from("SimSun")]),
                Rc::from(vec![SharedString::from("SimHei")]),
            ]),
        }
    }
}

/// What the font size box hands its text to: the harness takes a number
/// from 1 to 409, and says what is wrong with anything else.
fn take_size(
    cx: &mut Context<Harness>,
) -> impl Fn(&str, &mut Window, &mut App) -> Result<(), SharedString> + 'static {
    let view = cx.weak_entity();
    move |text, _, cx| {
        view.update(cx, |this, cx| {
            this.committed.push(text.to_string());
            match text.trim().parse::<f32>() {
                Ok(size) if (1. ..=409.).contains(&size) => {
                    this.size = text.trim().to_string().into();
                    cx.notify();
                    Ok(())
                }
                _ => Err("请输入 1 到 409 之间的数字".into()),
            }
        })
        .unwrap_or(Ok(()))
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut fruit = Select::new("fruit", self.fruits.clone())
            .selected(self.fruit)
            .accessibility_label("水果")
            .on_change(cx.listener(|this, value: &&'static str, _, cx| {
                this.picked.push(value);
                this.fruit = Some(value);
                cx.notify();
            }))
            .w(rems(12.));
        if let Some(shown) = self.fruit_shown {
            fruit = fruit.shown_text(shown);
        }
        let cancelled = cx.weak_entity();
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .child(fruit)
            .child(
                Select::new("font", self.fonts.clone())
                    .selected(self.font)
                    .searchable(true)
                    .accessibility_label("字体")
                    .on_change(cx.listener(|this, value: &&'static str, _, cx| {
                        this.font = Some(value);
                        cx.notify();
                    }))
                    .w(rems(12.)),
            )
            .child(
                ComboBox::new("size", self.size.clone())
                    .suggestions(self.sizes.clone())
                    .filter(ComboFilter::Prefix)
                    .numeric(true)
                    .accessibility_label("字号")
                    .on_commit(take_size(cx))
                    .on_cancel(move |_, cx| {
                        cancelled
                            .update(cx, |this, cx| {
                                this.cancelled += 1;
                                cx.notify();
                            })
                            .ok();
                    })
                    .w(rems(6.)),
            )
            .child(div().id("after").w(px(10.)).h(px(10.)))
            .child(
                ComboBox::new("face", self.face.clone())
                    .suggestions(self.faces.clone())
                    .search_aliases(self.face_aliases.clone())
                    .filter(ComboFilter::Prefix)
                    .accessibility_label("字体名")
                    .on_commit({
                        let view = cx.weak_entity();
                        move |text, _, cx| {
                            view.update(cx, |this, cx| {
                                this.committed.push(text.to_string());
                                this.face = text.to_string().into();
                                cx.notify();
                            })
                            .ok();
                            Ok(())
                        }
                    })
                    .w(rems(8.)),
            )
    }
}

async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let harness = cx.new(|_| Harness::new());
    let view = harness.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(480.), px(560.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, _| view,
            )
        })
        .await
        .expect("open test window");
    // Focus and blur are told only in a window in front, as a real one is.
    cx.update_window(window, |_, window, _| window.activate_window())
        .expect("window is open");
    settle(window, cx);
    (window, harness)
}

/// Draws a few frames, running what they set off.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..3 {
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
            .expect("window is open");
        cx.run_until_parked();
    }
}

fn press(keys: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    for key in keys.split_whitespace() {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        settle(window, cx);
    }
}

fn type_text(text: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(window, |_, window, cx| window.input(text, cx))
        .expect("window is open");
    settle(window, cx);
}

/// Moves the focus as Tab does until the element `id` has it.
fn focus(id: &'static str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..12 {
        let there = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                if window.try_find(id).and_then(|found| found.focused()) == Some(true) {
                    return true;
                }
                window.focus_next(cx);
                false
            })
            .expect("window is open");
        if there {
            return;
        }
    }
    panic!("Tab never reached {id}");
}

/// The options of the open list: what each is called, and whether the keys
/// are on it.
fn options(window: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<(String, bool)> {
    cx.update_window(window, |_, window, _| {
        window
            .find_all_by_role(Role::ListBoxOption)
            .into_iter()
            .map(|option| {
                (
                    option.label().unwrap_or_default().to_string(),
                    option.selected() == Some(true),
                )
            })
            .collect()
    })
    .expect("window is open")
}

fn highlighted(window: AnyWindowHandle, cx: &mut TestAppContext) -> Option<String> {
    options(window, cx)
        .into_iter()
        .find(|(_, on)| *on)
        .map(|(label, _)| label)
}

fn picked(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<&'static str> {
    cx.update(|cx| harness.read(cx).picked.clone())
}

fn list_open(window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    cx.update_window(window, |_, window, _| {
        !window.find_all_by_role(Role::ListBox).is_empty()
    })
    .expect("window is open")
}

#[gpui_kit::test]
async fn a_select_is_a_combo_box_named_for_what_it_chooses(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx).await;
    cx.update_window(window, |_, window, _| {
        let fruit = window.find("fruit");
        assert_eq!(fruit.role(), Some(Role::ComboBox));
        assert_eq!(fruit.label(), Some("水果"));
        assert_eq!(fruit.value(), Some("Banana"));
        assert_eq!(fruit.expanded(), Some(false));
    })
    .expect("window is open");

    // Chosen out of the list: what the owner says it shows.
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.fruit = Some("kiwi");
            this.fruit_shown = Some("Kiwi (none left)");
            cx.notify();
        })
    });
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("fruit").value(), Some("Kiwi (none left)"));
    })
    .expect("window is open");
    // Nothing chosen: the placeholder.
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.fruit = None;
            this.fruit_shown = None;
            cx.notify();
        })
    });
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("fruit").value(), Some("请选择"));
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn the_list_is_a_list_box_of_options_in_their_places(cx: &mut TestAppContext) {
    let (window, _) = open(cx).await;
    focus("fruit", window, cx);
    press("down", window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("fruit").expanded(), Some(true));
        let lists = window.find_all_by_role(Role::ListBox);
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].label(), Some("水果"));
        let options = window.find_all_by_role(Role::ListBoxOption);
        assert_eq!(options.len(), 6);
        assert_eq!(options[1].label(), Some("Apricot, 杏"), "with its hint");
        assert_eq!(options[3].disabled(), Some(true));
    })
    .expect("window is open");
    // The keys start on the one chosen.
    assert_eq!(highlighted(window, cx).as_deref(), Some("Banana"));
}

#[gpui_kit::test]
async fn the_keys_move_past_what_cannot_be_chosen_and_enter_picks(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus("fruit", window, cx);
    press("down down", window, cx);
    // Blueberry cannot be chosen: Down goes on to Cherry.
    assert_eq!(highlighted(window, cx).as_deref(), Some("Cherry"));
    press("end", window, cx);
    assert_eq!(highlighted(window, cx).as_deref(), Some("Bilberry"));
    press("down", window, cx);
    assert_eq!(
        highlighted(window, cx).as_deref(),
        Some("Bilberry"),
        "it stops at the end"
    );
    press("home up", window, cx);
    assert_eq!(highlighted(window, cx).as_deref(), Some("Apple"));
    assert!(picked(&harness, cx).is_empty(), "moving picks nothing");
    press("enter", window, cx);
    assert_eq!(picked(&harness, cx), ["apple"]);
    assert!(!list_open(window, cx), "the list closed");
    cx.update_window(window, |_, window, _| {
        assert_eq!(
            window.find("fruit").focused(),
            Some(true),
            "the focus came back"
        );
        assert_eq!(window.find("fruit").value(), Some("Apple"));
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn escape_closes_the_list_and_keeps_the_value(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus("fruit", window, cx);
    press("down down escape", window, cx);
    assert!(!list_open(window, cx));
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("fruit").focused(), Some(true));
        assert_eq!(window.find("fruit").value(), Some("Banana"));
    })
    .expect("window is open");
    assert!(picked(&harness, cx).is_empty());
}

#[gpui_kit::test]
async fn closed_a_typed_name_picks_its_choice(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus("fruit", window, cx);
    type_text("c", window, cx);
    assert_eq!(picked(&harness, cx), ["cherry"]);
    // After a pause, the same letter again and again goes round the B's,
    // past Blueberry.
    cx.executor().advance_clock(Duration::from_millis(1100));
    type_text("b", window, cx);
    type_text("b", window, cx);
    assert_eq!(picked(&harness, cx), ["cherry", "bilberry", "banana"]);
    assert!(!list_open(window, cx), "it stays closed");
}

#[gpui_kit::test]
async fn a_pause_starts_the_typed_name_afresh(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus("fruit", window, cx);
    type_text("a", window, cx);
    type_text("p", window, cx);
    type_text("r", window, cx);
    // "a" goes to Apple; "apr", typed quickly, to Apricot.
    assert_eq!(picked(&harness, cx), ["apple", "apricot"]);
    cx.executor().advance_clock(Duration::from_millis(1100));
    type_text("c", window, cx);
    assert_eq!(picked(&harness, cx), ["apple", "apricot", "cherry"]);
}

#[gpui_kit::test]
async fn open_a_typed_name_only_moves_the_keys_until_enter(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus("fruit", window, cx);
    press("down", window, cx);
    type_text("c", window, cx);
    assert_eq!(highlighted(window, cx).as_deref(), Some("Cherry"));
    assert!(picked(&harness, cx).is_empty());
    press("enter", window, cx);
    assert_eq!(picked(&harness, cx), ["cherry"]);
}

#[gpui_kit::test]
async fn the_owner_keeps_the_value(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.fruit = Some("cherry");
            cx.notify();
        })
    });
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("fruit").value(), Some("Cherry"));
    })
    .expect("window is open");
    assert!(
        picked(&harness, cx).is_empty(),
        "its own change is not told back"
    );
    // Picking what is chosen already tells nothing.
    focus("fruit", window, cx);
    press("down enter", window, cx);
    assert!(picked(&harness, cx).is_empty());
}

#[gpui_kit::test]
async fn a_click_opens_the_list_and_a_click_picks(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    cx.update_window(window, |_, window, cx| {
        window.click((ElementId::from("fruit"), "select-face"), cx)
    })
    .expect("window is open");
    settle(window, cx);
    assert!(list_open(window, cx));
    let list: ElementId = (ElementId::from("fruit"), "select-list").into();
    let cherry: ElementId = (list, SharedString::from("option-4")).into();
    cx.update_window(window, |_, window, cx| window.click(cherry, cx))
        .expect("window is open");
    settle(window, cx);
    assert_eq!(picked(&harness, cx), ["cherry"]);
    assert!(!list_open(window, cx));
}

/// The whole row is the option, not only its words: the highlight, the hover
/// and the click reach from edge to edge of the list.
#[gpui_kit::test]
async fn a_row_fills_the_list(cx: &mut TestAppContext) {
    let (window, _) = open(cx).await;
    cx.update_window(window, |_, window, cx| {
        window.click((ElementId::from("fruit"), "select-face"), cx)
    })
    .expect("window is open");
    settle(window, cx);
    let list: ElementId = (ElementId::from("fruit"), "select-list").into();
    let cherry: ElementId = (list.clone(), SharedString::from("option-4")).into();
    cx.update_window(window, |_, window, _| {
        let (list, row) = (window.find(list).bounds(), window.find(cherry).bounds());
        let short = list.size.width - row.size.width;
        assert!(
            short <= px(9.),
            "the row is {short:?} narrower than the list"
        );
    })
    .expect("window is open");
}

/// Where `id` was drawn in the last frame.
fn bounds_of(
    id: ElementId,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> Bounds<gpui_kit::Pixels> {
    cx.update_window(window, |_, window, _| window.find(id).bounds())
        .expect("window is open")
}

/// Whether a scroll bar was drawn in the last frame.
fn scroll_bar_shown(window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    gpui_kit::VisualTestContext::from_window(window, cx)
        .debug_bounds("neo-scrollbar")
        .is_some()
}

/// The list is as wide as what it drops from, its left and right edges with
/// that one's, a narrow box's too, and shows no scroll bar while every
/// option fits.
#[gpui_kit::test]
async fn the_list_is_as_wide_as_its_owner_and_scrolls_only_when_it_must(cx: &mut TestAppContext) {
    let (window, _) = open(cx).await;
    let near = |a: gpui_kit::Pixels, b: gpui_kit::Pixels| (a - b).abs() < px(0.5);
    let face: ElementId = (ElementId::from("fruit"), "select-face").into();
    cx.update_window(window, |_, window, cx| window.click(face, cx))
        .expect("window is open");
    settle(window, cx);
    let (select, list) = (
        bounds_of("fruit".into(), window, cx),
        bounds_of((ElementId::from("fruit"), "select-list").into(), window, cx),
    );
    assert!(
        near(list.left(), select.left()) && near(list.right(), select.right()),
        "the list {list:?} lines up with the select {select:?}"
    );
    assert!(!scroll_bar_shown(window, cx), "six options all fit");
    press("escape", window, cx);
    // The font size box is narrower than the 8 rem a list once took at least.
    let toggle: ElementId = (ElementId::from("size"), "combobox-toggle").into();
    cx.update_window(window, |_, window, cx| window.click(toggle, cx))
        .expect("window is open");
    settle(window, cx);
    let (field, list) = (
        bounds_of(
            (ElementId::from("size"), "combobox-root").into(),
            window,
            cx,
        ),
        bounds_of(
            (ElementId::from("size"), "combobox-list").into(),
            window,
            cx,
        ),
    );
    assert!(
        near(list.left(), field.left()) && near(list.right(), field.right()),
        "the list {list:?} lines up with the box {field:?}"
    );
}

/// A select of many options shows a scroll bar; one narrower than its
/// longest option opens a list wide enough for it, from its left edge.
#[gpui_kit::test]
async fn a_long_list_scrolls_and_a_wide_one_grows_past_its_select(cx: &mut TestAppContext) {
    struct Long {
        many: Rc<[SelectOption<usize>]>,
    }
    impl Render for Long {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .p_4()
                .child(Select::new("long", self.many.clone()).w(rems(5.)))
        }
    }
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let many: Rc<[SelectOption<usize>]> = (0..40)
        .map(|n| SelectOption::new(n, format!("Option number {n}, longer than its select")))
        .collect();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(640.), px(560.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| Long { many }),
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    let face: ElementId = (ElementId::from("long"), "select-face").into();
    cx.update_window(window, |_, window, cx| window.click(face, cx))
        .expect("window is open");
    settle(window, cx);
    let (select, list) = (
        bounds_of("long".into(), window, cx),
        bounds_of((ElementId::from("long"), "select-list").into(), window, cx),
    );
    assert!(
        (list.left() - select.left()).abs() < px(0.5),
        "from its left edge"
    );
    // The options' words are some twice as wide as the select.
    assert!(
        list.size.width > select.size.width * 2.,
        "the list {list:?} is wide enough for its rows, past the select {select:?}"
    );
    assert!(scroll_bar_shown(window, cx), "forty options do not all fit");
}

/// A box's list of many suggestions shows a scroll bar, though it is no
/// wider than the box.
#[gpui_kit::test]
async fn a_boxs_long_list_scrolls(cx: &mut TestAppContext) {
    struct Sizes {
        size: SharedString,
        sizes: Rc<[SharedString]>,
    }
    impl Render for Sizes {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().p_4().child(
                ComboBox::new("sizes", self.size.clone())
                    .suggestions(self.sizes.clone())
                    .w(rems(5.)),
            )
        }
    }
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let sizes: Rc<[SharedString]> = (6..40).map(|n| SharedString::from(n.to_string())).collect();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(640.), px(560.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| {
                    cx.new(|_| Sizes {
                        size: "12".into(),
                        sizes,
                    })
                },
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    let toggle: ElementId = (ElementId::from("sizes"), "combobox-toggle").into();
    cx.update_window(window, |_, window, cx| window.click(toggle, cx))
        .expect("window is open");
    settle(window, cx);
    assert!(
        scroll_bar_shown(window, cx),
        "34 suggestions do not all fit"
    );
}

#[gpui_kit::test]
async fn a_searchable_select_types_into_its_search(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx).await;
    focus("font", window, cx);
    // Typed while closed, the letter opens the list and goes into the search.
    type_text("c", window, cx);
    cx.update_window(window, |_, window, _| {
        let search = window.find_by_label("搜索");
        assert_eq!(search.value(), Some("c"));
        assert_eq!(search.focused(), Some(true));
    })
    .expect("window is open");
    assert_eq!(options(window, cx), [("Calibri".to_string(), true)]);
    type_text("x", window, cx);
    assert!(options(window, cx).is_empty(), "nothing holds cx");
    press("backspace backspace", window, cx);
    assert_eq!(options(window, cx).len(), 4);
    type_text("黑", window, cx);
    press("enter", window, cx);
    cx.update(|cx| assert_eq!(harness.read(cx).font, Some("hei")));
    assert!(!list_open(window, cx));
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("font").value(), Some("黑体"));
    })
    .expect("window is open");
}

#[::core::prelude::v1::test]
fn a_search_finds_a_label_or_a_search_alias_case_aside() {
    let aliases = [SharedString::from("SimSun"), SharedString::from("Song")];
    assert!(found("宋体", &aliases, ""));
    assert!(found("宋体", &aliases, "宋"));
    assert!(found("宋体", &aliases, "simsun"));
    assert!(found("宋体", &aliases, "SUN"), "anywhere in an alias");
    assert!(found("宋体", &aliases, "ong"));
    assert!(!found("宋体", &aliases, "hei"));
    assert!(!found("宋体", &[], "simsun"));
}

#[gpui_kit::test]
async fn a_search_alias_finds_its_option_but_is_neither_shown_nor_read(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus("font", window, cx);
    type_text("simsun", window, cx);
    // Found by its English name, the option is still shown and read as 宋体.
    assert_eq!(options(window, cx), [("宋体".to_string(), true)]);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find_by_label("SimSun").is_none());
        assert!(window.try_find_by_label("Song").is_none());
    })
    .expect("window is open");
    press("enter", window, cx);
    cx.update(|cx| assert_eq!(harness.read(cx).font, Some("song")));
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("font").value(), Some("宋体"));
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn a_search_lists_every_option_a_label_or_alias_holds_it_in(cx: &mut TestAppContext) {
    let (window, _) = open(cx).await;
    focus("font", window, cx);
    // "sim" is in SimSun and SimHei; nothing else holds it.
    type_text("sim", window, cx);
    assert_eq!(
        options(window, cx),
        [("宋体".to_string(), true), ("黑体".to_string(), false)]
    );
    // "s" is in no label, but in both aliases still.
    press("backspace backspace", window, cx);
    assert_eq!(
        options(window, cx),
        [("宋体".to_string(), true), ("黑体".to_string(), false)]
    );
    // "si" again, then "c" (in Calibri): neither alias holds "sic".
    type_text("ic", window, cx);
    assert!(options(window, cx).is_empty());
    press("backspace backspace backspace", window, cx);
    assert_eq!(options(window, cx).len(), 4);
}

#[gpui_kit::test]
async fn a_typed_name_in_a_select_that_is_not_searchable_goes_by_labels_alone(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    // The fruit select has no search; "si" names no fruit by its label.
    focus("fruit", window, cx);
    type_text("si", window, cx);
    assert!(picked(&harness, cx).is_empty());
}

#[gpui_kit::test]
async fn the_arrows_move_from_the_search_field_too(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus("font", window, cx);
    press("down", window, cx);
    assert_eq!(highlighted(window, cx).as_deref(), Some("宋体"));
    press("down down", window, cx);
    assert_eq!(highlighted(window, cx).as_deref(), Some("Arial"));
    press("up enter", window, cx);
    cx.update(|cx| assert_eq!(harness.read(cx).font, Some("hei")));
}

// ----- The combo box --------------------------------------------------------

fn size_field(window: AnyWindowHandle, cx: &mut TestAppContext) -> ElementSnapshot {
    cx.update_window(window, |_, window, _| window.find_by_label("字号"))
        .expect("window is open")
}

fn committed(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<String> {
    cx.update(|cx| harness.read(cx).committed.clone())
}

/// Puts the focus in the font size box.
fn focus_size(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..12 {
        if size_field(window, cx).focused() == Some(true) {
            return;
        }
        cx.update_window(window, |_, window, cx| {
            window.focus_next(cx);
            window.render_frame(cx);
        })
        .expect("window is open");
        settle(window, cx);
    }
    panic!("Tab never reached the font size box");
}

/// Selects all of the field's text, so that typing replaces it.
fn select_all(window: AnyWindowHandle, cx: &mut TestAppContext) {
    let keys = if cfg!(target_os = "macos") {
        "cmd-a"
    } else {
        "ctrl-a"
    };
    press(keys, window, cx);
}

#[gpui_kit::test]
async fn a_combo_box_is_its_field_named_and_valued_by_its_text(cx: &mut TestAppContext) {
    let (window, _) = open(cx).await;
    let field = size_field(window, cx);
    assert_eq!(field.role(), Some(Role::EditableComboBox));
    assert_eq!(field.value(), Some("12"));
    assert_eq!(field.expanded(), Some(false));
}

#[gpui_kit::test]
async fn enter_commits_the_typed_text(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus_size(window, cx);
    select_all(window, cx);
    type_text("16", window, cx);
    press("enter", window, cx);
    assert_eq!(committed(&harness, cx), ["16"]);
    cx.update(|cx| assert_eq!(harness.read(cx).size.as_ref(), "16"));
    assert_eq!(size_field(window, cx).value(), Some("16"));
}

#[gpui_kit::test]
async fn a_refused_commit_keeps_the_text_and_says_why(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus_size(window, cx);
    select_all(window, cx);
    type_text("abc", window, cx);
    press("enter", window, cx);
    assert_eq!(committed(&harness, cx), ["abc"]);
    cx.update(|cx| assert_eq!(harness.read(cx).size.as_ref(), "12"));
    let field = size_field(window, cx);
    assert_eq!(field.value(), Some("abc"), "the text stays");
    assert_eq!(field.focused(), Some(true), "and so does the focus");
    cx.update_window(window, |_, window, _| {
        let alert = window.find_all_by_role(Role::Alert);
        assert_eq!(alert.len(), 1);
        assert_eq!(alert[0].label(), Some("请输入 1 到 409 之间的数字"));
    })
    .expect("window is open");
    // Typing on takes the message away.
    type_text("1", window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.find_all_by_role(Role::Alert).is_empty());
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn up_and_down_step_a_number_to_the_next_suggestion(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus_size(window, cx);
    press("up", window, cx);
    press("up", window, cx);
    press("down", window, cx);
    assert_eq!(committed(&harness, cx), ["14", "72", "14"]);
    assert_eq!(size_field(window, cx).value(), Some("14"));
}

#[gpui_kit::test]
async fn typing_opens_the_suggestions_that_start_with_it(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus_size(window, cx);
    select_all(window, cx);
    type_text("1", window, cx);
    assert_eq!(
        options(window, cx),
        [
            ("10".to_string(), true),
            ("10.5".to_string(), false),
            ("12".to_string(), false),
            ("14".to_string(), false),
        ]
    );
    assert_eq!(size_field(window, cx).expanded(), Some(true));
    press("down down", window, cx);
    assert_eq!(highlighted(window, cx).as_deref(), Some("12"));
    press("enter", window, cx);
    assert_eq!(committed(&harness, cx), ["12"]);
    assert!(options(window, cx).is_empty(), "the list closed");
}

#[gpui_kit::test]
async fn escape_closes_the_list_then_puts_the_value_back(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus_size(window, cx);
    select_all(window, cx);
    type_text("1", window, cx);
    press("escape", window, cx);
    assert!(options(window, cx).is_empty());
    assert_eq!(size_field(window, cx).value(), Some("1"));
    press("escape", window, cx);
    assert_eq!(size_field(window, cx).value(), Some("12"));
    cx.update(|cx| assert_eq!(harness.read(cx).cancelled, 1));
    assert!(committed(&harness, cx).is_empty());
}

#[gpui_kit::test]
async fn leaving_the_field_commits_it(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus_size(window, cx);
    select_all(window, cx);
    type_text("20", window, cx);
    cx.update_window(window, |_, window, cx| {
        window.focus_next(cx);
        window.render_frame(cx);
    })
    .expect("window is open");
    settle(window, cx);
    assert_eq!(committed(&harness, cx), ["20"]);
    cx.update(|cx| assert_eq!(harness.read(cx).size.as_ref(), "20"));
}

#[gpui_kit::test]
async fn the_field_follows_the_owner_while_it_is_not_being_changed(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.size = "10.5".into();
            cx.notify();
        })
    });
    settle(window, cx);
    assert_eq!(size_field(window, cx).value(), Some("10.5"));
    assert!(committed(&harness, cx).is_empty());
}

#[gpui_kit::test]
async fn the_arrow_drops_every_suggestion_and_takes_them_away(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, _) = open(cx).await;
    let toggle: ElementId = (ElementId::from("size"), "combobox-toggle").into();
    cx.update_window(window, |_, window, _| {
        let arrow = window.find(toggle.clone());
        assert_eq!(arrow.label(), Some("显示建议"));
        assert_eq!(arrow.expanded(), Some(false));
    })
    .expect("window is open");
    cx.update_window(window, |_, window, cx| window.click(toggle.clone(), cx))
        .expect("window is open");
    settle(window, cx);
    assert_eq!(options(window, cx).len(), 7, "all of them");
    assert_eq!(
        highlighted(window, cx).as_deref(),
        Some("12"),
        "on the value"
    );
    assert_eq!(size_field(window, cx).focused(), Some(true));
    cx.update_window(window, |_, window, _| {
        let lists = window.find_all_by_role(Role::ListBox);
        assert_eq!(lists[0].label(), Some("建议"));
    })
    .expect("window is open");
    cx.update_window(window, |_, window, cx| window.click(toggle, cx))
        .expect("window is open");
    settle(window, cx);
    assert!(options(window, cx).is_empty());
}

#[gpui_kit::test]
async fn a_number_is_selected_as_its_field_takes_the_focus(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus_size(window, cx);
    // No select-all: the whole of "12" is replaced by what is typed.
    type_text("9", window, cx);
    press("enter", window, cx);
    assert_eq!(committed(&harness, cx), ["9"]);
}

fn face_field(window: AnyWindowHandle, cx: &mut TestAppContext) -> ElementSnapshot {
    cx.update_window(window, |_, window, _| window.find_by_label("字体名"))
        .expect("window is open")
}

#[gpui_kit::test]
async fn a_combo_boxs_search_alias_finds_its_suggestion_and_commits_its_text(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    for _ in 0..16 {
        if face_field(window, cx).focused() == Some(true) {
            break;
        }
        cx.update_window(window, |_, window, cx| {
            window.focus_next(cx);
            window.render_frame(cx);
        })
        .expect("window is open");
        settle(window, cx);
    }
    assert_eq!(face_field(window, cx).focused(), Some(true));
    select_all(window, cx);
    // Prefix: SimHei starts with "simh"; the suggestion is shown as 黑体.
    type_text("simh", window, cx);
    assert_eq!(options(window, cx), [("黑体".to_string(), true)]);
    cx.update_window(window, |_, window, _| {
        assert!(window.try_find_by_label("SimHei").is_none());
    })
    .expect("window is open");
    press("enter", window, cx);
    assert_eq!(committed(&harness, cx), ["黑体"]);
    assert_eq!(face_field(window, cx).value(), Some("黑体"));
}

/// A select of `count` options and a box of as many suggestions, at the
/// top of a window or at its foot.
struct Placed {
    low: bool,
    options: Rc<[SelectOption<usize>]>,
    suggestions: Rc<[SharedString]>,
}

impl Render for Placed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .when(self.low, |this| this.justify_end())
            .child(Select::new("placed", self.options.clone()).w(rems(12.)))
            .child(
                ComboBox::new("placed-box", "1")
                    .suggestions(self.suggestions.clone())
                    .w(rems(8.)),
            )
    }
}

/// A window `height` tall with a [`Placed`] in it, its list or box `low` in
/// it or not.
async fn open_placed(
    low: bool,
    count: usize,
    height: f32,
    cx: &mut TestAppContext,
) -> AnyWindowHandle {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let options: Rc<[SelectOption<usize>]> = (0..count)
        .map(|n| SelectOption::new(n, format!("Option {n}")))
        .collect();
    let suggestions: Rc<[SharedString]> = (0..count)
        .map(|n| SharedString::from(n.to_string()))
        .collect();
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
                move |_, cx| {
                    cx.new(|_| Placed {
                        low,
                        options,
                        suggestions,
                    })
                },
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    window
}

/// Where the select and its open list were drawn.
fn select_and_list(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> (Bounds<gpui_kit::Pixels>, Bounds<gpui_kit::Pixels>) {
    let face: ElementId = (ElementId::from("placed"), "select-face").into();
    cx.update_window(window, |_, window, cx| window.click(face, cx))
        .expect("window is open");
    settle(window, cx);
    (
        bounds_of("placed".into(), window, cx),
        bounds_of(
            (ElementId::from("placed"), "select-list").into(),
            window,
            cx,
        ),
    )
}

/// Where the box and its open list were drawn.
fn box_and_list(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> (Bounds<gpui_kit::Pixels>, Bounds<gpui_kit::Pixels>) {
    let toggle: ElementId = (ElementId::from("placed-box"), "combobox-toggle").into();
    cx.update_window(window, |_, window, cx| window.click(toggle, cx))
        .expect("window is open");
    settle(window, cx);
    (
        bounds_of(
            (ElementId::from("placed-box"), "combobox-root").into(),
            window,
            cx,
        ),
        bounds_of(
            (ElementId::from("placed-box"), "combobox-list").into(),
            window,
            cx,
        ),
    )
}

/// Whether `list` stands wholly over `owner`, `gap` short of it, as far as
/// it stands under it when it drops below.
fn over(list: Bounds<gpui_kit::Pixels>, owner: Bounds<gpui_kit::Pixels>) -> bool {
    let gap = owner.top() - list.bottom();
    list.top() >= px(0.) && gap >= px(3.5) && gap <= px(4.5)
}

fn under(list: Bounds<gpui_kit::Pixels>, owner: Bounds<gpui_kit::Pixels>) -> bool {
    let gap = list.top() - owner.bottom();
    gap >= px(3.5) && gap <= px(4.5)
}

/// Near the foot of a short window, a list with no room under its select
/// opens over it, its foot the same gap above the select as its top stands
/// under it with room below.
#[gpui_kit::test]
async fn a_list_with_no_room_below_opens_over_its_select(cx: &mut TestAppContext) {
    let window = open_placed(true, 6, 320., cx).await;
    let (select, list) = select_and_list(window, cx);
    assert!(over(list, select), "the list {list:?} is over {select:?}");
    assert!(!scroll_bar_shown(window, cx), "six options all fit");
    press("escape", window, cx);
    let (field, list) = box_and_list(window, cx);
    assert!(
        over(list, field),
        "the box's list {list:?} is over {field:?}"
    );
}

/// With room under it, a list still opens there.
#[gpui_kit::test]
async fn a_list_with_room_below_opens_under_its_select(cx: &mut TestAppContext) {
    let window = open_placed(false, 6, 320., cx).await;
    let (select, list) = select_and_list(window, cx);
    assert!(under(list, select), "the list {list:?} is under {select:?}");
}

/// A list too tall for either side opens where there is more room, cut
/// short to fit there and scrolling, and covers neither the select nor the
/// box it drops from.
#[gpui_kit::test]
async fn a_list_too_tall_for_either_side_is_cut_short_and_covers_nothing(cx: &mut TestAppContext) {
    let window = open_placed(true, 40, 300., cx).await;
    let (select, list) = select_and_list(window, cx);
    assert!(over(list, select), "the list {list:?} is over {select:?}");
    assert!(
        list.top() >= px(7.5),
        "and kept off the window's top edge: {list:?}"
    );
    assert!(scroll_bar_shown(window, cx), "cut short, it scrolls");
    press("escape", window, cx);
    let (field, list) = box_and_list(window, cx);
    assert!(
        over(list, field),
        "the box's list {list:?} is over {field:?}"
    );
    assert!(list.top() >= px(7.5), "{list:?}");
}

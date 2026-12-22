// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The colour picker, swatches and menu, driven from the keys and the
//! pointer, and what a screen reader hears of them.

use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, AppContext, Bounds, Context, ElementId, Entity, IntoElement, ParentElement,
    Render, Role, SharedString, Styled, Subscription, TestAppContext, Window, WindowBounds,
    WindowOptions, div, px, size,
};
use neo_look::{Hex, Look, Mode, Motion, standard_colours, theme_colours};

use super::{
    AlphaPicked, ColourMenu, ColourPick, ColourPicked, ColourPicker, ColourSource, ColourSwatches,
    theme_shades,
};

/// A picker with its opacity, a grid of twelve swatches in rows of five and
/// a colour menu, kept here as an owner keeps them.
struct Harness {
    picker: Entity<ColourPicker>,
    picked: Vec<Hex>,
    alphas: Vec<f32>,
    swatch: Option<Hex>,
    menu_picks: Vec<ColourPick>,
    menu_selected: Option<Hex>,
    menu_selected_from: Option<ColourSource>,
    menu_alpha: bool,
    recent: Vec<Hex>,
    _subscriptions: Vec<Subscription>,
}

/// The twelve colours of the grid.
fn twelve() -> Vec<Hex> {
    (0..12u8).map(|n| Hex::new(n * 20, 0x40, 0x80)).collect()
}

impl Harness {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let picker =
            cx.new(|cx| ColourPicker::new(Hex::new(0x33, 0x66, 0xcc), window, cx).with_alpha(0.5));
        let subscriptions = vec![
            cx.subscribe(
                &picker,
                |this, _, ColourPicked(colour): &ColourPicked, cx| {
                    this.picked.push(*colour);
                    cx.notify();
                },
            ),
            cx.subscribe(&picker, |this, _, AlphaPicked(alpha): &AlphaPicked, cx| {
                this.alphas.push(*alpha);
                cx.notify();
            }),
        ];
        Self {
            picker,
            picked: Vec::new(),
            alphas: Vec::new(),
            swatch: Some(twelve()[7]),
            menu_picks: Vec::new(),
            menu_selected: Some(standard_colours()[1]),
            menu_selected_from: None,
            menu_alpha: false,
            recent: Vec::new(),
            _subscriptions: subscriptions,
        }
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (on_menu, on_swatch) = (cx.weak_entity(), cx.weak_entity());
        div()
            .size_full()
            .p_4()
            .flex()
            .gap_4()
            .child(div().w(px(300.)).child(self.picker.clone()))
            .child(
                ColourSwatches::new("grid", twelve(), 5)
                    .selected(self.swatch)
                    .on_pick(move |colour, _, cx| {
                        on_swatch
                            .update(cx, |this, cx| {
                                this.swatch = Some(colour);
                                cx.notify();
                            })
                            .ok();
                    }),
            )
            .child(
                ColourMenu::new("menu")
                    .automatic("自动")
                    .theme(theme_shades(&theme_colours()))
                    .standard(standard_colours())
                    .recent(self.recent.clone())
                    .none("无填充")
                    .more("其他颜色…")
                    .selected(self.menu_selected)
                    .selected_from(self.menu_selected_from)
                    .alpha(self.menu_alpha)
                    .on_pick(move |pick, _, cx| {
                        on_menu
                            .update(cx, |this, cx| {
                                this.menu_picks.push(*pick);
                                this.menu_selected = pick.colour;
                                if let Some(colour) = pick.colour {
                                    ColourMenu::remember(&mut this.recent, colour);
                                }
                                cx.notify();
                            })
                            .ok();
                    }),
            )
    }
}

async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let made = std::rc::Rc::new(std::cell::RefCell::new(None));
    let keep = made.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(1000.), px(760.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    let harness = cx.new(|cx| Harness::new(window, cx));
                    *keep.borrow_mut() = Some(harness.clone());
                    harness
                },
            )
        })
        .await
        .expect("open test window");
    let harness = made
        .borrow_mut()
        .take()
        .expect("the harness is made with the window");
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

fn click(id: impl Into<ElementId>, window: AnyWindowHandle, cx: &mut TestAppContext) {
    let id = id.into();
    cx.update_window(window, |_, window, cx| window.click(id, cx))
        .expect("window is open");
    settle(window, cx);
}

/// Moves the focus as Tab does until `there` says it has arrived.
fn tab_to(window: AnyWindowHandle, cx: &mut TestAppContext, there: impl Fn(&Window) -> bool) {
    for _ in 0..40 {
        let arrived = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                if there(window) {
                    return true;
                }
                window.focus_next(cx);
                false
            })
            .expect("window is open");
        if arrived {
            return;
        }
    }
    panic!("Tab never got there");
}

fn is_focused(window: &Window, id: impl Into<ElementId>) -> bool {
    window.try_find(id).and_then(|found| found.focused()) == Some(true)
}

fn focused(id: impl Into<ElementId>, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
    let id = id.into();
    cx.update_window(window, |_, window, _| is_focused(window, id))
        .expect("window is open")
}

fn swatch(grid: &'static str, place: usize) -> ElementId {
    (
        ElementId::from(grid),
        SharedString::from(format!("swatch-{place}")),
    )
        .into()
}

fn menu_part(name: &'static str) -> ElementId {
    (ElementId::from("menu"), name).into()
}

fn menu_swatch(part: &'static str, place: usize) -> ElementId {
    (
        menu_part(part),
        SharedString::from(format!("swatch-{place}")),
    )
        .into()
}

/// The colours and opacities the menu has told of, in order.
fn menu_colours(
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
) -> Vec<(Option<Hex>, Option<f32>)> {
    cx.update(|cx| {
        let picks = &harness.read(cx).menu_picks;
        picks.iter().map(|pick| (pick.colour, pick.alpha)).collect()
    })
}

/// Where the picks the menu has told of came from, in order.
fn menu_sources(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<ColourSource> {
    cx.update(|cx| {
        let picks = &harness.read(cx).menu_picks;
        picks.iter().map(|pick| pick.from).collect()
    })
}

/// Whether the swatches and rows of the menu say they are what there is:
/// the theme's swatch at `theme`, the standard one at `standard`, then
/// "Automatic" and "No color".
fn menu_marks(
    theme: usize,
    standard: usize,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> [Option<bool>; 4] {
    cx.update_window(window, |_, window, _| {
        [
            window.find(menu_swatch("theme", theme)).selected(),
            window.find(menu_swatch("standard", standard)).selected(),
            window.find(menu_part("automatic")).checked(),
            window.find(menu_part("none")).checked(),
        ]
    })
    .expect("window is open")
}

#[gpui_kit::test]
async fn the_picker_names_its_plane_strips_and_fields(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, _) = open(cx).await;
    cx.update_window(window, |_, window, _| {
        let plane = window.find("colour-plane");
        assert_eq!(plane.role(), Some(Role::Slider));
        assert_eq!(plane.label(), Some("饱和度和亮度"));
        // 3366CC: saturation 75%, brightness 80%.
        assert_eq!(plane.value(), Some("饱和度 75%，亮度 80%"));
        let hue = window.find("colour-hue");
        assert_eq!(hue.role(), Some(Role::Slider));
        assert_eq!(hue.label(), Some("色相"));
        assert_eq!(hue.value(), Some("220°"));
        let alpha = window.find("colour-alpha");
        assert_eq!(alpha.role(), Some(Role::Slider));
        assert_eq!(alpha.label(), Some("不透明度"));
        assert_eq!(alpha.value(), Some("50%"));
        assert_eq!(alpha.numeric_value(), Some(50.));
        // With its opacity the colour is written with eight digits.
        assert_eq!(
            window.find_by_label("颜色值（十六进制）").value(),
            Some("3366CC80")
        );
        assert_eq!(window.find_by_label("不透明度（%）").value(), Some("50"));
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn the_plane_and_the_strips_move_from_the_keys_and_say_so(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    tab_to(window, cx, |window| is_focused(window, "colour-plane"));
    press("right shift-up", window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(
            window.find("colour-plane").value(),
            Some("Saturation 76%, brightness 90%")
        );
    })
    .expect("window is open");
    let picked = cx.update(|cx| harness.read(cx).picked.clone());
    assert_eq!(picked.len(), 2, "each move told: {picked:?}");

    press("tab end", window, cx);
    assert!(focused("colour-hue", window, cx));
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("colour-hue").value(), Some("360°"));
    })
    .expect("window is open");
    press("home pageup left", window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("colour-hue").value(), Some("9°"));
    })
    .expect("window is open");

    press("tab left pagedown", window, cx);
    assert!(focused("colour-alpha", window, cx));
    cx.update(|cx| {
        let harness = harness.read(cx);
        assert_eq!(harness.alphas, [0.49, 0.39]);
        assert_eq!(harness.picker.read(cx).alpha(), Some(0.39));
    });
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find("colour-alpha").value(), Some("39%"));
        assert_eq!(window.find_by_label("Opacity (%)").value(), Some("39"));
    })
    .expect("window is open");
    press("end", window, cx);
    cx.update_window(window, |_, window, _| {
        let written = window.find_by_label("Color (hex)");
        assert_eq!(
            written.value().map(str::len),
            Some(6),
            "wholly opaque: six digits"
        );
    })
    .expect("window is open");
}

/// A thumb with the keyboard's focus is its white rim and one line just
/// round it: the line takes the dark hair's place instead of standing off
/// the thumb as a third ring.
#[gpui_kit::test]
async fn a_focused_thumb_is_its_white_rim_and_one_line(cx: &mut TestAppContext) {
    let (window, _) = open(cx).await;
    let drawn = |selector: &'static str, cx: &mut TestAppContext| {
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds(selector)
    };
    for hair in [
        "colour-knob-hair-plane",
        "colour-knob-hair-hue",
        "colour-knob-hair-alpha",
    ] {
        assert!(drawn(hair, cx).is_some(), "{hair} round its thumb");
    }
    assert_eq!(drawn("neo-focus-ring", cx), None);
    tab_to(window, cx, |window| is_focused(window, "colour-hue"));
    press("right left", window, cx);
    let (strip, rem) = cx
        .update_window(window, |_, window, _| {
            (window.find("colour-hue").bounds(), window.rem_size())
        })
        .expect("window is open");
    let ring = drawn("neo-focus-ring", cx).expect("the hue's thumb wears the ring");
    // The thumb is a rem across, on the strip's middle; the line is just
    // outside it, as thick as a field's focused edge, in the hair's place.
    let side = rem + neo_look::FOCUS_EDGE * 2.;
    let near = |a: gpui_kit::Pixels, b: gpui_kit::Pixels| (a - b).abs() < px(0.5);
    assert!(
        near(ring.size.width, side)
            && near(ring.size.height, side)
            && near(ring.center().y, strip.center().y),
        "the ring {ring:?} hugs the thumb on {strip:?}"
    );
    assert_eq!(drawn("colour-knob-hair-hue", cx), None, "no hair inside it");
    assert!(drawn("colour-knob-hair-plane", cx).is_some());
}

#[gpui_kit::test]
async fn eight_digits_typed_set_the_colour_and_how_opaque(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    tab_to(window, cx, |window| {
        window.find_by_label("Color (hex)").focused() == Some(true)
    });
    press("ctrl-a", window, cx);
    cx.update_window(window, |_, window, cx| window.input("#ff000040", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update(|cx| {
        let harness = harness.read(cx);
        assert_eq!(harness.picked.last(), Some(&Hex::new(0xff, 0, 0)));
        assert_eq!(harness.alphas, [64. / 255.]);
    });
    cx.update_window(window, |_, window, _| {
        assert_eq!(
            window.find_by_label("Color (hex)").value(),
            Some("FF000040")
        );
        assert_eq!(window.find_by_label("Opacity (%)").value(), Some("25"));
        assert_eq!(window.find("colour-alpha").value(), Some("25%"));
    })
    .expect("window is open");

    // The opacity typed in per cent writes the colour's last two digits.
    press("tab ctrl-a", window, cx);
    cx.update_window(window, |_, window, cx| window.input("100", cx))
        .expect("window is open");
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find_by_label("Color (hex)").value(), Some("FF0000"));
    })
    .expect("window is open");
    assert_eq!(
        cx.update(|cx| harness.read(cx).alphas.clone()),
        [64. / 255., 1.]
    );
}

#[gpui_kit::test]
async fn the_swatches_are_one_stop_moved_in_two_directions(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    cx.update_window(window, |_, window, _| {
        let grid = window.find("grid");
        assert_eq!(grid.role(), Some(Role::RadioGroup));
        assert_eq!(grid.label(), Some("Colors"));
        let seventh = window.find(swatch("grid", 7));
        assert_eq!(seventh.role(), Some(Role::RadioButton));
        assert_eq!(seventh.selected(), Some(true));
        let said = twelve()[7].text().to_uppercase();
        assert_eq!(seventh.label(), Some(said.as_str()));
    })
    .expect("window is open");
    // Tab enters on the colour chosen.
    tab_to(window, cx, |window| is_focused(window, swatch("grid", 7)));
    press("up", window, cx);
    assert!(focused(swatch("grid", 2), window, cx));
    press("up", window, cx);
    assert!(focused(swatch("grid", 2), window, cx), "the top row stops");
    press("down down", window, cx);
    assert!(
        focused(swatch("grid", 11), window, cx),
        "to the short row's last"
    );
    press("right", window, cx);
    assert!(focused(swatch("grid", 11), window, cx), "the last stops");
    press("home", window, cx);
    assert!(focused(swatch("grid", 0), window, cx));
    press("right right", window, cx);
    assert_eq!(
        cx.update(|cx| harness.read(cx).swatch),
        Some(twelve()[7]),
        "moving picks nothing"
    );
    press("enter", window, cx);
    assert_eq!(cx.update(|cx| harness.read(cx).swatch), Some(twelve()[2]));
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find(swatch("grid", 2)).selected(), Some(true));
        assert_eq!(window.find(swatch("grid", 7)).selected(), Some(false));
    })
    .expect("window is open");
}

#[gpui_kit::test]
async fn the_menu_picks_a_swatch_or_none_and_keeps_the_latest(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx).await;
    cx.update_window(window, |_, window, _| {
        let menu = window.find("menu");
        assert_eq!(menu.role(), Some(Role::Group));
        assert_eq!(menu.label(), Some("颜色"));
        let standard = window.find(menu_part("standard"));
        assert_eq!(standard.role(), Some(Role::RadioGroup));
        assert_eq!(standard.label(), Some("标准色"));
        let red = window.find(menu_swatch("standard", 1));
        assert_eq!(red.label(), Some("红色"));
        assert_eq!(red.selected(), Some(true));
        assert_eq!(
            window.find(menu_swatch("standard", 0)).label(),
            Some("深红")
        );
        assert_eq!(window.find(menu_part("theme")).label(), Some("主题颜色"));
        assert!(
            window.try_find(menu_part("recent")).is_none(),
            "none used yet"
        );
        assert_eq!(window.find(menu_part("automatic")).label(), Some("自动"));
        assert_eq!(window.find(menu_part("more")).expanded(), Some(false));
    })
    .expect("window is open");

    click(menu_swatch("standard", 7), window, cx);
    click(menu_swatch("theme", 14), window, cx);
    click(menu_part("automatic"), window, cx);
    let blue = standard_colours()[7];
    let shade = theme_shades(&theme_colours())[1][4];
    assert_eq!(
        menu_colours(&harness, cx),
        [(Some(blue), None), (Some(shade), None), (None, None)]
    );
    cx.update_window(window, |_, window, _| {
        // The latest first.
        let recent: Vec<Option<String>> = (0..2)
            .map(|place| {
                window
                    .find(menu_swatch("recent", place))
                    .label()
                    .map(str::to_owned)
            })
            .collect();
        assert_eq!(
            recent,
            [Some(shade.text().to_uppercase()), Some("蓝色".to_owned())]
        );
        assert_eq!(
            window.find(menu_part("recent")).label(),
            Some("最近使用的颜色")
        );
        // Automatic is what there is now; no swatch is.
        assert_eq!(
            window.find(menu_swatch("standard", 7)).selected(),
            Some(false)
        );
    })
    .expect("window is open");

    // With an opacity, a swatch is wholly opaque; none has none.
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.menu_alpha = true;
            this.menu_picks.clear();
            cx.notify();
        })
    });
    settle(window, cx);
    click(menu_swatch("standard", 3), window, cx);
    click(menu_part("none"), window, cx);
    assert_eq!(
        menu_colours(&harness, cx),
        [(Some(standard_colours()[3]), Some(1.)), (None, None)]
    );
}

#[gpui_kit::test]
async fn the_menu_arrows_go_on_from_part_to_part_in_the_column(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(cx).await;
    // Tab enters the standard row on the colour there is, red.
    tab_to(window, cx, |window| {
        is_focused(window, menu_swatch("standard", 1))
    });
    press("up", window, cx);
    assert!(
        focused(menu_swatch("theme", 51), window, cx),
        "up to the theme's last row, the same column"
    );
    press("up up up up up", window, cx);
    assert!(focused(menu_swatch("theme", 1), window, cx));
    press("up", window, cx);
    assert!(focused(menu_part("automatic"), window, cx));
    press("up", window, cx);
    assert!(focused(menu_part("automatic"), window, cx), "the top stops");
    press("down down", window, cx);
    assert!(focused(menu_swatch("theme", 10), window, cx));
    // From the standard row down: no recent ones yet, so "No Fill".
    press("down down down down down", window, cx);
    assert!(focused(menu_swatch("standard", 0), window, cx));
    press("down", window, cx);
    assert!(focused(menu_part("none"), window, cx));
    press("down", window, cx);
    assert!(focused(menu_part("more"), window, cx));
}

#[gpui_kit::test]
async fn more_colours_opens_a_picker_whose_ok_picks(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.menu_alpha = true;
            cx.notify();
        })
    });
    settle(window, cx);
    click(menu_part("more"), window, cx);
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find(menu_part("more")).expanded(), Some(true));
        // A second picker, with its opacity: a plane and two strips more.
        assert_eq!(window.find_all_by_role(Role::Slider).len(), 6);
    })
    .expect("window is open");
    click(menu_part("more-cancel"), window, cx);
    assert!(
        cx.update(|cx| harness.read(cx).menu_picks.is_empty()),
        "Cancel picks nothing"
    );
    cx.update_window(window, |_, window, _| {
        assert_eq!(window.find(menu_part("more")).expanded(), Some(false));
    })
    .expect("window is open");

    // It opens on the colour there is, and OK picks it.
    click(menu_part("more"), window, cx);
    click(menu_part("more-apply"), window, cx);
    assert_eq!(
        menu_colours(&harness, cx),
        [(Some(standard_colours()[1]), Some(1.))]
    );
}

/// Office's standard orange and its default theme's Accent 4.
const ORANGE: Hex = Hex::new(0xff, 0xc0, 0x00);

/// The standard orange and the theme's Accent 4 are both FFC000: a pick
/// says which it was, from the pointer and from the keys alike.
#[gpui_kit::test]
async fn the_same_colour_from_the_theme_and_the_standard_row_says_which(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    assert_eq!(standard_colours()[2], ORANGE);
    assert_eq!(theme_colours()[7], ORANGE);
    let accent_4 = ColourSource::Theme { column: 7, row: 0 };

    click(menu_swatch("standard", 2), window, cx);
    click(menu_swatch("theme", 7), window, cx);
    assert_eq!(menu_colours(&harness, cx), [(Some(ORANGE), None); 2]);
    assert_eq!(
        menu_sources(&harness, cx),
        [ColourSource::Standard(2), accent_4]
    );

    // The keys: Tab enters the standard row on the colour there is.
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.menu_picks.clear();
            this.menu_selected = Some(standard_colours()[1]);
            cx.notify();
        })
    });
    settle(window, cx);
    tab_to(window, cx, |window| {
        is_focused(window, menu_swatch("standard", 1))
    });
    press("right enter", window, cx);
    assert!(focused(menu_swatch("standard", 2), window, cx));
    // Up to the theme's first row, then along it to Accent 4.
    press(
        "up up up up up up right right right right right space",
        window,
        cx,
    );
    assert!(focused(menu_swatch("theme", 7), window, cx));
    // And a shade under it: 80% lighter, row 1.
    press("down enter", window, cx);
    assert_eq!(
        menu_sources(&harness, cx),
        [
            ColourSource::Standard(2),
            accent_4,
            ColourSource::Theme { column: 7, row: 1 },
        ]
    );
    let lighter = theme_shades(&theme_colours())[1][7];
    assert_eq!(
        menu_colours(&harness, cx),
        [
            (Some(ORANGE), None),
            (Some(ORANGE), None),
            (Some(lighter), None)
        ]
    );
}

#[gpui_kit::test]
async fn automatic_no_colour_recent_and_more_say_so(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    click(menu_part("automatic"), window, cx);
    click(menu_part("none"), window, cx);
    assert_eq!(menu_colours(&harness, cx), [(None, None); 2]);
    assert_eq!(
        menu_sources(&harness, cx),
        [ColourSource::Automatic, ColourSource::NoColour]
    );

    // Two used lately: blue, then the latest, dark red.
    click(menu_swatch("standard", 7), window, cx);
    click(menu_swatch("standard", 0), window, cx);
    cx.update(|cx| harness.update(cx, |this, _| this.menu_picks.clear()));
    click(menu_swatch("recent", 1), window, cx);
    tab_to(window, cx, |window| {
        is_focused(window, menu_swatch("recent", 0))
    });
    press("right", window, cx);
    assert!(focused(menu_swatch("recent", 1), window, cx));
    press("enter", window, cx);
    click(menu_part("more"), window, cx);
    click(menu_part("more-apply"), window, cx);
    let blue = standard_colours()[7];
    let dark_red = standard_colours()[0];
    assert_eq!(
        menu_sources(&harness, cx),
        [
            ColourSource::Recent(1),
            ColourSource::Recent(1),
            ColourSource::More,
        ]
    );
    // Blue came first again, so dark red was the second the next time.
    assert_eq!(
        menu_colours(&harness, cx),
        [
            (Some(blue), None),
            (Some(dark_red), None),
            (Some(dark_red), None)
        ]
    );
}

/// `selected` alone rings a colour wherever it is shown; with
/// `selected_from` only the swatch or row said is marked.
#[gpui_kit::test]
async fn selected_from_marks_only_the_swatch_said(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let select = |colour: Option<Hex>, from: Option<ColourSource>, cx: &mut TestAppContext| {
        cx.update(|cx| {
            harness.update(cx, |this, cx| {
                this.menu_selected = colour;
                this.menu_selected_from = from;
                cx.notify();
            })
        });
        settle(window, cx);
    };
    // By the colour, as before: both oranges.
    select(Some(ORANGE), None, cx);
    assert_eq!(
        menu_marks(7, 2, window, cx),
        [Some(true), Some(true), Some(false), Some(false)]
    );
    select(Some(ORANGE), Some(ColourSource::Standard(2)), cx);
    assert_eq!(
        menu_marks(7, 2, window, cx),
        [Some(false), Some(true), Some(false), Some(false)]
    );
    let accent_4 = ColourSource::Theme { column: 7, row: 0 };
    select(Some(ORANGE), Some(accent_4), cx);
    assert_eq!(
        menu_marks(7, 2, window, cx),
        [Some(true), Some(false), Some(false), Some(false)]
    );
    // A colour of the app's own that is none of the swatches.
    select(Some(ORANGE), Some(ColourSource::More), cx);
    assert_eq!(
        menu_marks(7, 2, window, cx),
        [Some(false), Some(false), Some(false), Some(false)]
    );
    // No colour: "Automatic" or "No color", whichever is said.
    select(None, None, cx);
    assert_eq!(
        menu_marks(7, 2, window, cx),
        [Some(false), Some(false), Some(true), Some(false)]
    );
    select(None, Some(ColourSource::NoColour), cx);
    assert_eq!(
        menu_marks(7, 2, window, cx),
        [Some(false), Some(false), Some(false), Some(true)]
    );
    // A colour twice in the theme's own grid: black 50% lighter and white
    // 50% darker are both 808080.
    let shades = theme_shades(&theme_colours());
    assert_eq!(shades[1][1], shades[5][0]);
    select(Some(shades[5][0]), None, cx);
    assert_eq!(menu_marks(11, 0, window, cx)[0], Some(true));
    select(
        Some(shades[5][0]),
        Some(ColourSource::Theme { column: 0, row: 5 }),
        cx,
    );
    assert_eq!(menu_marks(11, 0, window, cx)[0], Some(false));
    assert_eq!(menu_marks(50, 0, window, cx)[0], Some(true));

    // With only the place, "More colors…" opens on its colour.
    select(None, Some(ColourSource::Standard(2)), cx);
    assert_eq!(menu_marks(7, 2, window, cx)[..2], [Some(false), Some(true)]);
    click(menu_part("more"), window, cx);
    click(menu_part("more-apply"), window, cx);
    assert_eq!(menu_colours(&harness, cx), [(Some(ORANGE), None)]);
}

#[gpui_kit::test]
async fn the_parts_draw_in_the_dark_too(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(cx).await;
    cx.update(|cx| {
        neo_look::choose(
            Look::default()
                .with_mode(Mode::Dark)
                .with_motion(Motion::Off),
            cx,
        )
    });
    settle(window, cx);
    cx.update_window(window, |_, window, _| {
        assert!(window.find("colour-alpha").visible());
        assert!(window.find(menu_swatch("standard", 0)).visible());
        // The grid and the menu's theme and standard colours.
        assert_eq!(window.find_all_by_role(Role::RadioGroup).len(), 3);
    })
    .expect("window is open");
}

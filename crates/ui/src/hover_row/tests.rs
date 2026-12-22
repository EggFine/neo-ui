// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Bounds, Context, Hsla, IntoElement,
    Modifiers, ParentElement as _, Pixels, Render, Rgba, Role, StatefulInteractiveElement as _,
    Styled as _, TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div,
    point, px, size,
};
use neo_look::{FAST, Look, Motion, chrome_hover};

use super::{HoverRow, RowHover, RowInks, RowSurface};

type Draw = Box<dyn Fn(&mut Window, &mut Context<Harness>) -> AnyElement>;

/// A view that draws whatever the test hands it, over room the pointer can
/// rest on, away from every row.
struct Harness {
    draw: Draw,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child((self.draw)(window, cx))
            .child(div().h(px(200.)))
    }
}

async fn open(
    motion: Motion,
    cx: &mut TestAppContext,
    draw: impl Fn(&mut Window, &mut Context<Harness>) -> AnyElement + 'static,
) -> AnyWindowHandle {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(motion), cx);
    });
    let draw: Draw = Box::new(draw);
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(320.), px(400.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| Harness { draw }),
            )
        })
        .await
        .expect("open test window");
    // The pointer starts in the window's corner, over the first row.
    VisualTestContext::from_window(window, cx).simulate_mouse_move(
        point(px(160.), px(380.)),
        None,
        Modifiers::none(),
    );
    settle(window, cx);
    window
}

/// Draws a few frames, letting what was started between them run.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..3 {
        cx.update_window(window, |_, window, cx| {
            gpui_kit::base::test_support::begin_frame(window);
            window.render_frame(cx);
        })
        .expect("window is open");
        cx.run_until_parked();
    }
}

fn with_window<R>(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    cx.update_window(window, |_, window, cx| f(window, cx))
        .expect("window is open")
}

fn move_away(window: AnyWindowHandle, cx: &mut TestAppContext) {
    VisualTestContext::from_window(window, cx).simulate_mouse_move(
        point(px(160.), px(380.)),
        None,
        Modifiers::none(),
    );
    settle(window, cx);
}

/// Whether two colours are the same but for rounding.
fn near(one: Hsla, other: Hsla) -> bool {
    let (one, other) = (Rgba::from(one), Rgba::from(other));
    [
        one.r - other.r,
        one.g - other.g,
        one.b - other.b,
        one.a - other.a,
    ]
    .iter()
    .all(|part| part.abs() < 1e-4)
}

/// One row, 40 px tall, that keeps the hover it was built with.
fn sampled(
    seen: &Rc<Cell<RowHover>>,
) -> impl Fn(&mut Window, &mut Context<Harness>) -> AnyElement + use<> {
    let seen = seen.clone();
    move |window, cx| {
        let row = HoverRow::new("row", window, cx);
        seen.set(row.hover_state());
        row.h(px(40.)).child("Instances").into_any_element()
    }
}

#[gpui_kit::test]
async fn a_rows_fill_eases_in_under_the_pointer_and_out_after_it(cx: &mut TestAppContext) {
    let seen = Rc::new(Cell::new(RowHover::default()));
    let window = open(Motion::Full, cx, sampled(&seen)).await;
    assert_eq!(seen.get(), RowHover::default(), "at rest, nothing");

    with_window(window, cx, |window, cx| window.hover("row", cx));
    settle(window, cx);
    let start = seen.get();
    assert!(start.hovered, "the row knows the pointer is over it");
    assert!(start.progress < 1., "and eases its fill in: {start:?}");

    cx.executor().advance_clock(FAST / 2);
    settle(window, cx);
    let midway = seen.get().progress;
    assert!(
        midway > start.progress && midway < 1.,
        "partway in at half the time: {midway}"
    );

    cx.executor().advance_clock(FAST * 4);
    settle(window, cx);
    assert_eq!(seen.get().progress, 1., "all the way in");

    move_away(window, cx);
    assert!(!seen.get().hovered);
    assert!(seen.get().progress > 0., "it eases out too");
    cx.executor().advance_clock(FAST * 4);
    settle(window, cx);
    assert_eq!(seen.get(), RowHover::default(), "and is back at rest");
}

#[gpui_kit::test]
async fn with_less_motion_the_fill_comes_and_goes_at_once(cx: &mut TestAppContext) {
    for motion in [Motion::Reduced, Motion::Off] {
        let seen = Rc::new(Cell::new(RowHover::default()));
        let window = open(motion, cx, sampled(&seen)).await;
        with_window(window, cx, |window, cx| window.hover("row", cx));
        settle(window, cx);
        assert_eq!(
            seen.get(),
            RowHover {
                hovered: true,
                progress: 1.
            },
            "{motion:?}"
        );
        move_away(window, cx);
        assert_eq!(seen.get(), RowHover::default(), "{motion:?}");
    }
}

#[gpui_kit::test]
async fn a_row_takes_its_surfaces_colours_in_each_state(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        let theme = cx.theme().clone();

        // On a sidebar, what the settings sidebar's rows take.
        let sidebar = RowInks::new(RowSurface::Sidebar, None, cx);
        let plain = theme.sidebar_foreground;
        assert_eq!(sidebar.at(0., false, false), (None, plain.opacity(0.85)));
        let (fill, words) = sidebar.at(1., false, false);
        assert_eq!(fill, Some(chrome_hover(cx)), "the hover fill");
        assert!(near(words, plain), "the words up from a little quieter");
        let (half, _) = sidebar.at(0.5, false, false);
        assert_eq!(half, Some(chrome_hover(cx).opacity(0.5)));
        assert_eq!(
            sidebar.at(1., true, false),
            (Some(theme.sidebar_accent), theme.sidebar_accent_foreground),
            "selected, the hover does not show"
        );
        assert_eq!(
            sidebar.at(1., true, true),
            (None, theme.muted_foreground),
            "out of use, nothing shows but quiet words"
        );

        // On the page, the list's.
        let page = RowInks::new(RowSurface::Page, None, cx);
        let (fill, words) = page.at(1., false, false);
        assert_eq!(fill, Some(theme.list_hover));
        assert!(near(words, theme.foreground));
        assert_eq!(
            page.at(0., true, false),
            (Some(theme.list_active), theme.accent_foreground)
        );

        // A fill of the app's own stands in for the surface's.
        let own = RowInks::new(RowSurface::Page, Some(theme.secondary), cx);
        assert_eq!(own.at(1., false, false).0, Some(theme.secondary));
        assert_eq!(own.selected, page.selected);
    });
}

/// Rows with one thing each to say: pressed, given a role, chosen, out of
/// use.
fn rows(
    pressed: &Rc<Cell<usize>>,
) -> impl Fn(&mut Window, &mut Context<Harness>) -> AnyElement + use<> {
    let pressed = pressed.clone();
    move |window, cx| {
        let press = |pressed: &Rc<Cell<usize>>| {
            let pressed = pressed.clone();
            move |_: &gpui_kit::ClickEvent, _: &mut Window, _: &mut App| {
                pressed.set(pressed.get() + 1)
            }
        };
        div()
            .child(
                HoverRow::new("open", window, cx)
                    .h(px(32.))
                    .aria_label("Open")
                    .focusable()
                    .on_click(press(&pressed))
                    .child("Open"),
            )
            .child(
                HoverRow::new("tree", window, cx)
                    .h(px(32.))
                    .role(Role::TreeItem)
                    .aria_label("Worlds")
                    .on_click(press(&pressed))
                    .child("Worlds"),
            )
            .child(
                HoverRow::new("chosen", window, cx)
                    .h(px(32.))
                    .role(Role::Tab)
                    .selected(true)
                    .child("General"),
            )
            .child(
                HoverRow::new("off", window, cx)
                    .h(px(32.))
                    .aria_label("Remove")
                    .focusable()
                    .disabled(true)
                    .on_click(press(&pressed))
                    .child("Remove"),
            )
            .child(
                HoverRow::new("later", window, cx)
                    .h(px(32.))
                    .focusable()
                    .when(true, |row| row.child("Later")),
            )
            .into_any_element()
    }
}

#[gpui_kit::test]
async fn a_screen_reader_hears_what_a_row_is_and_a_click_presses_it_unless_it_is_out_of_use(
    cx: &mut TestAppContext,
) {
    let pressed = Rc::new(Cell::new(0));
    let window = open(Motion::Off, cx, rows(&pressed)).await;
    VisualTestContext::from_window(window, cx).simulate_accessibility_activation();
    settle(window, cx);
    with_window(window, cx, |window, _| {
        let open = window.find("open");
        assert_eq!(open.role(), Some(Role::Button), "pressable: a button");
        assert_eq!(open.label(), Some("Open"));
        assert_eq!(
            window.find("tree").role(),
            Some(Role::TreeItem),
            "or its own"
        );
        let chosen = window.find("chosen");
        assert_eq!(chosen.role(), Some(Role::Tab));
        assert_eq!(chosen.selected(), Some(true));
        assert_eq!(window.find("off").disabled(), Some(true));
    });

    with_window(window, cx, |window, cx| window.click("open", cx));
    settle(window, cx);
    assert_eq!(pressed.get(), 1);
    with_window(window, cx, |window, cx| window.click("off", cx));
    settle(window, cx);
    assert_eq!(pressed.get(), 1, "out of use, it takes no click");
}

#[gpui_kit::test]
async fn the_keyboard_rings_a_focusable_row_once_and_enter_presses_it(cx: &mut TestAppContext) {
    let pressed = Rc::new(Cell::new(0));
    let window = open(Motion::Off, cx, rows(&pressed)).await;
    let ring = |cx: &mut TestAppContext| -> Option<Bounds<Pixels>> {
        VisualTestContext::from_window(window, cx).debug_bounds("neo-focus-ring")
    };
    assert_eq!(ring(cx), None, "nothing has the focus");

    with_window(window, cx, |window, cx| window.press("tab", cx));
    settle(window, cx);
    let row = with_window(window, cx, |window, _| {
        assert_eq!(window.find("open").focused(), Some(true), "Tab reaches it");
        window.find("open").bounds()
    });
    let drawn = ring(cx).expect("the keyboard's focus wears the ring");
    assert_eq!(drawn, row, "on the row's own edge");

    with_window(window, cx, |window, cx| window.press("enter", cx));
    settle(window, cx);
    assert_eq!(pressed.get(), 1, "Enter presses it");
    with_window(window, cx, |window, cx| window.press("space", cx));
    settle(window, cx);
    assert_eq!(pressed.get(), 2, "and Space");

    // The row out of use is not a stop: Tab goes past it.
    with_window(window, cx, |window, cx| window.press("tab", cx));
    settle(window, cx);
    with_window(window, cx, |window, _| {
        assert_eq!(window.find("later").focused(), Some(true));
    });

    with_window(window, cx, |window, cx| window.click("open", cx));
    settle(window, cx);
    with_window(window, cx, |window, _| {
        assert_eq!(window.find("open").focused(), Some(true));
    });
    assert_eq!(ring(cx), None, "a click wears no ring");
}

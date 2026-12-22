// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The split: its sizes worked out, and drawn in a window that the pointer,
//! the keyboard and a screen reader use.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, ElementId, Entity, InteractiveElement as _,
    IntoElement, ParentElement, Pixels, Render, SharedString, Styled, Subscription, TestAppContext,
    VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size,
};
use neo_look::{Look, Motion, SPLIT_PANE_MIN, SPLIT_STEP, SPLIT_STEP_LARGE};

use super::element::{DividerInks, LINE};
use super::{PaneResize, Split, SplitAxis, SplitEvent, SplitPane, SplitState};
use crate::Button;

const NAMES: [&str; 3] = ["侧栏", "正文", "面板"];

/// A sidebar that can collapse, a main pane that grows, a side panel that
/// can collapse: the gallery's layout.
fn three() -> SplitState {
    SplitState::new(SplitAxis::Horizontal)
        .pane(
            SplitPane::new()
                .size(px(200.))
                .min(px(120.))
                .max(px(400.))
                .collapsible(true),
        )
        .pane(SplitPane::new().min(px(200.)).grows())
        .pane(
            SplitPane::new()
                .size(px(240.))
                .min(px(160.))
                .collapsible(true),
        )
}

fn sizes(split: &SplitState) -> Vec<f32> {
    split.sizes().into_iter().map(f32::from).collect()
}

fn near(got: &[f32], wanted: &[f32]) -> bool {
    got.len() == wanted.len()
        && got
            .iter()
            .zip(wanted)
            .all(|(got, wanted)| (got - wanted).abs() < 0.6)
}

// The arithmetic, with no window.

#[::core::prelude::v1::test]
fn the_panes_start_at_their_sizes_and_the_main_one_takes_the_rest() {
    let mut split = three();
    split.lay_out(px(1000.));
    assert!(
        near(&sizes(&split), &[200., 560., 240.]),
        "{:?}",
        sizes(&split)
    );
    // Panes with no size of their own, and none that grows, share evenly.
    let mut even = SplitState::new(SplitAxis::Vertical)
        .pane(SplitPane::new())
        .pane(SplitPane::new());
    even.lay_out(px(600.));
    assert!(near(&sizes(&even), &[300., 300.]), "{:?}", sizes(&even));
}

#[::core::prelude::v1::test]
fn a_resized_split_keeps_the_side_panes_or_its_proportions() {
    let mut split = three();
    split.lay_out(px(1000.));
    split.lay_out(px(1400.));
    assert!(
        near(&sizes(&split), &[200., 960., 240.]),
        "side panes keep: {:?}",
        sizes(&split)
    );
    // Shrunk past the main pane's least size: the side panes give the rest.
    split.lay_out(px(500.));
    let shrunk = sizes(&split);
    assert!((shrunk[1] - 200.).abs() < 0.6, "{shrunk:?}");
    assert!(
        (shrunk.iter().sum::<f32>() - 500.).abs() < 0.6,
        "{shrunk:?}"
    );
    assert!(shrunk[0] >= 120. && shrunk[2] >= 160., "{shrunk:?}");

    // No pane marked to grow: every pane takes its part, in proportion.
    let mut even = SplitState::new(SplitAxis::Horizontal)
        .pane(SplitPane::new().size(px(300.)))
        .pane(SplitPane::new().size(px(700.)));
    even.lay_out(px(1000.));
    even.lay_out(px(1500.));
    assert!(near(&sizes(&even), &[450., 1050.]), "{:?}", sizes(&even));
    // Marked to keep, a pane keeps when another grows.
    let mut keeps = SplitState::new(SplitAxis::Horizontal)
        .pane(SplitPane::new().size(px(300.)).resize(PaneResize::Keep))
        .pane(SplitPane::new().resize(PaneResize::Grow));
    keeps.lay_out(px(1000.));
    keeps.lay_out(px(800.));
    assert!(near(&sizes(&keeps), &[300., 500.]), "{:?}", sizes(&keeps));
}

#[::core::prelude::v1::test]
fn a_drag_is_held_between_the_least_and_most_sizes_and_snaps_a_pane_shut() {
    let mut split = three();
    split.lay_out(px(1000.));
    split.press(0, px(200.));
    split.drag_to(px(260.));
    assert!(
        near(&sizes(&split), &[260., 500., 240.]),
        "{:?}",
        sizes(&split)
    );
    split.drag_to(px(900.));
    assert!(
        near(&sizes(&split), &[400., 360., 240.]),
        "at its most: {:?}",
        sizes(&split)
    );
    // Under its least size but above half of it: held at the least.
    split.drag_to(px(80.));
    assert!(
        near(&sizes(&split), &[120., 640., 240.]),
        "{:?}",
        sizes(&split)
    );
    // Past half its least size: shut, its room to the main pane.
    let said = split.drag_to(px(40.));
    assert!(split.is_collapsed(0));
    assert!(
        near(&sizes(&split), &[0., 760., 240.]),
        "{:?}",
        sizes(&split)
    );
    assert!(
        said.contains(&SplitEvent::Collapsed {
            pane: 0,
            collapsed: true
        }),
        "{said:?}"
    );
    assert_eq!(
        split.open_size(0),
        Some(px(200.)),
        "it opens to what it had"
    );
    // Back out past half its least size: open at its least.
    split.drag_to(px(70.));
    assert!(!split.is_collapsed(0));
    assert!(
        near(&sizes(&split), &[120., 640., 240.]),
        "{:?}",
        sizes(&split)
    );
    assert_eq!(split.release(), [SplitEvent::Resized { divider: 0 }]);
    // A pane that cannot collapse is held at its least size.
    split.press(1, px(761.));
    split.drag_to(px(200.));
    assert!(
        near(&sizes(&split), &[120., 200., 680.]),
        "{:?}",
        sizes(&split)
    );
    // A press let go without a move says nothing.
    split.release();
    split.press(1, px(320.));
    assert!(split.release().is_empty());
}

#[::core::prelude::v1::test]
fn a_toggle_collapses_and_opens_again_at_the_size_it_had() {
    let mut split = three();
    split.lay_out(px(1000.));
    assert_eq!(split.collapses(1), Some(2), "the panel, not the main pane");
    assert_eq!(split.toggle(1, Motion::Off), Some(2));
    assert!(split.is_collapsed(2));
    assert!(
        near(&sizes(&split), &[200., 800., 0.]),
        "{:?}",
        sizes(&split)
    );
    assert_eq!(split.toggle(1, Motion::Off), Some(2));
    assert!(
        near(&sizes(&split), &[200., 560., 240.]),
        "{:?}",
        sizes(&split)
    );
    // Two panes, neither collapsible: nothing to toggle.
    let mut plain = SplitState::new(SplitAxis::Horizontal)
        .pane(SplitPane::new())
        .pane(SplitPane::new().grows());
    plain.lay_out(px(500.));
    assert_eq!(plain.toggle(0, Motion::Off), None);
}

#[::core::prelude::v1::test]
fn with_full_motion_a_toggle_glides_and_with_less_it_jumps() {
    let mut split = three();
    split.lay_out(px(1000.));
    split.toggle(0, Motion::Full);
    let (drawn, gliding) = split.drawn(Instant::now(), Motion::Full);
    assert!(gliding, "it glides at full motion");
    assert!(drawn[0] > 0., "it starts where it was: {drawn:?}");
    assert!(
        split.shows(0, &drawn),
        "its content shows while it glides shut"
    );
    // Asked for less motion, it is where it is going at once.
    let (drawn, gliding) = split.drawn(Instant::now(), Motion::Reduced);
    assert!(!gliding);
    assert!(near(&drawn, &[0., 760., 240.]), "{drawn:?}");
    split.toggle(0, Motion::Off);
    assert!(
        !split.drawn(Instant::now(), Motion::Full).1,
        "no glide at Motion::Off"
    );
}

#[::core::prelude::v1::test]
fn the_keys_step_and_go_to_the_ends_of_the_primary_pane() {
    let mut split = three();
    split.lay_out(px(1000.));
    assert!(split.step(0, 10.));
    assert!(
        near(&sizes(&split), &[210., 550., 240.]),
        "{:?}",
        sizes(&split)
    );
    assert!(split.move_to_limit(0, true));
    assert!(
        near(&sizes(&split), &[400., 360., 240.]),
        "End: its most: {:?}",
        sizes(&split)
    );
    assert!(split.move_to_limit(0, false));
    assert!(
        near(&sizes(&split), &[120., 640., 240.]),
        "Home: its least: {:?}",
        sizes(&split)
    );
    assert!(!split.move_to_limit(0, false), "nothing moves");
    // An arrow never snaps a pane shut.
    assert!(!split.step(0, -50.));
    assert!(!split.is_collapsed(0));
    // The divider before the panel moves the panel: Home makes it least.
    assert_eq!(split.primary(1), 2);
    assert!(split.move_to_limit(1, false));
    assert!(
        near(&sizes(&split), &[120., 720., 160.]),
        "{:?}",
        sizes(&split)
    );
    // A screen reader's value: the primary pane's share of the room.
    assert!(split.set_percent(0, 30.));
    assert!((sizes(&split)[0] - 300.).abs() < 0.6, "{:?}", sizes(&split));
    assert!(split.set_percent(0, 0.));
    assert!(split.is_collapsed(0), "0 collapses a pane that can be");
}

#[::core::prelude::v1::test]
fn a_collapsed_pane_does_not_open_where_there_is_no_room() {
    let mut split = SplitState::new(SplitAxis::Horizontal)
        .pane(
            SplitPane::new()
                .size(px(200.))
                .min(px(150.))
                .collapsible(true),
        )
        .pane(SplitPane::new().min(px(300.)).grows());
    split.lay_out(px(500.));
    assert_eq!(split.toggle(0, Motion::Off), Some(0));
    split.lay_out(px(400.));
    assert_eq!(
        split.toggle(0, Motion::Off),
        None,
        "300 and 150 are more than 400"
    );
    assert!(split.is_collapsed(0));
    assert!(near(&sizes(&split), &[0., 400.]), "{:?}", sizes(&split));
}

#[::core::prelude::v1::test]
fn a_pane_with_no_least_size_takes_the_looks() {
    let split = SplitState::new(SplitAxis::Horizontal).pane(SplitPane::new());
    assert!((split.least(0) - SPLIT_PANE_MIN.0 * 16.).abs() < 0.01);
}

// In a window.

/// The split, as an app's view draws it, and what it told.
struct Harness {
    width: Pixels,
    split: Entity<SplitState>,
    heard: Vec<SplitEvent>,
    _subscription: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.split.read(cx).pane_count();
        let mut split = Split::new("split", &self.split);
        for (ix, name) in NAMES.iter().enumerate().take(count) {
            let content = div()
                .id(pane(ix))
                .test_support()
                .size_full()
                .child(Button::new(button(ix)).label(*name));
            split = if ix == 1 {
                split.pane(content)
            } else {
                split.named_pane(*name, content)
            };
        }
        div().w(self.width).h(px(400.)).child(split)
    }
}

async fn open(state: SplitState, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let made = Rc::new(RefCell::new(None));
    let keep = made.clone();
    let state = RefCell::new(Some(state));
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(1600.), px(600.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| {
                    let split_state = state.borrow_mut().take().expect("made once");
                    let split = cx.new(|_| split_state);
                    let harness = cx.new(|cx| Harness {
                        width: px(1000.),
                        split: split.clone(),
                        heard: Vec::new(),
                        _subscription: cx.subscribe(
                            &split,
                            |this: &mut Harness, _, event: &SplitEvent, cx| {
                                this.heard.push(event.clone());
                                cx.notify();
                            },
                        ),
                    });
                    *keep.borrow_mut() = Some(harness.clone());
                    harness
                },
            )
        })
        .await
        .expect("open test window");
    let harness = made.borrow_mut().take().expect("the harness is made");
    cx.update_window(window, |_, window, _| window.activate_window())
        .expect("window is open");
    settle(window, cx);
    (window, harness)
}

fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..4 {
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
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

fn divider(at: usize) -> ElementId {
    Split::divider_id("split", at)
}

fn pane(at: usize) -> ElementId {
    SharedString::from(format!("pane-{at}")).into()
}

fn button(at: usize) -> ElementId {
    SharedString::from(format!("pane-{at}-button")).into()
}

/// The panes' widths as drawn.
fn widths(window: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<f32> {
    with_window(window, cx, |window, _| {
        (0..3)
            .filter_map(|at| window.try_find(pane(at)))
            .map(|found| f32::from(found.bounds().size.width))
            .collect()
    })
}

fn heard(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<SplitEvent> {
    cx.update(|cx| harness.update(cx, |this, _| std::mem::take(&mut this.heard)))
}

fn state_sizes(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<f32> {
    cx.update(|cx| sizes(harness.read(cx).split.read(cx)))
}

fn collapsed(harness: &Entity<Harness>, pane: usize, cx: &mut TestAppContext) -> bool {
    cx.update(|cx| harness.read(cx).split.read(cx).is_collapsed(pane))
}

fn press(keys: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    for key in keys.split_whitespace() {
        with_window(window, cx, |window, cx| window.press(key, cx));
        settle(window, cx);
    }
}

fn focused(id: &ElementId, window: &Window) -> bool {
    window
        .try_find(id.clone())
        .and_then(|found| found.focused())
        == Some(true)
}

/// Tabs on until `id` has the focus.
fn tab_to(id: ElementId, window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..12 {
        let there = with_window(window, cx, |window, cx| {
            window.render_frame(cx);
            if focused(&id, window) {
                return true;
            }
            window.focus_next(cx);
            false
        });
        if there {
            return;
        }
    }
    panic!("Tab never reached {id:?}");
}

#[gpui_kit::test]
async fn a_drag_moves_the_divider_and_says_so_when_it_is_let_go(cx: &mut TestAppContext) {
    let (window, harness) = open(three(), cx).await;
    assert!(
        near(&widths(window, cx), &[200., 558., 240.]),
        "{:?}",
        widths(window, cx)
    );
    let from = with_window(window, cx, |window, _| {
        window.find(divider(0)).bounds().center()
    });
    with_window(window, cx, |window, cx| {
        window.drag(from, point(from.x + px(60.), from.y), cx)
    });
    settle(window, cx);
    assert!(
        near(&widths(window, cx), &[260., 498., 240.]),
        "{:?}",
        widths(window, cx)
    );
    let said = heard(&harness, cx);
    assert!(
        said.contains(&SplitEvent::Resizing { divider: 0 }),
        "{said:?}"
    );
    let done = said
        .iter()
        .filter(|event| matches!(event, SplitEvent::Resized { .. }))
        .count();
    assert_eq!(done, 1, "once, when let go: {said:?}");
    assert_eq!(said.last(), Some(&SplitEvent::Resized { divider: 0 }));
    // The band sits over the hairline, wider than it.
    with_window(window, cx, |window, _| {
        let band = window.find(divider(0)).bounds();
        let side = window.find(pane(0)).bounds();
        assert!(band.size.width > LINE * 4., "{band:?}");
        let off = f32::from(band.center().x - side.right() - LINE / 2.);
        assert!(off.abs() < 1., "{band:?} beside {side:?}");
    });
    // Past half the sidebar's least size: shut, and said.
    let from = with_window(window, cx, |window, _| {
        window.find(divider(0)).bounds().center()
    });
    with_window(window, cx, |window, cx| {
        window.drag(from, point(from.x - px(240.), from.y), cx)
    });
    settle(window, cx);
    let said = heard(&harness, cx);
    assert!(
        said.contains(&SplitEvent::Collapsed {
            pane: 0,
            collapsed: true
        }),
        "{said:?}"
    );
    let gone = with_window(window, cx, |window, _| window.try_find(pane(0)).is_none());
    assert!(gone, "its content is not drawn");
    assert!(
        near(&state_sizes(&harness, cx), &[0., 758., 240.]),
        "{:?}",
        state_sizes(&harness, cx)
    );
}

#[gpui_kit::test]
async fn a_double_click_on_a_divider_collapses_its_pane_and_opens_it_again(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(three(), cx).await;
    with_window(window, cx, |window, cx| window.double_click(divider(1), cx));
    settle(window, cx);
    assert!(collapsed(&harness, 2, cx));
    assert!(
        near(&state_sizes(&harness, cx), &[200., 798., 0.]),
        "{:?}",
        state_sizes(&harness, cx)
    );
    let said = heard(&harness, cx);
    assert!(
        said.contains(&SplitEvent::Collapsed {
            pane: 2,
            collapsed: true
        }),
        "{said:?}"
    );
    assert!(
        said.contains(&SplitEvent::Resized { divider: 1 }),
        "{said:?}"
    );
    with_window(window, cx, |window, cx| window.double_click(divider(1), cx));
    settle(window, cx);
    assert!(
        near(&widths(window, cx), &[200., 558., 240.]),
        "{:?}",
        widths(window, cx)
    );
}

#[gpui_kit::test]
async fn the_keys_move_a_divider_that_tab_reaches(cx: &mut TestAppContext) {
    let (window, harness) = open(three(), cx).await;
    let rem = with_window(window, cx, |window, _| window.rem_size());
    let (step, large) = (
        f32::from(SPLIT_STEP.to_pixels(rem)),
        f32::from(SPLIT_STEP_LARGE.to_pixels(rem)),
    );
    let side = |harness: &Entity<Harness>, cx: &mut TestAppContext| state_sizes(harness, cx)[0];
    tab_to(divider(0), window, cx);
    press("right", window, cx);
    assert!((side(&harness, cx) - (200. + step)).abs() < 0.6);
    press("shift-right", window, cx);
    assert!((side(&harness, cx) - (200. + step + large)).abs() < 0.6);
    press("left", window, cx);
    assert!((side(&harness, cx) - (200. + large)).abs() < 0.6);
    press("end", window, cx);
    assert!((side(&harness, cx) - 400.).abs() < 0.6, "End: its most");
    press("home", window, cx);
    assert!((side(&harness, cx) - 120.).abs() < 0.6, "Home: its least");
    assert!(
        heard(&harness, cx)
            .iter()
            .all(|event| *event == SplitEvent::Resized { divider: 0 }),
        "each key says it is done"
    );
    press("enter", window, cx);
    assert!(collapsed(&harness, 0, cx));
    press("enter", window, cx);
    assert!(
        (side(&harness, cx) - 120.).abs() < 0.6,
        "opened at what it had"
    );
    // Up and Down are not along a split side by side.
    let before = state_sizes(&harness, cx);
    press("down", window, cx);
    assert_eq!(state_sizes(&harness, cx), before);
    let kept = with_window(window, cx, |window, _| focused(&divider(0), window));
    assert!(kept, "the divider keeps the focus");
}

#[gpui_kit::test]
async fn up_and_down_move_the_divider_of_a_split_one_over_another(cx: &mut TestAppContext) {
    let state = SplitState::new(SplitAxis::Vertical)
        .pane(SplitPane::new().min(px(100.)).grows())
        .pane(
            SplitPane::new()
                .size(px(120.))
                .min(px(60.))
                .collapsible(true),
        );
    let (window, harness) = open(state, cx).await;
    let rem = with_window(window, cx, |window, _| window.rem_size());
    let step = f32::from(SPLIT_STEP.to_pixels(rem));
    let heights = |window: AnyWindowHandle, cx: &mut TestAppContext| {
        with_window(window, cx, |window, _| {
            (0..2)
                .map(|at| f32::from(window.find(pane(at)).bounds().size.height))
                .collect::<Vec<_>>()
        })
    };
    assert!(
        near(&heights(window, cx), &[279., 120.]),
        "{:?}",
        heights(window, cx)
    );
    tab_to(divider(0), window, cx);
    press("up", window, cx);
    assert!(
        near(&heights(window, cx), &[279. - step, 120. + step]),
        "{:?}",
        heights(window, cx)
    );
    press("right", window, cx);
    assert!(
        near(&heights(window, cx), &[279. - step, 120. + step]),
        "Right is across"
    );
    // Home takes the notes, the divider's pane, to their least.
    press("home", window, cx);
    assert!(
        near(&heights(window, cx), &[339., 60.]),
        "{:?}",
        heights(window, cx)
    );
    assert!(!heard(&harness, cx).is_empty());
}

#[gpui_kit::test]
async fn tab_reaches_each_divider_between_the_panes_it_divides(cx: &mut TestAppContext) {
    let (window, _) = open(three(), cx).await;
    let stops = [button(0), divider(0), button(1), divider(1), button(2)];
    tab_to(button(0), window, cx);
    let mut order = Vec::new();
    for _ in 0..stops.len() {
        let at = with_window(window, cx, |window, cx| {
            window.render_frame(cx);
            let at = stops.iter().position(|id| focused(id, window));
            window.focus_next(cx);
            at
        });
        order.push(at);
    }
    assert_eq!(order, [Some(0), Some(1), Some(2), Some(3), Some(4)]);
}

#[gpui_kit::test]
async fn a_press_on_a_divider_leaves_the_focus_where_it_was_and_the_ring_is_the_keyboards(
    cx: &mut TestAppContext,
) {
    let (window, _) = open(three(), cx).await;
    tab_to(button(1), window, cx);
    with_window(window, cx, |window, cx| window.click(divider(0), cx));
    settle(window, cx);
    with_window(window, cx, |window, _| {
        assert!(focused(&button(1), window), "the button keeps the focus");
        assert!(!focused(&divider(0), window));
    });
    // The keyboard's focus is the bar, solid, in the focus line's colour;
    // the pointer's hold shows it in the accent.
    cx.update(|cx| {
        let theme = gpui_kit::component::ActiveTheme::theme(cx).clone();
        let ringed = DividerInks::new(false, true, cx);
        assert_eq!(ringed.bar, Some(theme.ring), "a solid line, not a ring");
        assert!(ringed.ringed);
        let held = DividerInks::new(true, false, cx);
        assert!(!held.ringed);
        assert_eq!(held.bar, Some(theme.primary));
        let idle = DividerInks::new(false, false, cx);
        assert_eq!((idle.bar, idle.ringed), (None, false));
        assert_eq!(idle.line, theme.border);
        assert_ne!(idle.hover, idle.line, "the pointer's bar stands apart");
    });
}

/// The keyboard's focus on a divider is one solid line, the bar over its
/// hairline, as long as the divider and as thick as the bar, not a ring
/// round the band; the pointer's press shows none.
#[gpui_kit::test]
async fn the_keyboards_focus_on_a_divider_is_one_solid_line(cx: &mut TestAppContext) {
    let (window, _) = open(three(), cx).await;
    let ring = |cx: &mut TestAppContext| {
        VisualTestContext::from_window(window, cx).debug_bounds("neo-focus-ring")
    };
    assert_eq!(ring(cx), None, "nothing has the focus");
    for _ in 0..12 {
        if with_window(window, cx, |window, _| focused(&divider(0), window)) {
            break;
        }
        with_window(window, cx, |window, cx| window.press("tab", cx));
        settle(window, cx);
    }
    let band = with_window(window, cx, |window, _| {
        assert!(focused(&divider(0), window), "Tab reaches the divider");
        window.find(divider(0)).bounds()
    });
    let drawn = ring(cx).expect("the divider shows the keyboard's focus");
    let bar = with_window(window, cx, |window, _| {
        neo_look::SPLIT_BAR.to_pixels(window.rem_size())
    });
    let near = |a: Pixels, b: Pixels| (a - b).abs() < px(0.5);
    assert!(
        near(drawn.top(), band.top())
            && near(drawn.bottom(), band.bottom())
            && near(drawn.size.width, bar)
            && near(drawn.center().x, band.center().x),
        "the line {drawn:?} is the bar down the middle of the band {band:?}"
    );
    tab_to(button(1), window, cx);
    with_window(window, cx, |window, cx| window.click(divider(0), cx));
    settle(window, cx);
    assert_eq!(ring(cx), None, "a press wears no ring");
}

#[gpui_kit::test]
async fn a_screen_reader_hears_a_splitter_with_its_pane_its_value_and_its_way(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("zh-CN");
    let (window, _) = open(three(), cx).await;
    let mut reader = VisualTestContext::from_window(window, cx);
    reader.simulate_accessibility_activation();
    settle(window, cx);
    with_window(window, cx, |window, _| {
        let first = window.find(divider(0));
        assert_eq!(first.role(), Some(gpui_kit::Role::Splitter));
        assert_eq!(first.label(), Some("调整“侧栏”的大小"));
        assert_eq!(first.numeric_value(), Some(20.));
        assert_eq!(first.value(), Some("20%"));
        let second = window.find(divider(1));
        assert_eq!(
            second.label(),
            Some("调整“面板”的大小"),
            "after the panel it collapses"
        );
        assert_eq!(second.numeric_value(), Some(24.));
    });
    let tree = reader
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree");
    let splitter = tree
        .split("\"aria\"")
        .find(|node| node.contains("\"role\": \"Splitter\""))
        .expect("a splitter is in the tree");
    assert!(
        splitter.contains("Vertical"),
        "upright between panes side by side: {splitter}"
    );
    assert!(
        tree.split("\"aria\"")
            .any(|node| node.contains("\"role\": \"Pane\"") && node.contains("侧栏")),
        "a named pane is a region of its name: {tree}"
    );
}

#[gpui_kit::test]
async fn a_wider_window_keeps_the_side_panes_and_widens_the_main_one(cx: &mut TestAppContext) {
    let (window, harness) = open(three(), cx).await;
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.width = px(1400.);
            cx.notify();
        })
    });
    settle(window, cx);
    assert!(
        near(&widths(window, cx), &[200., 958., 240.]),
        "{:?}",
        widths(window, cx)
    );
}

#[gpui_kit::test]
async fn with_no_pane_to_grow_a_wider_window_keeps_the_proportions(cx: &mut TestAppContext) {
    let state = SplitState::new(SplitAxis::Horizontal)
        .pane(SplitPane::new().size(px(300.)))
        .pane(SplitPane::new().size(px(699.)));
    let (window, harness) = open(state, cx).await;
    cx.update(|cx| {
        harness.update(cx, |this, cx| {
            this.width = px(1501.);
            cx.notify();
        })
    });
    settle(window, cx);
    let wide = widths(window, cx);
    assert!(near(&wide, &[450., 1050.]), "{wide:?}");
}

#[gpui_kit::test]
async fn sizes_the_app_sets_are_drawn_and_kept_for_a_collapsed_pane(cx: &mut TestAppContext) {
    let (window, harness) = open(three(), cx).await;
    cx.update(|cx| {
        let split = harness.read(cx).split.clone();
        split.update(cx, |split, cx| {
            split.set_sizes([px(300.), px(400.), px(200.)], cx)
        });
    });
    settle(window, cx);
    // The main pane takes up the room the saved sizes leave.
    assert!(
        near(&widths(window, cx), &[300., 498., 200.]),
        "{:?}",
        widths(window, cx)
    );
    cx.update(|cx| {
        let split = harness.read(cx).split.clone();
        split.update(cx, |split, cx| {
            split.set_collapsed(2, true, cx);
            split.set_size(0, px(260.), cx);
        });
    });
    settle(window, cx);
    assert!(
        near(&state_sizes(&harness, cx), &[260., 738., 0.]),
        "{:?}",
        state_sizes(&harness, cx)
    );
    let kept = cx.update(|cx| harness.read(cx).split.read(cx).open_size(2));
    assert_eq!(kept, Some(px(200.)));
    assert!(
        heard(&harness, cx).is_empty(),
        "the app's own changes tell nobody"
    );
}

#[::core::prelude::v1::test]
fn every_word_a_split_says_is_in_both_languages() {
    let locale = crate::test_locale("en");
    assert_eq!(
        crate::ui_text!("split.resize", pane = "Slides"),
        "Resize Slides"
    );
    assert_eq!(crate::ui_text!("split.divider"), "Divider between panes");
    assert_eq!(crate::ui_text!("split.collapsed"), "Collapsed");
    locale.set("zh-CN");
    assert_eq!(
        crate::ui_text!("split.resize", pane = "幻灯片"),
        "调整“幻灯片”的大小"
    );
    assert_eq!(crate::ui_text!("split.divider"), "窗格分隔条");
    assert_eq!(crate::ui_text!("split.collapsed"), "已收起");
}

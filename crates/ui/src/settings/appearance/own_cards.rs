// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The app's own theme cards: laid out in the built-in cards' columns,
//! among them or in a group of their own, at every width of the page.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyElement, AnyWindowHandle, AppContext as _, Bounds, Context, ElementId,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role, Styled as _,
    TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, px, size,
};
use neo_look::{Look, Motion};

use super::Appearance;

struct Page {
    width: Pixels,
}

/// A card of the app's own, under `id`.
fn own_card(id: &'static str) -> AnyElement {
    div()
        .id(id)
        .test_support()
        .h(px(60.))
        .child(id)
        .into_any_element()
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Appearance::new(Look::default().with_motion(Motion::Off))
            .content_width(self.width)
            .extra_theme_cards([own_card("among")])
            .extra_theme_group(
                "Imported",
                [
                    "kept-0", "kept-1", "kept-2", "kept-3", "kept-4", "kept-5", "kept-6",
                ]
                .map(own_card),
            )
            .extra_theme_group("Nothing here", [])
    }
}

async fn open(width: f32, cx: &mut TestAppContext) -> AnyWindowHandle {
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
                        size(px(width + 40.), px(2400.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| Page { width: px(width) }),
            )
        })
        .await
        .expect("open test window");
    for _ in 0..3 {
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
            .expect("window is open");
        cx.run_until_parked();
    }
    window
}

fn bounds(
    id: impl Into<ElementId>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> Bounds<Pixels> {
    cx.update_window(window, |_, window, _| window.find(id).bounds())
        .expect("window is open")
}

#[gpui_kit::test]
async fn the_apps_own_cards_take_the_built_in_cards_columns_at_every_width(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    for width in [900., 640., 420.] {
        let window = open(width, cx).await;
        // The built-in cards' cells, left to right along their first row: a
        // card's picture, which has the id, sits inside its 1 px edge.
        let built_in: Vec<Bounds<Pixels>> = neo_look::builtin_theme_presets()
            .map(|preset| {
                bounds(
                    ElementId::Name(format!("neo-theme-{}", preset.id).into()),
                    window,
                    cx,
                )
                .dilate(px(1.))
            })
            .collect();
        let columns = built_in
            .iter()
            .take_while(|card| (card.top() - built_in[0].top()).abs() < px(0.5))
            .count();
        // Within a pixel: the pictures are laid out on whole pixels.
        let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);

        let among = bounds("among", window, cx);
        assert!(
            near(among.size.width, built_in[0].size.width),
            "at {width}: a card among them {among:?} is as wide as theirs {:?}",
            built_in[0]
        );

        let kept: Vec<Bounds<Pixels>> = (0..7)
            .map(|place| bounds(format!("kept-{place}"), window, cx))
            .collect();
        assert!(
            kept[0].top() > among.bottom(),
            "at {width}: the group is under the built-in cards"
        );
        for (place, card) in kept.iter().enumerate() {
            let column = &built_in[place % columns];
            assert!(
                near(card.left(), column.left()) && near(card.size.width, column.size.width),
                "at {width}, {columns} columns: card {place} {card:?} stands in column {column:?}"
            );
            let row = place / columns;
            assert!(
                near(card.top(), kept[row * columns].top()),
                "at {width}: card {place} is on row {row}"
            );
        }

        let mut reader = VisualTestContext::from_window(window, cx);
        reader.simulate_accessibility_activation();
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let group = window.find(("neo-theme-group", 0usize));
            assert_eq!(group.role(), Some(Role::Group));
            assert_eq!(group.label(), Some("Imported"));
            assert!(
                window.try_find(("neo-theme-group", 1usize)).is_none(),
                "a group with no cards is left out"
            );
        })
        .expect("window is open");
    }
}

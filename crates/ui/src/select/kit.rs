// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The kit's own select, given neo-ui's sizes (`select.tsx`), for an owner
//! that keeps the kit's `SelectState`; [`Select`](super::Select) is neo-ui's
//! own, for one that keeps only the value.
//!
//! The list, the search in it and the keyboard are the kit's own select: it
//! already takes its outline, its corners and its focus ring from the theme.
//! What it is given here is the launcher's height, padding and type size, so
//! that it stands level with a field or a button beside it.
//!
//! A screen reader hears the choice made, never what the list is of: give
//! each select `.accessibility_label(...)`, usually the label of its field.

use gpui_kit::component::select::{Select, SelectDelegate, SelectItem, SelectState};
use gpui_kit::*;
use neo_look::{BODY, CONTROL, CONTROL_2XS, CONTROL_SM, radius_control_sm, radius_control_xs};

/// A select as tall as a field: for a form.
pub fn select<D>(state: &Entity<SelectState<D>>) -> Select<D>
where
    D: SelectDelegate + 'static,
    <D::Item as SelectItem>::Value: PartialEq + Clone,
{
    Select::new(state)
        .h(CONTROL)
        .px_3()
        .py_0()
        .text_size(BODY)
        .line_height(relative(1.45))
}

/// A select as tall as the small controls: for a toolbar.
pub fn select_small<D>(state: &Entity<SelectState<D>>, cx: &App) -> Select<D>
where
    D: SelectDelegate + 'static,
    <D::Item as SelectItem>::Value: PartialEq + Clone,
{
    Select::new(state)
        .h(CONTROL_SM)
        .px(rems(0.625))
        .py_0()
        .rounded(radius_control_sm(cx))
        .text_size(BODY)
        .line_height(relative(1.45))
}

/// A select as tall as a ribbon's row of compact controls, such as Word's
/// font and font size lists.
pub fn select_compact<D>(state: &Entity<SelectState<D>>, cx: &App) -> Select<D>
where
    D: SelectDelegate + 'static,
    <D::Item as SelectItem>::Value: PartialEq + Clone,
{
    Select::new(state)
        .h(CONTROL_2XS)
        .px(rems(0.5))
        .py_0()
        .rounded(radius_control_xs(cx))
        .text_size(BODY)
        .line_height(relative(1.45))
}

#[cfg(test)]
mod names {
    use gpui_kit::component::IndexPath;
    use gpui_kit::component::select::SelectState;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, Role,
        SharedString, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::select;

    struct Fruit {
        fruit: Entity<SelectState<Vec<SharedString>>>,
    }

    impl Render for Fruit {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child(select(&self.fruit).accessibility_label("水果"))
        }
    }

    #[gpui_kit::test]
    async fn a_select_is_named_by_what_it_is_given(cx: &mut TestAppContext) {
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
                            size(px(360.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| {
                        cx.new(|cx| Fruit {
                            fruit: cx.new(|cx| {
                                let items: Vec<SharedString> = vec!["苹果".into(), "香蕉".into()];
                                SelectState::new(items, Some(IndexPath::new(0)), window, cx)
                            }),
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let fruit = window.find_by_label("水果");
            assert_eq!(fruit.role(), Some(Role::ComboBox));
            // The name says what it is of; the choice made is its value.
            assert_eq!(fruit.value(), Some("苹果"));
        })
        .expect("window is open");
    }
}

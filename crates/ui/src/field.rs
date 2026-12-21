// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What goes round a control in a form (`field.tsx`): its label over it, a
//! line about it under it; and several of them under one heading.

use std::rc::Rc;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, HEADING};

type Described = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// A control a field's label can name to a screen reader, as a label names
/// the control in it on the web: neo-ui's [`crate::Input`],
/// [`crate::Textarea`], [`crate::SearchField`], [`crate::Select`],
/// [`crate::ComboBox`], [`crate::Slider`], [`crate::Switch`] and
/// [`crate::Checkbox`]. Given to [`Field::control`].
pub trait FieldControl: IntoElement {
    /// The control, named `label` unless it was given a name of its own
    /// (its `accessibility_label`).
    fn label_from_field(self, label: SharedString) -> Self;
}

/// What a field holds: anything, or a control its label names.
enum FieldChild {
    Element(AnyElement),
    Control(Box<dyn FnOnce(Option<SharedString>) -> AnyElement>),
}

/// A control with its label and what is said about it.
#[derive(IntoElement, Default)]
pub struct Field {
    label: Option<SharedString>,
    description: Option<Described>,
    beside: bool,
    children: Vec<FieldChild>,
    style: StyleRefinement,
}

/// A field, to be given a label and a control.
pub fn field() -> Field {
    Field {
        label: None,
        description: None,
        beside: false,
        children: Vec::new(),
        style: StyleRefinement::default(),
    }
}

impl Field {
    /// A field, to be given a label and a control: [`field`].
    pub fn new() -> Self {
        field()
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The control the label is for, which a screen reader then calls by
    /// the label, unless it has a name of its own. It stands where
    /// [`child`](ParentElement::child) would put it; of two, the label names
    /// the first, as on the web.
    pub fn control(mut self, control: impl FieldControl + 'static) -> Self {
        self.children
            .push(FieldChild::Control(Box::new(move |label| match label {
                Some(label) => control.label_from_field(label).into_any_element(),
                None => control.into_any_element(),
            })));
        self
    }

    /// A line about the control, in the quiet colour.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        let description: SharedString = description.into();
        self.description = Some(Rc::new(move |_, cx| {
            div()
                .text_color(cx.theme().muted_foreground)
                .child(description.clone())
                .into_any_element()
        }));
        self
    }

    /// The same line, drawn by the caller: for one that says what went wrong,
    /// in another colour.
    pub fn description_fn<E: IntoElement>(mut self, describe: impl Fn(&mut Window, &mut App) -> E + 'static) -> Self {
        self.description = Some(Rc::new(move |window, cx| describe(window, cx).into_any_element()));
        self
    }

    /// The label and its line at the left, the control at the right: for a
    /// switch, which is small and says nothing by itself.
    pub fn horizontal(mut self) -> Self {
        self.beside = true;
        self
    }
}

impl Styled for Field {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Field {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children
            .extend(elements.into_iter().map(FieldChild::Element));
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The label names the first control, once.
        let mut naming = self.label.clone();
        let children: Vec<AnyElement> = self
            .children
            .into_iter()
            .map(|child| match child {
                FieldChild::Element(element) => element,
                FieldChild::Control(control) => control(naming.take()),
            })
            .collect();
        let label = self.label.map(|label| {
            div()
                .text_size(BODY)
                .font_weight(FontWeight::MEDIUM)
                .child(label)
        });
        let description = self.description.map(|describe| {
            div()
                .text_size(CAPTION)
                .line_height(relative(1.625))
                .child(describe(window, cx))
        });
        let mut field = div().flex().w_full().min_w_0().gap_2();
        field = if self.beside {
            field
                .items_center()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(rems(0.125))
                        .children(label)
                        .children(description),
                )
                .children(children)
        } else {
            field
                .flex_col()
                .children(label)
                .children(children)
                .children(description)
        };
        field.style().refine(&self.style);
        field
    }
}

/// Fields one under another, as far apart as fields are.
pub fn fields() -> Div {
    div().flex().flex_col().w_full().gap_5()
}

/// Fields side by side in two columns, or one under another where there is
/// not the room. A field that should take both columns says `.col_span_full()`.
pub fn field_grid(window: &Window) -> Div {
    let wide = window.viewport_size().width >= window.rem_size() * TWO_COLUMNS_FROM;
    div()
        .grid()
        .w_full()
        .gap_4()
        .grid_cols(if wide { 2 } else { 1 })
}

/// How wide the window is, in rems, before fields go two to a row.
const TWO_COLUMNS_FROM: f32 = 56.;

/// Fields under one heading.
#[derive(IntoElement)]
pub struct FieldSet {
    legend: SharedString,
    children: Vec<AnyElement>,
}

/// A set of fields, under what they are together.
pub fn field_set(legend: impl Into<SharedString>) -> FieldSet {
    FieldSet {
        legend: legend.into(),
        children: Vec::new(),
    }
}

impl FieldSet {
    /// A set of fields under `legend`, what they are together:
    /// [`field_set`].
    pub fn new(legend: impl Into<SharedString>) -> Self {
        field_set(legend)
    }
}

impl ParentElement for FieldSet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for FieldSet {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .min_w_0()
            // The heading sits close over its fields: a legend, on the web,
            // is not one of the things the set spaces apart.
            .gap(rems(0.375))
            .child(
                div()
                    .text_size(HEADING)
                    .line_height(rems(1.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.legend),
            )
            .child(fields().children(self.children))
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, FieldSet, field, field_set};

    #[::core::prelude::v1::test]
    fn new_makes_what_the_functions_make() {
        for made in [Field::new(), Field::default(), field()] {
            assert!(made.label.is_none() && made.description.is_none());
            assert!(!made.beside && made.children.is_empty());
        }
        assert_eq!(FieldSet::new("账户").legend, field_set("账户").legend);
        assert!(FieldSet::new("账户").children.is_empty());
    }
}

#[cfg(test)]
mod names {
    use gpui_kit::base::input::InputState;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::field;
    use crate::{Input, Switch};

    struct Form {
        site: Entity<InputState>,
        note: Entity<InputState>,
        first: Entity<InputState>,
        second: Entity<InputState>,
    }

    impl Render for Form {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(480.))
                .child(field().label("地址").control(Input::new(&self.site)))
                .child(
                    field()
                        .control(Input::new(&self.note).accessibility_label("你的备注"))
                        .label("备注"),
                )
                .child(
                    field()
                        .label("页边距")
                        .control(Input::new(&self.first))
                        .control(Input::new(&self.second)),
                )
                .child(
                    field()
                        .horizontal()
                        .label("无线网络")
                        .control(Switch::new("wifi")),
                )
        }
    }

    #[gpui_kit::test]
    async fn a_label_names_the_control_it_is_for(cx: &mut TestAppContext) {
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
                            size(px(640.), px(640.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| {
                        cx.new(|cx| Form {
                            site: cx.new(|cx| InputState::new(window, cx)),
                            note: cx.new(|cx| InputState::new(window, cx)),
                            first: cx.new(|cx| InputState::new(window, cx)),
                            second: cx.new(|cx| InputState::new(window, cx)),
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            assert_eq!(window.find_by_label("地址").role(), Some(Role::TextInput));
            // A name of its own stays, whichever came first.
            assert_eq!(
                window.find_by_label("你的备注").role(),
                Some(Role::TextInput)
            );
            assert!(window.try_find_by_label("备注").is_none());
            // The first control only, as a label on the web.
            assert_eq!(window.find_all_by_label("页边距").len(), 1);
            assert_eq!(window.find_by_label("无线网络").role(), Some(Role::Switch));
        })
        .expect("window is open");
    }
}

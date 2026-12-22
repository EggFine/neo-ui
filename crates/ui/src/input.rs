// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The text field of one line (`input.tsx`, and `input-group.tsx` when it
//! has something before or after the text) and of several (`textarea.tsx`),
//! with smooth `FAST` (`120ms ease_out_quint`) hover & focus border transitions.
//!
//! The text itself is held by the kit's states, made before the field is
//! drawn and kept by the view: [`InputState`] for one line ([`Input`],
//! [`SearchField`]) and [`TextareaState`] for several ([`Textarea`]). A view
//! subscribes to a state for its [`InputEvent`]s.

pub use gpui_kit::base::input::{
    InputEditorStyle, InputEvent, InputState, Position, TextareaState,
};

pub use crate::search_field::SearchField;

use gpui_kit::assets::IconName;
use gpui_kit::base::input::{InputAccessibility, InputPresentation};
use gpui_kit::base::{
    Button as BaseButton, Input as BaseInput, InputBase, RoleOverride, Textarea as BaseTextarea,
};
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CONTROL, CONTROL_SM, FAST, radius_control_sm, radius_lg, radius_sm};
use rust_i18n::t;

use crate::focus::field_focus;
use crate::motion::transition_color;

/// What a field tells assistive technology: a text field of `role` (a
/// password field when its text is hidden), named by `said`, else by its
/// placeholder, which it also gives as the hint it is. The field that has the
/// focus says this, not the frame drawn round it, so that what a reader
/// announces is what the typing goes into.
pub(crate) fn field_accessibility(
    presentation: &InputPresentation,
    role: Role,
    said: Option<SharedString>,
) -> InputAccessibility {
    let placeholder = Some(presentation.placeholder().clone()).filter(|hint| !hint.is_empty());
    // A placeholder drawn from a mask, such as "(___) ___-____", names nothing.
    let from_mask =
        placeholder.is_some() && presentation.mask_placeholder() == placeholder.as_deref();
    let said = said.or_else(|| placeholder.clone().filter(|_| !from_mask));
    let role = if presentation.is_masked() {
        Role::PasswordInput
    } else {
        role
    };
    InputAccessibility::new(Some(role))
        .with_label(said)
        .with_placeholder(placeholder)
}

/// The frame both fields share, and the prompt box: a rounded outline that
/// smoothly transitions its border between rest, hover, and focus.
pub(crate) fn frame(id: ElementId, focused: bool, window: &mut Window, cx: &mut App) -> InputBase {
    let hovered_state = window.use_keyed_state((id.clone(), "hover"), cx, |_, _| false);
    let is_hovered = *hovered_state.read(cx);

    let theme = cx.theme();
    let dark = theme.is_dark();
    let (foreground, input_edge, line) = (theme.foreground, theme.input, theme.ring);

    let border_target = if focused {
        line
    } else if is_hovered {
        foreground.opacity(if dark { 0.28 } else { 0.22 })
    } else {
        input_edge
    };
    let border_col = transition_color((id.clone(), "border"), border_target, FAST, window, cx);

    InputBase::new(id)
        .focused(focused)
        .w_full()
        .min_w_0()
        .flex()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(border_col)
        .when(dark, |this| this.bg(input_edge.opacity(0.3)))
        .px_3()
        .text_size(BODY)
        .line_height(relative(1.45))
        .text_color(foreground)
        .on_hover(move |hovered, _, cx| {
            hovered_state.update(cx, |h, cx| {
                if *h != *hovered {
                    *h = *hovered;
                    cx.notify();
                }
            });
        })
}

/// A field for one line of text.
#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    small: bool,
    /// No frame: the text alone, in the style of what holds it.
    plain: bool,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    cleanable: bool,
    /// What assistive technology calls it, when not its placeholder.
    said: Option<SharedString>,
    style: StyleRefinement,
}

impl Input {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            small: false,
            plain: false,
            prefix: None,
            suffix: None,
            cleanable: false,
            said: None,
            style: StyleRefinement::default(),
        }
    }

    /// The name a screen reader gives the field. Without it the field is
    /// named by its placeholder: give one when it has none, or when the label
    /// over it says what the placeholder does not, as in a form.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// No frame round it: no edge, ground, room at its sides or height of
    /// its own, and no focus ring. The text takes its size, colour and font
    /// from what holds it. For text edited in place inside something that
    /// is its frame already, such as a cell or a header on a page.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// Something before the text, in the quiet colour: the glass of a search field.
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix = Some(prefix.into_any_element());
        self
    }

    /// Something after the text.
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    /// A cross at the end, while there is text, that takes it all away.
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }
}

impl crate::FieldControl for Input {
    fn label_from_field(mut self, label: SharedString) -> Self {
        self.said.get_or_insert(label);
        self
    }
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focused, filled) = {
            let state = self.state.read(cx);
            (
                state.focus_handle(cx).is_focused(window),
                !state.value().is_empty(),
            )
        };
        let said = self.said;
        self.state.update(cx, |state, _| {
            let accessibility = field_accessibility(&state.presentation(), Role::TextInput, said);
            state.set_accessibility(accessibility);
        });
        let theme = cx.theme();
        let (quiet, foreground, wash) = (theme.muted_foreground, theme.foreground, theme.muted);
        let entity = self.state.entity_id().as_u64();
        let clear = (self.cleanable && filled).then(|| {
            let state = self.state.clone();
            BaseButton::new(ElementId::NamedInteger("clear-field".into(), entity))
                .accessibility_label(SharedString::from(t!("a11y.clear_text").into_owned()))
                .focusable(false)
                .size(rems(1.25))
                .flex_shrink_0()
                .rounded(radius_sm(cx))
                .text_color(quiet)
                .cursor_pointer()
                .hover(move |style| style.bg(wash).text_color(foreground))
                .child(Icon::new(IconName::X).size(rems(0.875)))
                .on_click(move |_, window, cx| {
                    state.update(cx, |state, cx| {
                        state.clean(window, cx);
                        state.focus(window, cx);
                    });
                })
        });
        let small_radius = radius_control_sm(cx);
        let state_for_prefix = self.state.clone();
        let id = ElementId::NamedInteger("field".into(), entity);
        let plain = self.plain;
        let framed = if plain {
            InputBase::new(id)
                .focused(focused)
                .w_full()
                .min_w_0()
                .flex()
        } else {
            frame(id, focused, window, cx)
                .h(if self.small { CONTROL_SM } else { CONTROL })
                .when(self.small, |this| {
                    this.rounded(small_radius).px(rems(0.625))
                })
        };
        let mut field = framed
            // The text inside speaks for the field; the frame says nothing of its own.
            .role(RoleOverride::Presentational)
            .items_center()
            .gap_2()
            .children(self.prefix.map(move |prefix| {
                div()
                    .flex()
                    .flex_shrink_0()
                    .cursor_text()
                    .text_color(quiet)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        state_for_prefix.update(cx, |s, cx| s.focus(window, cx));
                    })
                    .child(prefix)
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .child(BaseInput::new(&self.state)),
            )
            .children(clear)
            .children(self.suffix);
        // A border the app coloured keeps its colour with the focus.
        let edge = self.style.border_color;
        field.style().refine(&self.style);
        if plain {
            return field;
        }
        let key = ElementId::NamedInteger("field-focus".into(), entity);
        field_focus(field, key, focused, edge, window, cx)
    }
}

/// A field for several lines of text.
#[derive(IntoElement)]
pub struct Textarea {
    state: Entity<TextareaState>,
    /// What assistive technology calls it, when not its placeholder.
    said: Option<SharedString>,
    style: StyleRefinement,
}

impl Textarea {
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            said: None,
            style: StyleRefinement::default(),
        }
    }

    /// The name a screen reader gives the field. Without it the field is
    /// named by its placeholder: give one when it has none, or when the label
    /// over it says what the placeholder does not, as in a form.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }
}

impl crate::FieldControl for Textarea {
    fn label_from_field(mut self, label: SharedString) -> Self {
        self.said.get_or_insert(label);
        self
    }
}

impl Styled for Textarea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let said = self.said;
        self.state.update(cx, |state, _| {
            let accessibility =
                field_accessibility(&state.presentation(), Role::MultilineTextInput, said);
            state.set_accessibility(accessibility);
        });
        let id = ElementId::NamedInteger("lines".into(), self.state.entity_id().as_u64());
        let key = (id.clone(), "focus");
        let mut field = frame(id, focused, window, cx)
            .role(RoleOverride::Presentational)
            .min_h(rems(5.))
            .py_2()
            .child(BaseTextarea::new(&self.state));
        // A border the app coloured keeps its colour with the focus.
        let edge = self.style.border_color;
        field.style().refine(&self.style);
        field_focus(field, key, focused, edge, window, cx)
    }
}

#[cfg(test)]
mod names {
    use gpui_kit::base::input::{InputState, TextareaState};
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, ElementId, Entity, IntoElement, ParentElement, Render, Role,
        Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Input, Textarea};

    struct Fields {
        name: Entity<InputState>,
        secret: Entity<InputState>,
        site: Entity<InputState>,
        notes: Entity<TextareaState>,
    }

    impl Fields {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                name: cx.new(|cx| InputState::new(window, cx).placeholder("你的名字")),
                secret: cx.new(|cx| {
                    InputState::new(window, cx)
                        .masked(true)
                        .default_value("hunter2")
                }),
                site: cx.new(|cx| InputState::new(window, cx).default_value("neo-ui.dev")),
                notes: cx.new(|cx| TextareaState::new(window, cx).placeholder("写点什么…")),
            }
        }
    }

    impl Render for Fields {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(Input::new(&self.name))
                .child(Input::new(&self.secret))
                .child(
                    Input::new(&self.site)
                        .accessibility_label("网址")
                        .cleanable(true),
                )
                .child(Textarea::new(&self.notes).accessibility_label("备注"))
        }
    }

    fn field(state: &Entity<InputState>) -> ElementId {
        ElementId::NamedInteger("field".into(), state.entity_id().as_u64())
    }

    #[gpui_kit::test]
    async fn a_field_says_what_it_is_for_and_what_it_holds(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, fields) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(480.), px(480.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| cx.new(|cx| Fields::new(window, cx)),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let (name, secret, site, notes) = {
                let fields = fields.read(cx);
                (
                    fields.name.clone(),
                    fields.secret.clone(),
                    fields.site.clone(),
                    fields.notes.clone(),
                )
            };

            // Named by its placeholder, which it also gives as the hint it is.
            let named = window.find_by_label("你的名字");
            assert_eq!(named.role(), Some(Role::TextInput));
            assert_eq!(named.placeholder(), Some("你的名字"));
            // The frame round it says nothing: one field, said once.
            assert_eq!(window.find(field(&name)).role(), None);

            // Hidden text is a password, and what is in it is not read out.
            let hidden = window.find_all_by_role(Role::PasswordInput);
            assert_eq!(hidden.len(), 1);
            assert_eq!(hidden[0].label(), None);
            assert_eq!(hidden[0].value(), None);
            assert_eq!(window.find(field(&secret)).role(), None);

            // A name given outright, and the text there is.
            let site_field = window.find_by_label("网址");
            assert_eq!(site_field.role(), Some(Role::TextInput));
            assert_eq!(site_field.value(), Some("neo-ui.dev"));
            let clear = window.find(ElementId::NamedInteger(
                "clear-field".into(),
                site.entity_id().as_u64(),
            ));
            assert_eq!(
                clear.label(),
                Some(rust_i18n::t!("a11y.clear_text").as_ref())
            );

            let lines = window.find_by_label("备注");
            assert_eq!(lines.role(), Some(Role::MultilineTextInput));
            assert_eq!(lines.placeholder(), Some("写点什么…"));
            let frame = ElementId::NamedInteger("lines".into(), notes.entity_id().as_u64());
            assert_eq!(window.find(frame).role(), None);
        })
        .expect("window is open");
    }
}

#[cfg(test)]
mod plain {
    use gpui_kit::base::input::InputState;
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, ElementId, Entity, IntoElement, ParentElement, Render, Role,
        Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Input;

    struct Both {
        framed: Entity<InputState>,
        plain: Entity<InputState>,
    }

    impl Render for Both {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(Input::new(&self.framed))
                // A header on a page, drawn by the page.
                .child(
                    div()
                        .w(px(200.))
                        .text_size(px(12.))
                        .child(Input::new(&self.plain).plain()),
                )
        }
    }

    fn field(state: &Entity<InputState>) -> ElementId {
        ElementId::NamedInteger("field".into(), state.entity_id().as_u64())
    }

    #[gpui_kit::test]
    async fn a_plain_field_has_no_frame_but_says_the_same(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, both) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(400.), px(300.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| {
                        cx.new(|cx| Both {
                            framed: cx.new(|cx| InputState::new(window, cx).placeholder("名字")),
                            plain: cx.new(|cx| InputState::new(window, cx).placeholder("页眉")),
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let (framed, plain) = {
                let both = both.read(cx);
                (both.framed.clone(), both.plain.clone())
            };
            let framed = window.find(field(&framed)).bounds();
            let plain = window.find(field(&plain)).bounds();
            let control = window.rem_size() * neo_look::CONTROL.0;
            assert!((framed.size.height - control).abs() < px(1.), "{framed:?}");
            // As tall as its line of text, and as wide as what holds it.
            assert!(plain.size.height < framed.size.height, "{plain:?}");
            assert_eq!(plain.size.width, px(200.));
            // Named the same way, by its placeholder.
            let named = window.find_by_label("页眉");
            assert_eq!(named.role(), Some(Role::TextInput));
            assert_eq!(named.placeholder(), Some("页眉"));
        })
        .expect("window is open");
    }
}

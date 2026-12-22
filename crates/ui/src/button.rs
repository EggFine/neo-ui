// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The button (`button.tsx`), with `FAST` (`120ms ease_out_quint`) hover,
//! active, and selected color micro-transitions (`0` idle frames at rest).

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::Button as BaseButton;
use gpui_kit::component::{ActiveTheme as _, Icon, Selectable};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    BODY, CAPTION, CONTROL, CONTROL_2XS, CONTROL_LG, CONTROL_SM, CONTROL_XS, FAST,
    radius_control_sm, radius_control_xs, radius_lg,
};

use crate::focus::{Ring, focus_ring};
use crate::motion::transition_color;
use crate::{Spinner, Tooltip, keyboard_focus, mixed};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Primary,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    /// Filled with the red itself: the one press that cannot be taken back.
    Danger,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Size {
    /// A ribbon row's height.
    Compact,
    Xs,
    Sm,
    Default,
    Lg,
}

#[derive(Clone, Copy, Default)]
struct ButtonInteraction {
    hovered: bool,
    pressed: bool,
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The little arrow that says a button opens something: [`Button::caret`],
/// and a ribbon button's.
pub(crate) fn caret() -> Icon {
    Icon::new(IconName::ChevronDown)
        .size(rems(0.75))
        .flex_shrink_0()
}

/// A button. Filled and quiet looks, four sizes, a label, an icon before it,
/// or an icon alone.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    /// The kit's button, kept from the start so that what is asked of this
    /// one as an element (a listener, a menu hung on it) lands on it.
    base: BaseButton,
    look: Look,
    size: Size,
    label: Option<SharedString>,
    icon: Option<Icon>,
    disabled: bool,
    loading: bool,
    selected: bool,
    tooltip: Option<SharedString>,
    /// What assistive technology calls it, when not its label or tooltip.
    said: Option<SharedString>,
    /// Whether what it shows and hides is shown, for a button that does.
    expanded: Option<bool>,
    on_click: Option<ClickHandler>,
    /// Takes the focus once, when it first appears.
    autofocus: bool,
    /// The arrow at the end: it opens something.
    caret: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            base: BaseButton::new(id.clone()),
            id,
            look: Look::Outline,
            size: Size::Default,
            label: None,
            icon: None,
            disabled: false,
            loading: false,
            selected: false,
            tooltip: None,
            said: None,
            expanded: None,
            on_click: None,
            autofocus: false,
            caret: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The one thing most worth doing where it stands.
    pub fn primary(mut self) -> Self {
        self.look = Look::Primary;
        self
    }

    pub fn outline(mut self) -> Self {
        self.look = Look::Outline;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.look = Look::Secondary;
        self
    }

    /// No fill until it is pointed at.
    pub fn ghost(mut self) -> Self {
        self.look = Look::Ghost;
        self
    }

    /// For what removes something: red on a wash of red.
    pub fn danger(mut self) -> Self {
        self.look = Look::Destructive;
        self
    }

    /// For the last press before something is gone for good: white on red.
    pub fn danger_filled(mut self) -> Self {
        self.look = Look::Danger;
        self
    }

    /// Shorter than `xsmall`, for rows stacked three high, such as a ribbon
    /// group's ([`crate::ribbon::ribbon_rows`]).
    pub fn compact(mut self) -> Self {
        self.size = Size::Compact;
        self
    }

    pub fn xsmall(mut self) -> Self {
        self.size = Size::Xs;
        self
    }

    pub fn small(mut self) -> Self {
        self.size = Size::Sm;
        self
    }

    pub fn large(mut self) -> Self {
        self.size = Size::Lg;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// An icon before the label, or by itself. It takes the size that goes
    /// with the button's.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Takes the focus once, when it first appears: the answer a dialog
    /// gives to `Enter`. A dialog otherwise starts on its first control,
    /// which is usually the way out. A disabled button does not take it.
    pub fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }

    /// At work on what it was pressed for: it turns, and cannot be pressed.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The one of several that is chosen, or the one whose menu is open.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// The name a screen reader gives the button. Without it the button is
    /// named by its label, or, with an icon alone, by its tooltip: give one
    /// when neither says what it does, or when the tooltip carries more than
    /// a name, such as its shortcut.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// Says to a screen reader that the button shows and hides something,
    /// such as the section under it, and whether that is shown now. The
    /// reader's own expand and collapse then press it as a click does: a
    /// button said to open something is not pressed by the reader any other
    /// way.
    pub fn accessibility_expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// The arrow at the end, after the label, that says it opens a menu
    /// (`.dropdown_menu(...)`) or a popover rather than doing something
    /// itself: the look of a ribbon button that opens one.
    pub fn caret(mut self) -> Self {
        self.caret = true;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// So that a popover or a menu can hold it as its trigger.
impl Selectable for Button {
    fn selected(self, selected: bool) -> Self {
        Button::selected(self, selected)
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl InteractiveElement for Button {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

/// Its accessibility properties beyond its name, such as `aria_selected`.
impl StatefulInteractiveElement for Button {}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (focus, ringed) = keyboard_focus(&self.id, window, cx);
        if self.autofocus {
            // Read on every frame, disabled or not: state not read in a frame
            // is dropped, and a button that was disabled for a moment (Save
            // while a name is empty) would take the focus again from the
            // field being typed in.
            let taken =
                window.use_keyed_state((self.id.clone(), "neo-button-autofocus"), cx, |_, _| false);
            if !self.disabled && !*taken.read(cx) {
                taken.update(cx, |taken, _| *taken = true);
                // After this frame: a dialog moves the focus to its first
                // control once its own frame is drawn, and this comes after.
                let focus = focus.clone();
                window.defer(cx, move |window, cx| focus.focus(window, cx));
            }
        }
        let theme = cx.theme();
        let dark = theme.is_dark();
        let (height, pad, gap, icon_size) = match self.size {
            Size::Compact => (CONTROL_2XS, 0.5, 0.25, 0.875),
            Size::Xs => (CONTROL_XS, 0.625, 0.25, 0.875),
            Size::Sm => (CONTROL_SM, 0.75, 0.375, 1.),
            Size::Default => (CONTROL, 0.875, 0.5, 1.),
            Size::Lg => (CONTROL_LG, 1., 0.5, 1.),
        };
        let radius = match self.size {
            Size::Compact | Size::Xs => radius_control_xs(cx),
            Size::Sm => radius_control_sm(cx),
            Size::Default | Size::Lg => radius_lg(cx),
        };
        let (foreground, muted, background) = (theme.foreground, theme.muted, theme.background);
        let pressed_muted = mixed(foreground, 0.06, muted);
        let clear = gpui_kit::transparent_black();

        let (fill, fill_hover, fill_active, text, border, border_hover) = match self.look {
            Look::Primary => (
                theme.primary,
                theme.primary_hover,
                theme.primary_active,
                theme.primary_foreground,
                clear,
                clear,
            ),
            Look::Outline if dark => (
                theme.input.opacity(0.3),
                theme.input.opacity(0.5),
                theme.input.opacity(0.7),
                foreground,
                theme.input,
                theme.input,
            ),
            Look::Outline => (
                background,
                muted,
                pressed_muted,
                foreground,
                theme.border,
                mixed(foreground, 0.18, background),
            ),
            Look::Secondary => (
                theme.secondary,
                mixed(foreground, 0.05, theme.secondary),
                mixed(foreground, 0.09, theme.secondary),
                theme.secondary_foreground,
                clear,
                clear,
            ),
            Look::Ghost if dark => (
                clear,
                muted.opacity(0.5),
                muted.opacity(0.7),
                foreground,
                clear,
                clear,
            ),
            Look::Ghost => (clear, muted, pressed_muted, foreground, clear, clear),
            Look::Destructive => {
                let (rest, hover, active) = if dark { (0.2, 0.3, 0.4) } else { (0.1, 0.2, 0.25) };
                (
                    theme.danger.opacity(rest),
                    theme.danger.opacity(hover),
                    theme.danger.opacity(active),
                    theme.danger,
                    clear,
                    clear,
                )
            }
            Look::Danger => (
                theme.danger,
                theme.danger_hover,
                theme.danger_active,
                theme.danger_foreground,
                clear,
                clear,
            ),
        };

        let is_disabled = self.disabled || self.loading;
        let ix_state = window.use_keyed_state((self.id.clone(), "ix"), cx, |_, _| {
            ButtonInteraction::default()
        });
        let snap = *ix_state.read(cx);

        let (target_bg, target_border) = if is_disabled {
            (fill, border)
        } else if snap.pressed {
            (fill_active, border_hover)
        } else if self.selected || snap.hovered {
            (fill_hover, border_hover)
        } else {
            (fill, border)
        };

        let animated_bg = transition_color((self.id.clone(), "bg"), target_bg, FAST, window, cx);
        let animated_border =
            transition_color((self.id.clone(), "bd"), target_border, FAST, window, cx);

        let icon_alone = self.label.is_none() && self.children.is_empty() && !self.caret;
        let said = self.said.or_else(|| self.label.clone()).or_else(|| self.tooltip.clone());
        let leading = if self.loading {
            let spinner = Spinner::new((self.id.clone(), "spinner"));
            Some(spinner.small().color(text).into_any_element())
        } else {
            self.icon
                .map(|icon| icon.size(rems(icon_size)).flex_shrink_0().into_any_element())
        };

        let ix_hover = ix_state.clone();
        let ix_down = ix_state.clone();
        let ix_up = ix_state;

        let width_constrained =
            self.style.size.width.is_some() || self.style.max_size.width.is_some();
        let label_el = self.label.map(|label| {
            if width_constrained {
                div().min_w_0().truncate().child(label).into_any_element()
            } else {
                label.into_any_element()
            }
        });

        let mut button = self
            .base
            .track_focus(&focus)
            .when_some(said, |this, said| this.accessibility_label(said))
            .when_some(self.expanded, |this, expanded| this.aria_expanded(expanded))
            .h(height)
            .flex_shrink_0()
            .gap(rems(gap))
            .rounded(radius)
            .border_1()
            .border_color(animated_border)
            .bg(animated_bg)
            .text_color(text)
            .text_size(if matches!(self.size, Size::Compact | Size::Xs) {
                CAPTION
            } else {
                BODY
            })
            // Override `gpui-base`'s `line_height(relative(1.))`: with `overflow_hidden()`
            // (`.truncate()`) children, `1.0x` slices off DirectWrite Latin/CJK descenders
            // (`g`, `y`, `p`, `q`, `j`) whose `ascent + descent` reaches ~1.45× `font_size`.
            .line_height(relative(1.45))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .cursor_pointer()
            .map(|this| {
                if icon_alone {
                    this.w(height)
                } else {
                    this.px(rems(pad))
                }
            })
            .on_hover(move |hovered, _, cx| {
                ix_hover.update(cx, |s, cx| {
                    let next = *hovered;
                    let changed = s.hovered != next || (!next && s.pressed);
                    s.hovered = next;
                    if !next {
                        s.pressed = false;
                    }
                    if changed && !is_disabled {
                        cx.notify();
                    }
                });
            })
            .when(!is_disabled, move |this| {
                this.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    ix_down.update(cx, |s, cx| {
                        if !s.pressed {
                            s.pressed = true;
                            cx.notify();
                        }
                    });
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    ix_up.update(cx, |s, cx| {
                        if s.pressed {
                            s.pressed = false;
                            cx.notify();
                        }
                    });
                })
            })
            .styles(|styles| styles.disabled(|style| style.opacity(0.5).cursor_default()))
            .selected(self.selected)
            .disabled(is_disabled)
            .children(leading)
            .children(label_el)
            .children(self.children)
            .when(self.caret, |button| button.child(caret()));

        button.style().refine(&self.style);
        if ringed {
            // An outline button's own border is the ring, as a field's is;
            // any other has none, so its ring stands off its fill.
            let ring = if matches!(self.look, Look::Outline) {
                Ring::Edge
            } else {
                Ring::Outside
            };
            button = focus_ring(button, ring, window, cx);
        }
        if let Some(tooltip) = self.tooltip {
            button = button.tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx));
        }
        if let (Some(on_click), Some(expanded), false) =
            (&self.on_click, self.expanded, is_disabled)
        {
            let on_click = on_click.clone();
            let action = if expanded {
                AccessibleAction::Collapse
            } else {
                AccessibleAction::Expand
            };
            button = button.on_a11y_action(action, move |_, window, cx| {
                on_click(
                    &ClickEvent::Keyboard(KeyboardClickEvent::default()),
                    window,
                    cx,
                )
            });
        }
        match self.on_click {
            Some(on_click) => button.on_click(move |event, window, cx| on_click(event, window, cx)),
            None => button,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui_kit::assets::IconName;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, ElementId, IntoElement, ParentElement,
        Render, Role, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Button;
    use crate::ui_text;

    struct Buttons;

    impl Render for Buttons {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("save")
                        .primary()
                        .label("保存")
                        .tooltip("保存 (Ctrl+S)"),
                )
                .child(
                    Button::new("bold")
                        .ghost()
                        .icon(IconName::X)
                        .tooltip("加粗"),
                )
                .child(
                    Button::new("close")
                        .ghost()
                        .icon(IconName::X)
                        .tooltip("关闭 (Esc)")
                        .accessibility_label("关闭"),
                )
                .child(Button::new("bare").ghost().icon(IconName::X))
                .child(Button::new("busy").label("保存").loading(true))
                .child(
                    Button::new("advanced")
                        .ghost()
                        .label("高级选项")
                        .accessibility_expanded(true)
                        .on_click(|_, _, _| {}),
                )
        }
    }

    async fn open(cx: &mut TestAppContext) -> AnyWindowHandle {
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
                            size(px(640.), px(240.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Buttons),
                )
            })
            .await
            .expect("open test window");
        window
    }

    #[gpui_kit::test]
    async fn a_button_is_named_by_its_label_then_its_tooltip(cx: &mut TestAppContext) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            // The label, not the tooltip that adds the shortcut.
            assert_eq!(window.find("save").label(), Some("保存"));
            // An icon alone is named by its tooltip.
            assert_eq!(window.find("bold").label(), Some("加粗"));
            // A name given outright wins over both.
            assert_eq!(window.find("close").label(), Some("关闭"));
            // With nothing to go by, it has no name: there is none to make up.
            assert_eq!(window.find("bare").label(), None);
            // One that opens something says whether it is open; the rest say nothing of it.
            assert_eq!(window.find("advanced").expanded(), Some(true));
            assert_eq!(window.find("save").expanded(), None);
        })
        .expect("window is open");
    }

    /// Its tooltip and the spinner of a button at work are neo-ui's own.
    #[gpui_kit::test]
    async fn its_tooltip_and_spinner_are_neo_uis(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let spinner = window.find(ElementId::from((ElementId::from("busy"), "spinner")));
            assert_eq!(spinner.role(), Some(Role::ProgressIndicator));
            assert_eq!(spinner.label(), Some(ui_text!("spinner.loading").as_ref()));
            window.hover("bold", cx);
        })
        .expect("window is open");
        cx.executor().advance_clock(Duration::from_millis(600));
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
        cx.update_window(window, |_, window, _| {
            let note = window.find("neo-tooltip");
            assert_eq!(note.role(), Some(Role::Tooltip));
            assert_eq!(note.label(), Some("加粗"));
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which may glob-import GPUI's `test` attribute.
#[cfg(test)]
mod autofocus {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement,
        Render, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Button;

    /// A field and a Save button that takes the focus when it appears.
    struct Form {
        disabled: bool,
        field: FocusHandle,
    }

    impl Render for Form {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(div().id("field").track_focus(&self.field).size_8())
                .child(
                    Button::new("save")
                        .label("保存")
                        .autofocus(true)
                        .disabled(self.disabled),
                )
        }
    }

    #[gpui_kit::test]
    async fn it_takes_the_focus_once_even_across_being_disabled(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, form) = cx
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
                    |_, cx| {
                        cx.new(|cx| Form {
                            disabled: false,
                            field: cx.focus_handle(),
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        let frame = |cx: &mut TestAppContext| {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        };
        frame(cx);
        frame(cx);
        cx.update_window(window, |_, window, _| {
            assert_eq!(
                window.find("save").focused(),
                Some(true),
                "it took the focus"
            );
        })
        .expect("window is open");

        // The user moves on to the field; Save is disabled for a while, then
        // enabled again as they type.
        cx.update_window(window, |_, window, cx| {
            let field = form.read(cx).field.clone();
            window.focus(&field, cx);
        })
        .expect("window is open");
        for disabled in [true, false] {
            cx.update(|cx| {
                form.update(cx, |form, cx| {
                    form.disabled = disabled;
                    cx.notify();
                })
            });
            frame(cx);
            frame(cx);
        }
        cx.update_window(window, |_, window, cx| {
            assert!(
                form.read(cx).field.is_focused(window),
                "the field keeps the focus"
            );
        })
        .expect("window is open");
    }
}

#[cfg(test)]
mod carets {
    use gpui_kit::assets::IconName;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, TestAppContext,
        Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Button;

    struct Triggers;

    impl Render for Triggers {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .child(Button::new("sort").label("排序"))
                .child(Button::new("sort-menu").label("排序").caret())
                .child(
                    Button::new("view")
                        .icon(IconName::LayoutGrid)
                        .tooltip("视图"),
                )
                .child(
                    Button::new("view-menu")
                        .icon(IconName::LayoutGrid)
                        .tooltip("视图")
                        .caret(),
                )
        }
    }

    #[gpui_kit::test]
    async fn a_caret_comes_after_the_label_and_widens_an_icon_button(cx: &mut TestAppContext) {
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
                            size(px(400.), px(300.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Triggers),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let (sort, sort_menu) = (window.find("sort"), window.find("sort-menu"));
            assert!(sort_menu.bounds().size.width > sort.bounds().size.width);
            assert_eq!(sort_menu.bounds().size.height, sort.bounds().size.height);
            // It names nothing: the button is still called by its label.
            assert_eq!(sort_menu.label(), Some("排序"));

            // An icon alone is square; with the arrow it is not.
            let (view, view_menu) = (
                window.find("view").bounds(),
                window.find("view-menu").bounds(),
            );
            assert_eq!(view.size.width, view.size.height);
            assert!(view_menu.size.width > view.size.width);
            assert_eq!(window.find("view-menu").label(), Some("视图"));
        })
        .expect("window is open");
    }
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared parameterized release-channel capsule pill (`ChannelPill`) and
//! informational community-notice popover (`render_channel_popover`), for a
//! channel such as `Beta` / `内测` or `Canary`.

use std::rc::Rc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::Button as BaseButton;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, Selectable, ThemeStyled as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::TypeScale as _;

use super::{NeoChromeCallback, hover_progress, track_hover};
use crate::{Button, Popover, Tooltip, separator};

/// Callback invoked when a controlled channel popover opens or closes.
pub type NeoChannelOpenChangeCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Optional custom footer builder rendered beneath a divider inside
/// [`render_channel_popover`].
pub type NeoChannelFooterBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Parameterized interactive capsule trigger for titlebar release-channel
/// popovers (NCL `Beta` / `内测` and NSL `Canary`).
///
/// Implements [`Selectable`] so a [`Popover`] it opens shows its open state
/// on the pill.
#[derive(IntoElement)]
pub struct ChannelPill {
    id: ElementId,
    base: BaseButton,
    label: SharedString,
    aria_label: SharedString,
    tooltip: Option<SharedString>,
    open: bool,
}

impl ChannelPill {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        aria_label: impl Into<SharedString>,
    ) -> Self {
        let id = id.into();
        Self {
            base: BaseButton::new(id.clone()),
            id,
            label: label.into(),
            aria_label: aria_label.into(),
            tooltip: None,
            open: false,
        }
    }

    /// Optional hover tooltip displayed while the popover is closed.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        let value: SharedString = tooltip.into();
        if !value.trim().is_empty() {
            self.tooltip = Some(value);
        }
        self
    }

    /// Marks the pill as currently expanded (holding its open surface alpha
    /// and suppressing any hover tooltip).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Returns whether the pill is currently in its expanded state.
    pub fn is_open(&self) -> bool {
        self.open
    }
}

impl Selectable for ChannelPill {
    fn selected(self, selected: bool) -> Self {
        self.open(selected)
    }

    fn is_selected(&self) -> bool {
        self.is_open()
    }
}

impl InteractiveElement for ChannelPill {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl RenderOnce for ChannelPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
        let (hover_t, hovered) = hover_progress(&self.id, window, cx);
        let primary = cx.theme().primary;
        let alpha = if self.open {
            0.25
        } else {
            0.15 + 0.10 * hover_t
        };
        let active_bg = primary.opacity(0.25);

        let button = track_hover(
            self.base
                .track_focus(&focus)
                .accessibility_label(self.aria_label)
                .selected(self.open)
                .relative()
                .h(rems(1.25))
                .px_2()
                .flex_shrink_0()
                .rounded_full()
                .bg(primary.opacity(alpha))
                .text_caption()
                .line_height(relative(1.45))
                .font_medium()
                .text_color(primary)
                .whitespace_nowrap()
                .cursor_pointer()
                .active(move |style| style.bg(active_bg))
                .child(self.label),
            hovered,
        );

        let styled = if ringed {
            button.focus_ring_style(window, cx)
        } else {
            button
        };

        if let Some(tip) = self.tooltip.filter(|_| !self.open) {
            styled
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .into_any_element()
        } else {
            styled.into_any_element()
        }
    }
}

/// Configuration for [`render_channel_popover`], covering both NCL's `Beta`
/// notice popover and NSL's `Canary` preview popover.
#[allow(deprecated)]
pub struct ChannelPopoverProps {
    pub id_prefix: &'static str,
    pub badge_label: SharedString,
    pub aria_label: SharedString,
    pub tooltip: Option<SharedString>,
    pub title: SharedString,
    pub body: SharedString,
    pub width: Rems,
    pub open: Option<bool>,
    pub on_open_change: Option<NeoChannelOpenChangeCallback>,
    pub show_copied_label: bool,
    pub on_copy_notify: Option<NeoChromeCallback>,
    pub footer: Option<NeoChannelFooterBuilder>,
    /// Contacts listed with copy buttons under the description.
    pub contacts: Vec<crate::settings::about::NeoContact>,
}

#[allow(deprecated)]
impl ChannelPopoverProps {
    pub fn new(
        id_prefix: &'static str,
        badge_label: impl Into<SharedString>,
        aria_label: impl Into<SharedString>,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            id_prefix,
            badge_label: badge_label.into(),
            aria_label: aria_label.into(),
            tooltip: None,
            title: title.into(),
            body: body.into(),
            width: rems(18.0),
            open: None,
            on_open_change: None,
            show_copied_label: false,
            on_copy_notify: None,
            footer: None,
            contacts: Vec::new(),
        }
    }

    /// Contacts listed with copy buttons under the description.
    pub fn contacts(mut self, contacts: Vec<crate::settings::about::NeoContact>) -> Self {
        self.contacts = contacts;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        let value: SharedString = tooltip.into();
        if !value.trim().is_empty() {
            self.tooltip = Some(value);
        }
        self
    }

    pub fn width(mut self, width: Rems) -> Self {
        self.width = width;
        self
    }

    /// Enables controlled popover open state (used when footer actions need to
    /// close the popover programmatically).
    pub fn controlled_open(
        mut self,
        open: bool,
        on_open_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open = Some(open);
        self.on_open_change = Some(Rc::new(on_open_change));
        self
    }

    /// Shows the localized "Copied" text next to the check icon after copying a
    /// community contact row.
    pub fn show_copied_label(mut self, show: bool) -> Self {
        self.show_copied_label = show;
        self
    }

    /// Optional callback invoked when copy feedback state changes so the parent
    /// view can repaint immediately.
    pub fn on_copy_notify(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy_notify = Some(Rc::new(f));
        self
    }

    /// Optional footer element rendered beneath a horizontal divider.
    pub fn footer(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.footer = Some(Rc::new(f));
        self
    }
}

/// Renders a complete titlebar release-channel [`Popover`] anchored to a
/// [`ChannelPill`], including title, description, one-click copy rows for the
/// host's contacts (`1600ms` reset), and an optional footer slot.
#[allow(deprecated)]
pub fn render_channel_popover(props: ChannelPopoverProps) -> impl IntoElement + use<> {
    let prefix = props.id_prefix;
    let mut trigger = ChannelPill::new(
        ElementId::Name(format!("{prefix}-pill").into()),
        props.badge_label,
        props.aria_label,
    );
    if let Some(tip) = props.tooltip {
        trigger = trigger.tooltip(tip);
    }
    if let Some(is_open) = props.open {
        trigger = trigger.open(is_open);
    }

    let title = props.title;
    let body = props.body;
    let show_copied_label = props.show_copied_label;
    let on_copy_notify = props.on_copy_notify;
    let footer = props.footer;
    let contact_list = props.contacts;

    Popover::new(ElementId::Name(format!("{prefix}-popover").into()))
        .anchor(Anchor::TopLeft)
        .w(props.width)
        .p(rems(0.875))
        .when_some(props.open, |pop, is_open| pop.open(is_open))
        .when_some(props.on_open_change, |pop, cb| {
            pop.on_open_change(move |open: &bool, window, cx| cb(*open, window, cx))
        })
        .trigger(trigger)
        .content(move |_, window, cx| {
            let copied_state = window.use_keyed_state(
                ElementId::Name(format!("{prefix}-copied").into()),
                cx,
                |_, _| None::<&'static str>,
            );
            let copied_now = *copied_state.read(cx);
            let theme = cx.theme();
            let (fg, muted, primary) = (theme.foreground, theme.muted_foreground, theme.primary);
            let contacts: Vec<_> = contact_list
                .iter()
                .map(|c| (c.id, c.label.clone(), c.value.clone(), c.copy_tip.clone()))
                .collect();
            let row_cell = || h_flex().h(rems(2.));
            let contacts_block = h_flex()
                .w_full()
                .items_start()
                .gap_3()
                .text_sm()
                .child(
                    v_flex()
                        .min_w(rems(3.))
                        .flex_shrink_0()
                        .gap_1()
                        .whitespace_nowrap()
                        .text_color(muted)
                        .children(
                            contacts
                                .iter()
                                .map(|(_, label, _, _)| row_cell().child(label.clone())),
                        ),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .font_medium()
                        .text_color(fg)
                        .children(contacts.iter().map(|(_, _, code, _)| {
                            row_cell().child(div().min_w_0().truncate().child(code.clone()))
                        })),
                )
                .child(
                    v_flex()
                        .flex_shrink_0()
                        .gap_1()
                        .children(contacts.iter().map(|(key, _, code, copy_tip)| {
                            let (key, code) = (*key, code.clone());
                            let is_copied = copied_now == Some(key);
                            let tip = if is_copied {
                                neo_i18n::text("common.about.copied")
                            } else {
                                copy_tip.clone()
                            };
                            let state_for_click = copied_state.clone();
                            let notify_click = on_copy_notify.clone();
                            let btn = Button::new(ElementId::Name(
                                format!("{prefix}-copy-{key}").into(),
                            ))
                            .ghost()
                            .small()
                            .tooltip(tip)
                            .on_click(move |_, window, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                                state_for_click.update(cx, |cur, cx| {
                                    *cur = Some(key);
                                    cx.notify();
                                });
                                if let Some(cb) = &notify_click {
                                    cb(window, cx);
                                }
                                let state_reset = state_for_click.clone();
                                let notify_reset = notify_click.clone();
                                window
                                    .spawn(cx, async move |cx| {
                                        cx.background_executor()
                                            .timer(crate::FEEDBACK_DEBOUNCE)
                                            .await;
                                        let _ = cx.update(|window, cx| {
                                            state_reset.update(cx, |cur, cx| {
                                                if *cur == Some(key) {
                                                    *cur = None;
                                                    cx.notify();
                                                }
                                            });
                                            if let Some(cb) = &notify_reset {
                                                cb(window, cx);
                                            }
                                        });
                                    })
                                    .detach();
                            });

                            if is_copied {
                                let checked =
                                    btn.icon(Icon::new(Lucide::Check).text_color(primary));
                                if show_copied_label {
                                    checked
                                        .label(neo_i18n::text("common.about.copied"))
                                        .text_color(primary)
                                } else {
                                    checked
                                }
                            } else {
                                btn.icon(Icon::new(Lucide::Copy).text_color(muted))
                            }
                        })),
                );

            let footer_el = footer.as_ref().map(|build| build(window, cx));

            v_flex()
                .w_full()
                .gap_3()
                .child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_sm()
                                .font_semibold()
                                .text_color(fg)
                                .child(title.clone()),
                        )
                        .child(
                            div()
                                .text_sm()
                                .line_height(relative(1.4))
                                .text_color(muted)
                                .child(body.clone()),
                        ),
                )
                .when(!contacts.is_empty(), |col| col.child(contacts_block))
                .when_some(footer_el, |col, footer_view| {
                    col.child(separator(cx)).child(footer_view)
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn channel_pill_selectable_tracks_popover_open_state_and_tooltip() {
        let pill = ChannelPill::new("test-channel-pill", "Canary", "Canary preview")
            .tooltip("Preview build");
        assert!(!pill.is_selected());
        assert!(!pill.is_open());
        assert_eq!(pill.tooltip.as_deref(), Some("Preview build"));

        let opened = pill.selected(true);
        assert!(opened.is_selected());
        assert!(opened.is_open());

        let closed = opened.selected(false);
        assert!(!closed.is_selected());
        assert!(!closed.is_open());

        let blank_tip = ChannelPill::new("test-beta-pill", "Beta", "About Beta").tooltip("   ");
        assert!(blank_tip.tooltip.is_none());
    }

    #[::core::prelude::v1::test]
    fn channel_popover_props_builder_sets_optional_fields_cleanly() {
        let props = ChannelPopoverProps::new(
            "nsl-canary",
            "Canary",
            "Canary preview",
            "Canary Build",
            "Early preview",
        )
        .tooltip("Preview notice")
        .width(rems(19.5))
        .show_copied_label(true)
        .controlled_open(true, |_, _, _| {});

        assert_eq!(props.id_prefix, "nsl-canary");
        assert_eq!(props.tooltip.as_deref(), Some("Preview notice"));
        assert_eq!(props.width, rems(19.5));
        assert_eq!(props.open, Some(true));
        assert!(props.on_open_change.is_some());
        assert!(props.show_copied_label);
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod drawn {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, ElementId, IntoElement, ParentElement,
        Render, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{ChannelPopoverProps, render_channel_popover};

    struct Bar;

    impl Render for Bar {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p_4()
                .child(render_channel_popover(ChannelPopoverProps::new(
                    "canary",
                    "Canary",
                    "Canary preview",
                    "Canary Build",
                    "Early preview",
                )))
        }
    }

    fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
    }

    fn panel() -> ElementId {
        ElementId::from((
            ElementId::Name("canary-popover".into()),
            "neo-popover-panel",
        ))
    }

    /// The pill opens neo-ui's popover, which takes the focus and closes on
    /// Escape.
    #[gpui_kit::test]
    async fn the_pill_opens_its_popover_and_escape_closes_it(cx: &mut TestAppContext) {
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
                            size(px(640.), px(480.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Bar),
                )
            })
            .await
            .expect("open test window");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            assert!(window.try_find(panel()).is_none());
            window.click("canary-pill", cx);
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            assert_eq!(
                window.find(panel()).focused(),
                Some(true),
                "it took the focus"
            );
            window.press("escape", cx);
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            assert!(window.try_find(panel()).is_none(), "Escape closed it");
        })
        .expect("window is open");
    }
}

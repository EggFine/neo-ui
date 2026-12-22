// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The release channel's capsule pill ([`ChannelPill`]) and the notice it
//! opens ([`ChannelPopover`]), for a channel such as `Beta` / `内测` or
//! `Canary`.

use std::rc::Rc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::Button as BaseButton;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, Selectable, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::TypeScale as _;

use super::{Press, hover_progress, track_hover};
use crate::copy::{CopyFlash, copy_and_flash};
use crate::focus::{Ring, focus_ring};
use crate::settings::Contact;
use crate::{Button, Copied, Popover, Tooltip, separator};

/// Told when the popover opens or closes.
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
/// Builds the popover's footer.
type FooterBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
/// Told of each copy.
type CopiedHandler = Rc<dyn Fn(&Copied, &mut Window, &mut App)>;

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
            focus_ring(button, Ring::Outside, window, cx)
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

/// The notice a release channel's [`ChannelPill`] opens, in the title bar
/// (NCL's `Beta` notice, NSL's `Canary` preview): a title, a description,
/// one-click copy rows for the host's contacts (confirmed for
/// [`crate::FEEDBACK_DEBOUNCE`]), and an optional footer under a divider.
///
/// `id` starts the ids of its parts: the pill is `{id}-pill`, the popover
/// `{id}-popover` and a contact's copy button `{id}-copy-{contact id}`.
///
/// ```ignore
/// ChannelPopover::new("beta", "Beta")
///     .accessibility_label("About the Beta")
///     .title("Beta build")
///     .body("Features may change.")
///     .contacts(vec![Contact::new("chat", "Chat", "12345")])
///     .on_copied(|copied: &Copied, window, cx| ..)
/// ```
#[derive(IntoElement)]
pub struct ChannelPopover {
    id: SharedString,
    badge: SharedString,
    said: Option<SharedString>,
    tooltip: Option<SharedString>,
    title: SharedString,
    body: SharedString,
    width: Rems,
    open: Option<bool>,
    on_open_change: Option<OpenChange>,
    show_copied_label: bool,
    on_copied: Option<CopiedHandler>,
    footer: Option<FooterBuilder>,
    contacts: Vec<Contact>,
    style: StyleRefinement,
}

impl ChannelPopover {
    /// The notice of the channel `badge`, which its pill shows.
    pub fn new(id: impl Into<SharedString>, badge: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            badge: badge.into(),
            said: None,
            tooltip: None,
            title: SharedString::default(),
            body: SharedString::default(),
            width: rems(18.0),
            open: None,
            on_open_change: None,
            show_copied_label: false,
            on_copied: None,
            footer: None,
            contacts: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The pill's name for a screen reader, such as "About the Beta"; its
    /// badge until set.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// What the pill's tooltip says while the popover is closed; none when
    /// blank.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        let value: SharedString = tooltip.into();
        if !value.trim().is_empty() {
            self.tooltip = Some(value);
        }
        self
    }

    /// The notice's title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The notice's description, under its title.
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = body.into();
        self
    }

    /// The popover's width (`18rem` until set).
    pub fn width(mut self, width: Rems) -> Self {
        self.width = width;
        self
    }

    /// Whether it is open, for an owner that keeps that itself (to close it
    /// from its footer, say), told of the changes by
    /// [`Self::on_open_change`].
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Called when it opens or closes, with whether it is open now.
    pub fn on_open_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }

    /// Shows "Copied" beside the check after a contact is copied.
    pub fn show_copied_label(mut self, show: bool) -> Self {
        self.show_copied_label = show;
        self
    }

    /// Called after each copy, with the contact's id and what it copied.
    pub fn on_copied(mut self, f: impl Fn(&Copied, &mut Window, &mut App) + 'static) -> Self {
        self.on_copied = Some(Rc::new(f));
        self
    }

    /// What stands under a divider at the bottom, built as it opens.
    pub fn footer(mut self, f: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.footer = Some(Rc::new(f));
        self
    }

    /// The ways to reach the people behind the app, each with a copy button,
    /// under the description.
    pub fn contacts(mut self, contacts: Vec<Contact>) -> Self {
        self.contacts = contacts;
        self
    }
}

impl Styled for ChannelPopover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChannelPopover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let props = self;
        let prefix = props.id.clone();
        let said = props.said.unwrap_or_else(|| props.badge.clone());
        let mut trigger = ChannelPill::new(
            ElementId::Name(format!("{prefix}-pill").into()),
            props.badge,
            said,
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
        let on_copied = props.on_copied;
        let footer = props.footer;
        let contact_list = props.contacts;

        let mut popover = Popover::new(ElementId::Name(format!("{prefix}-popover").into()))
            .anchor(Anchor::TopLeft)
            .w(props.width)
            .p(rems(0.875))
            .when_some(props.open, |pop, is_open| pop.open(is_open))
            .when_some(props.on_open_change, |pop, cb| {
                pop.on_open_change(move |open: &bool, window, cx| cb(open, window, cx))
            })
            .trigger(trigger)
            .content(move |_, window, cx| {
                let copied_state = window.use_keyed_state(
                    ElementId::Name(format!("{prefix}-copied").into()),
                    cx,
                    |_, _| CopyFlash::<SharedString>::default(),
                );
                let copied_now = copied_state.read(cx).key().cloned();
                let theme = cx.theme();
                let (fg, muted, primary) =
                    (theme.foreground, theme.muted_foreground, theme.primary);
                let contacts: Vec<_> = contact_list
                    .iter()
                    .map(|c| {
                        (
                            c.id.clone(),
                            c.label.clone(),
                            c.value.clone(),
                            c.copy_tip.clone(),
                        )
                    })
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
                                let (key, code) = (key.clone(), code.clone());
                                let is_copied = copied_now.as_ref() == Some(&key);
                                let tip = if is_copied {
                                    neo_i18n::text("common.about.copied")
                                } else {
                                    copy_tip.clone()
                                };
                                let state_for_click = copied_state.clone();
                                let told = on_copied.clone();
                                let btn = Button::new(ElementId::Name(
                                    format!("{prefix}-copy-{key}").into(),
                                ))
                                .ghost()
                                .small()
                                .tooltip(tip)
                                .on_click(move |_, window, cx| {
                                    copy_and_flash(
                                        &state_for_click,
                                        key.clone(),
                                        &code,
                                        window,
                                        cx,
                                    );
                                    if let Some(told) = &told {
                                        let copied = Copied {
                                            id: key.clone(),
                                            value: code.clone(),
                                        };
                                        told(&copied, window, cx);
                                    }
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
            });
        popover.style().refine(&props.style);
        popover
    }
}

// The 0.1 names, kept for one release: `neo_ui::neo_chrome` re-exports them.

/// Callback invoked when a controlled channel popover opens or closes.
#[deprecated(
    since = "0.2.0",
    note = "`ChannelPopover::on_open_change` takes `impl Fn(&bool, &mut Window, &mut App)`"
)]
pub type NeoChannelOpenChangeCallback = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Optional custom footer builder rendered beneath a divider inside
/// [`render_channel_popover`].
#[deprecated(
    since = "0.2.0",
    note = "`ChannelPopover::footer` takes `impl Fn(&mut Window, &mut App) -> AnyElement`"
)]
pub type NeoChannelFooterBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Configuration for [`render_channel_popover`], covering both NCL's `Beta`
/// notice popover and NSL's `Canary` preview popover.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::chrome::ChannelPopover::new(id, badge)`: `.accessibility_label(..).title(..).body(..)`"
)]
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
    pub on_copy_notify: Option<Press>,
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

#[allow(deprecated)]
impl ChannelPopover {
    /// The popover the 0.1 props describe. The 0.1 copy notice is told of
    /// each copy (the end of its moment repaints the window by itself).
    fn from_props(props: ChannelPopoverProps) -> Self {
        let on_copied = props.on_copy_notify.map(|notify| -> CopiedHandler {
            Rc::new(move |_: &Copied, window: &mut Window, cx: &mut App| notify(window, cx))
        });
        let on_open_change = props.on_open_change.map(|cb| -> OpenChange {
            Rc::new(move |open: &bool, window: &mut Window, cx: &mut App| cb(*open, window, cx))
        });
        Self {
            said: Some(props.aria_label),
            tooltip: props.tooltip,
            title: props.title,
            body: props.body,
            width: props.width,
            open: props.open,
            on_open_change,
            show_copied_label: props.show_copied_label,
            on_copied,
            footer: props.footer,
            contacts: props.contacts.into_iter().map(Contact::from).collect(),
            ..Self::new(props.id_prefix, props.badge_label)
        }
    }
}

/// Renders the channel popover the props describe.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::chrome::ChannelPopover::new(id, badge)`: `.accessibility_label(..).title(..).body(..)`"
)]
#[allow(deprecated)]
pub fn render_channel_popover(props: ChannelPopoverProps) -> impl IntoElement + use<> {
    ChannelPopover::from_props(props)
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
    fn channel_popover_builder_sets_optional_fields_cleanly() {
        let popover = ChannelPopover::new("nsl-canary", "Canary")
            .accessibility_label("Canary preview")
            .title("Canary Build")
            .body("Early preview")
            .tooltip("Preview notice")
            .width(rems(19.5))
            .show_copied_label(true)
            .open(true)
            .on_open_change(|_, _, _| {})
            .contacts(vec![Contact::new("chat", "Chat", "12345")]);

        assert_eq!(popover.id.as_ref(), "nsl-canary");
        assert_eq!(popover.badge.as_ref(), "Canary");
        assert_eq!(popover.said.as_deref(), Some("Canary preview"));
        assert_eq!(popover.title.as_ref(), "Canary Build");
        assert_eq!(popover.body.as_ref(), "Early preview");
        assert_eq!(popover.tooltip.as_deref(), Some("Preview notice"));
        assert_eq!(popover.width, rems(19.5));
        assert_eq!(popover.open, Some(true));
        assert!(popover.on_open_change.is_some());
        assert!(popover.show_copied_label);
        assert_eq!(popover.contacts.len(), 1);
        assert!(
            ChannelPopover::new("beta", "Beta")
                .tooltip("  ")
                .tooltip
                .is_none()
        );
    }

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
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

        // The element they describe.
        let props = props.contacts(vec![crate::settings::about::NeoContact::new(
            "chat", "Chat", "12345",
        )]);
        let popover = ChannelPopover::from_props(props);
        assert_eq!(popover.id.as_ref(), "nsl-canary");
        assert_eq!(popover.badge.as_ref(), "Canary");
        assert_eq!(popover.said.as_deref(), Some("Canary preview"));
        assert_eq!(popover.title.as_ref(), "Canary Build");
        assert_eq!(popover.body.as_ref(), "Early preview");
        assert_eq!(popover.tooltip.as_deref(), Some("Preview notice"));
        assert_eq!(popover.width, rems(19.5));
        assert_eq!(popover.open, Some(true));
        assert!(popover.on_open_change.is_some() && popover.show_copied_label);
        assert_eq!(popover.contacts, [Contact::new("chat", "Chat", "12345")]);
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod drawn {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, ElementId, IntoElement, ParentElement,
        Render, SharedString, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px,
        size,
    };
    use neo_look::{Look, Motion};

    use super::ChannelPopover;
    use crate::Copied;
    use crate::settings::Contact;

    /// A title bar's channel popover, with one contact, and what was copied
    /// from it; drawn by the 0.1 `render_channel_popover` when `old`.
    struct Bar {
        copied: Rc<RefCell<Vec<Copied>>>,
        old: bool,
    }

    impl Render for Bar {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let copied = self.copied.clone();
            if self.old {
                return div().size_full().p_4().child(old_popover(copied));
            }
            div().size_full().p_4().child(
                ChannelPopover::new("canary", "Canary")
                    .accessibility_label("Canary preview")
                    .title("Canary Build")
                    .body("Early preview")
                    .contacts(vec![Contact::new("chat", "Chat", "12345")])
                    .on_copied(move |what: &Copied, _, _| copied.borrow_mut().push(what.clone())),
            )
        }
    }

    /// The 0.1 popover, which only says that something was copied.
    #[allow(deprecated)]
    fn old_popover(copied: Rc<RefCell<Vec<Copied>>>) -> impl IntoElement {
        use super::{ChannelPopoverProps, render_channel_popover};
        use crate::settings::about::NeoContact;

        render_channel_popover(
            ChannelPopoverProps::new(
                "canary",
                "Canary",
                "Canary preview",
                "Canary Build",
                "Early preview",
            )
            .contacts(vec![NeoContact::new("chat", "Chat", "12345")])
            .on_copy_notify(move |_, _| {
                copied.borrow_mut().push(Copied {
                    id: "notified".into(),
                    value: SharedString::default(),
                })
            }),
        )
    }

    async fn open(
        old: bool,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Rc<RefCell<Vec<Copied>>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let copied = Rc::new(RefCell::new(Vec::new()));
        let log = copied.clone();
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
                    move |_, cx| cx.new(|_| Bar { copied: log, old }),
                )
            })
            .await
            .expect("open test window");
        settle(window, cx);
        (window, copied)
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
        let (window, _) = open(false, cx).await;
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

    /// Opens the popover, then presses the contact's copy button.
    fn copy_the_contact(window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.click("canary-pill", cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            assert_eq!(window.find("canary-pill").label(), Some("Canary preview"));
            window.click("canary-copy-chat", cx);
        })
        .expect("window is open");
        settle(window, cx);
    }

    #[gpui_kit::test]
    async fn a_copy_says_which_contact_and_what_it_copied(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let (window, copied) = open(false, cx).await;
        copy_the_contact(window, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("12345")
        );
        assert_eq!(
            *copied.borrow(),
            [Copied {
                id: "chat".into(),
                value: "12345".into(),
            }]
        );
    }

    #[gpui_kit::test]
    async fn the_0_1_render_fn_draws_the_element_and_notifies_its_copies(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let (window, copied) = open(true, cx).await;
        copy_the_contact(window, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("12345")
        );
        assert_eq!(copied.borrow().len(), 1, "notified of the copy");
    }
}

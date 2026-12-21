// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A button that copies something to the clipboard and says so for a
//! moment ([`CopyButton`]), and the moment itself ([`CopyFlash`]), which the
//! About page's copy buttons keep too.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::*;

use crate::{Button, FEEDBACK_DEBOUNCE};

/// Which of several copies is being confirmed (`key`), if any, and which
/// press it was, so that the end of an earlier one's moment leaves a later
/// one's alone.
pub(crate) struct CopyFlash<K> {
    key: Option<K>,
    generation: u64,
}

impl<K> Default for CopyFlash<K> {
    fn default() -> Self {
        Self {
            key: None,
            generation: 0,
        }
    }
}

impl<K> CopyFlash<K> {
    /// The copy being confirmed now.
    pub(crate) fn key(&self) -> Option<&K> {
        self.key.as_ref()
    }
}

/// Puts `value` on the clipboard and has `state` confirm the copy under
/// `key` for [`FEEDBACK_DEBOUNCE`]: a press again in the meantime starts
/// the moment over.
pub(crate) fn copy_and_flash<K: Clone + PartialEq + 'static>(
    state: &Entity<CopyFlash<K>>,
    key: K,
    value: &str,
    window: &mut Window,
    cx: &mut App,
) {
    cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
    let generation = state.update(cx, |flash, _| {
        flash.generation = flash.generation.wrapping_add(1);
        flash.key = Some(key.clone());
        flash.generation
    });
    let state = state.clone();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(FEEDBACK_DEBOUNCE).await;
            let _ = cx.update(|window, cx| {
                let over = state.update(cx, |flash, _| {
                    let this_one =
                        flash.generation == generation && flash.key.as_ref() == Some(&key);
                    if this_one {
                        flash.key = None;
                    }
                    this_one
                });
                if over {
                    window.refresh();
                }
            });
        })
        .detach();
    window.refresh();
}

/// What a copy button of a page put on the clipboard: which button (its
/// id, such as a contact's) and what it copied. The About page and the
/// channel popover hand it to their `on_copied`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copied {
    /// The copy button's id.
    pub id: SharedString,
    /// What it put on the clipboard.
    pub value: SharedString,
}

type CopiedHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A button that copies `value` to the clipboard. For a moment after
/// ([`FEEDBACK_DEBOUNCE`]) it shows a check and "Copied" in the accent
/// colour, as the About page's copy buttons do.
///
/// It is a small quiet button with a copy icon, named "Copy" until given a
/// [tooltip](Self::tooltip) or a [label](Self::label):
///
/// ```ignore
/// CopyButton::new("copy-invite", invite_code.clone()).tooltip(text!("invite.copy"))
/// CopyButton::new("copy-version", report).outline().label(text!("about.copy_version"))
/// ```
#[derive(IntoElement)]
pub struct CopyButton {
    id: ElementId,
    value: SharedString,
    label: Option<SharedString>,
    tooltip: Option<SharedString>,
    said: Option<SharedString>,
    outline: bool,
    on_copied: Option<CopiedHandler>,
    style: StyleRefinement,
}

impl CopyButton {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            label: None,
            tooltip: None,
            said: None,
            outline: false,
            on_copied: None,
            style: StyleRefinement::default(),
        }
    }

    /// Words beside the icon, such as "Copy version info".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What shows while the pointer rests on it: what it copies, such as
    /// "Copy the group number".
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// The name a screen reader gives it, when not its label or tooltip.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// An outline round it, for one that stands among other buttons rather
    /// than beside the thing it copies.
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    /// Runs after each copy, with what was copied.
    pub fn on_copied(
        mut self,
        on_copied: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_copied = Some(Rc::new(on_copied));
        self
    }
}

impl Styled for CopyButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "neo-copy-flash"), cx, |_, _| {
            CopyFlash::<()>::default()
        });
        let copied = state.read(cx).key().is_some();
        let primary = cx.theme().primary;
        let button = Button::new(self.id).small();
        let button = if self.outline {
            button.outline()
        } else {
            button.ghost()
        };
        let tooltip = if copied {
            Some(neo_i18n::text("common.actions.copied"))
        } else {
            self.tooltip.or_else(|| {
                self.label
                    .is_none()
                    .then(|| neo_i18n::text("common.actions.copy"))
            })
        };
        let mut button = match (copied, self.label) {
            (true, _) => button
                .icon(Icon::new(IconName::Check).text_color(primary))
                .label(neo_i18n::text("common.actions.copied"))
                .text_color(primary),
            (false, Some(label)) => button.icon(IconName::Copy).label(label),
            (false, None) => button.icon(IconName::Copy),
        };
        if let Some(tooltip) = tooltip {
            button = button.tooltip(tooltip);
        }
        if let Some(said) = self.said {
            button = button.accessibility_label(said);
        }
        button.style().refine(&self.style);
        let (value, on_copied) = (self.value, self.on_copied);
        button.on_click(move |_, window, cx| {
            copy_and_flash(&state, (), &value, window, cx);
            if let Some(on_copied) = &on_copied {
                on_copied(&value, window, cx);
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;

    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render,
        SharedString, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::CopyButton;
    use crate::FEEDBACK_DEBOUNCE;

    struct Copies {
        copied: Rc<RefCell<Vec<SharedString>>>,
    }

    impl Render for Copies {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let copied = self.copied.clone();
            div()
                .flex()
                .gap_2()
                .child(
                    CopyButton::new("copy-group", "123456789")
                        .on_copied(move |value, _, _| copied.borrow_mut().push(value.clone())),
                )
                .child(CopyButton::new("copy-site", "neo-ui.dev").tooltip("复制网址"))
                .child(
                    CopyButton::new("copy-version", "neo-ui 0.1.1")
                        .outline()
                        .label("复制版本信息"),
                )
        }
    }

    async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Rc<RefCell<Vec<SharedString>>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let copied = Rc::new(RefCell::new(Vec::new()));
        let seen = copied.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(600.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Copies { copied: seen }),
                )
            })
            .await
            .expect("open test window");
        (window, copied)
    }

    fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
    }

    fn named(window: AnyWindowHandle, id: &'static str, cx: &mut TestAppContext) -> String {
        cx.update_window(window, |_, window, _| {
            window.find(id).label().unwrap_or_default().to_string()
        })
        .expect("window is open")
    }

    #[gpui_kit::test]
    async fn it_copies_its_value_and_says_so_for_a_moment(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let (window, copied) = open(cx).await;
        settle(window, cx);
        // Named "Copy" until told more; by its tooltip or its label then.
        assert_eq!(named(window, "copy-group", cx), "复制");
        assert_eq!(named(window, "copy-site", cx), "复制网址");
        assert_eq!(named(window, "copy-version", cx), "复制版本信息");

        cx.update_window(window, |_, window, cx| window.click("copy-group", cx))
            .expect("window is open");
        settle(window, cx);
        let clipboard = cx.update(|cx| cx.read_from_clipboard());
        assert_eq!(
            clipboard.and_then(|item| item.text()).as_deref(),
            Some("123456789")
        );
        assert_eq!(copied.borrow().as_slice(), ["123456789"]);
        assert_eq!(named(window, "copy-group", cx), "已复制");
        // Only the one pressed says so.
        assert_eq!(named(window, "copy-site", cx), "复制网址");

        cx.executor()
            .advance_clock(FEEDBACK_DEBOUNCE + Duration::from_millis(50));
        settle(window, cx);
        assert_eq!(named(window, "copy-group", cx), "复制");
    }

    #[gpui_kit::test]
    async fn a_second_press_starts_the_moment_over(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let (window, _) = open(cx).await;
        settle(window, cx);
        let half = FEEDBACK_DEBOUNCE / 2 + Duration::from_millis(100);
        for _ in 0..2 {
            cx.update_window(window, |_, window, cx| window.click("copy-version", cx))
                .expect("window is open");
            settle(window, cx);
            cx.executor().advance_clock(half);
            settle(window, cx);
        }
        // Longer than the moment since the first press, shorter since the second.
        assert_eq!(named(window, "copy-version", cx), "已复制");
        cx.executor().advance_clock(half);
        settle(window, cx);
        assert_eq!(named(window, "copy-version", cx), "复制版本信息");
    }
}

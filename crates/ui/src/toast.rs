// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A short word in the corner about something that has happened: saved,
//! failed, worth knowing. Nothing has to be answered; a question is a
//! [`crate::Dialog`] or a [`crate::Confirm`].
//!
//! The kit's notification list still owns where toasts stand, how they stack,
//! slide in and out, pause under the pointer and close themselves; a
//! [`Toast`] becomes one of its notifications ([`Toast::show`]) and draws its
//! own inside:
//!
//! - the four kinds keep the kit's icons and colours;
//! - a title goes above the message, and both stay (the kit's `.message`
//!   took the place of the text given first);
//! - one action, such as Undo, is the launcher's own [`crate::Button`]; it
//!   runs once and closes the toast;
//! - a toast with no action hides itself after a few seconds, one with an
//!   action stays until it is closed, and [`Toast::autohide`] says otherwise
//!   whichever order it is called in;
//! - the same toast again while it shows takes its place instead of
//!   stacking a copy;
//! - a screen reader says it as it comes: an error at once, the rest after
//!   what is being said already.

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme as _, Icon, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::BODY;

use crate::{Button, localize_backend_error};

/// The height of a toast's first line, which its icon is centred on: the
/// kit's own toast's.
const LINE: Rems = Rems(1.25);

/// What a toast is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastKind {
    /// Worth knowing; nothing went wrong.
    #[default]
    Info,
    /// What was asked for is done.
    Success,
    /// Done, but not all of it, or not quite as asked.
    Warning,
    /// It did not happen.
    Error,
}

impl ToastKind {
    fn icon(self) -> IconName {
        match self {
            Self::Info => IconName::Info,
            Self::Success => IconName::CircleCheck,
            Self::Warning => IconName::TriangleAlert,
            Self::Error => IconName::CircleX,
        }
    }

    fn colour(self, cx: &App) -> Hsla {
        let theme = cx.theme();
        match self {
            Self::Info => theme.info,
            Self::Success => theme.success,
            Self::Warning => theme.warning,
            Self::Error => theme.danger,
        }
    }

    /// Whether a screen reader breaks off what it is saying for it.
    fn interrupts(self) -> bool {
        self == Self::Error
    }

    fn word(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

type ActionHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone)]
struct ToastAction {
    label: SharedString,
    on_click: ActionHandler,
}

/// The identity of toasts that take each other's place.
struct ToastKey;

/// A toast, shown with [`Toast::show`].
///
/// ```ignore
/// Toast::success(text!("saved")).show(window, cx);
/// Toast::backend_error(&err.to_string()).show(window, cx);
/// Toast::success(text!("deleted"))
///     .action(text!("common.actions.undo"), move |_, window, cx| undo(window, cx))
///     .show(window, cx);
/// ```
///
/// It holds no window, so a view can hand one to whoever shows it (an event
/// that carries it, a function that returns it).
#[derive(Clone)]
pub struct Toast {
    kind: ToastKind,
    title: Option<SharedString>,
    message: SharedString,
    action: Option<ToastAction>,
    autohide: Option<bool>,
    key: Option<SharedString>,
}

impl Toast {
    pub fn new(kind: ToastKind, message: impl Into<SharedString>) -> Self {
        Self {
            kind,
            title: None,
            message: message.into(),
            action: None,
            autohide: None,
            key: None,
        }
    }

    pub fn info(message: impl Into<SharedString>) -> Self {
        Self::new(ToastKind::Info, message)
    }

    pub fn success(message: impl Into<SharedString>) -> Self {
        Self::new(ToastKind::Success, message)
    }

    pub fn warning(message: impl Into<SharedString>) -> Self {
        Self::new(ToastKind::Warning, message)
    }

    pub fn error(message: impl Into<SharedString>) -> Self {
        Self::new(ToastKind::Error, message)
    }

    /// An error as the backend reported it, said in the user's words
    /// ([`localize_backend_error`]).
    pub fn backend_error(raw: &str) -> Self {
        Self::error(localize_backend_error(raw))
    }

    /// A line in bold above the message: what happened, when the message is
    /// the detail.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A button at the end, such as Undo or Show in folder. A click runs
    /// `on_click` once and closes the toast. A toast with an action stays
    /// until it is closed, unless [`Self::autohide`] says otherwise.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(ToastAction {
            label: label.into(),
            on_click: Rc::new(on_click),
        });
        self
    }

    /// Whether it hides itself after a few seconds. Without this, a toast
    /// with no action hides and one with an action stays; with it, this is
    /// what happens, whether it comes before or after [`Self::action`].
    pub fn autohide(mut self, autohide: bool) -> Self {
        self.autohide = Some(autohide);
        self
    }

    /// Toasts under the same key take each other's place, such as
    /// "Exporting…" and then "Exported". Without one, a toast takes the place
    /// of one just like it (the same kind and words) that is still showing,
    /// but a toast with an action never does: each holds its own Undo.
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Shows it at the top right of `window`. One just like it that still
    /// shows, or one under the same [`Self::key`], gives it its place.
    pub fn show(self, window: &mut Window, cx: &mut App) {
        window.push_notification(self, cx);
    }

    /// Takes away the toast shown under `key` ([`Self::key`]), if there is
    /// one still: an "Exporting…" whose work was called off, say. A toast
    /// with an action does not run it.
    pub fn dismiss(key: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
        window.remove_notification1::<ToastKey>(ElementId::Name(key.into()), cx);
    }

    fn hides(&self) -> bool {
        self.autohide.unwrap_or(self.action.is_none())
    }

    /// The key it is pushed under, if it is to take another's place.
    fn replaces(&self) -> Option<SharedString> {
        self.key.clone().or_else(|| {
            self.action.is_none().then(|| {
                let title = self.title.as_deref().unwrap_or_default();
                format!("{}\u{1f}{title}\u{1f}{}", self.kind.word(), self.message).into()
            })
        })
    }

    /// What a screen reader says when it comes: the title, then the message.
    fn said(&self) -> SharedString {
        match &self.title {
            Some(title) if !title.is_empty() && !self.message.is_empty() => {
                crate::ui_text!("toast.said", title = title, message = self.message)
            }
            Some(title) if !title.is_empty() => title.clone(),
            _ => self.message.clone(),
        }
    }

    fn render(&self, ran: &Rc<Cell<bool>>, cx: &mut Context<Notification>) -> AnyElement {
        let colour = self.kind.colour(cx);
        let action = self.action.clone().map(|action| {
            let ran = ran.clone();
            Button::new("toast-action")
                .small()
                .label(action.label)
                .mr(rems(0.875))
                .on_click(cx.listener(move |note, event, window, cx| {
                    if ran.replace(true) {
                        return;
                    }
                    (action.on_click)(event, window, cx);
                    note.dismiss(window, cx);
                }))
        });
        let said = LiveRegion::new("toast-said", self.said());
        let said = if self.kind.interrupts() {
            said.assertive()
        } else {
            said
        };

        h_flex()
            .w_full()
            .items_start()
            .gap_3()
            .text_size(BODY)
            .child(
                div()
                    .flex_none()
                    .h(LINE)
                    .flex()
                    .items_center()
                    .child(Icon::new(self.kind.icon()).text_color(colour)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .when_some(self.title.clone(), |this, title| {
                        this.child(
                            div()
                                .line_height(LINE)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                    })
                    .when(!self.message.is_empty(), |this| {
                        this.child(div().line_height(LINE).child(self.message.clone()))
                    }),
            )
            .children(action)
            // Said once, by this, when the toast comes; the words above are
            // drawn as plain text, which a screen reader does not meet again.
            .child(
                div()
                    .absolute()
                    .size_0()
                    .overflow_hidden()
                    .child(said),
            )
            .into_any_element()
    }
}

impl fmt::Debug for Toast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Toast")
            .field("kind", &self.kind)
            .field("title", &self.title)
            .field("message", &self.message)
            .field("action", &self.action.as_ref().map(|action| &action.label))
            .field("autohide", &self.autohide)
            .field("key", &self.key)
            .finish()
    }
}

impl From<Toast> for Notification {
    fn from(toast: Toast) -> Self {
        let hides = toast.hides();
        let key = toast.replaces();
        // Shared by every drawing of this one toast: its action runs once,
        // also when a second click lands while it slides away.
        let ran = Rc::new(Cell::new(false));
        let note = Notification::new()
            .autohide(hides)
            .content(move |_, _, cx| toast.render(&ran, cx));
        match key {
            Some(key) => note.id1::<ToastKey>(ElementId::Name(key)),
            None => note,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use gpui_kit::component::WindowExt as _;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, Render, Styled, TestAppContext,
        VisualTestContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Toast, ToastKind};

    #[::core::prelude::v1::test]
    fn a_toast_with_an_action_stays_unless_told_otherwise() {
        assert!(Toast::success("已保存").hides());
        assert!(
            !Toast::success("已删除")
                .action("撤销", |_, _, _| {})
                .hides()
        );
        // Either order says the same.
        assert!(
            Toast::success("已删除")
                .action("撤销", |_, _, _| {})
                .autohide(true)
                .hides()
        );
        assert!(
            Toast::success("已删除")
                .autohide(true)
                .action("撤销", |_, _, _| {})
                .hides()
        );
        assert!(!Toast::info("正在导出").autohide(false).hides());
    }

    #[::core::prelude::v1::test]
    fn the_same_words_replace_each_other_but_an_undo_never_does() {
        let saved = Toast::success("已保存").replaces();
        assert_eq!(saved, Toast::success("已保存").replaces());
        assert_ne!(saved, Toast::error("已保存").replaces());
        assert_ne!(saved, Toast::success("已保存").title("设置").replaces());
        assert_eq!(
            Toast::success("已删除")
                .action("撤销", |_, _, _| {})
                .replaces(),
            None
        );
        // A key outright joins whatever shares it.
        assert_eq!(
            Toast::info("正在导出").key("export").replaces(),
            Toast::success("已导出")
                .action("打开", |_, _, _| {})
                .key("export")
                .replaces()
        );
    }

    #[::core::prelude::v1::test]
    fn a_screen_reader_hears_the_title_then_the_message() {
        let locale = crate::test_locale("zh-CN");
        assert_eq!(Toast::error("磁盘已满").said().as_ref(), "磁盘已满");
        assert_eq!(
            Toast::error("磁盘已满").title("保存失败").said().as_ref(),
            "保存失败：磁盘已满"
        );
        assert_eq!(Toast::info("").title("已同步").said().as_ref(), "已同步");
        locale.set("en");
        assert_eq!(
            Toast::error("Disk full")
                .title("Couldn't save")
                .said()
                .as_ref(),
            "Couldn't save: Disk full"
        );
        assert!(ToastKind::Error.interrupts());
        assert!(!ToastKind::Success.interrupts());
    }

    /// An empty window: the tests push toasts onto it.
    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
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
                            size(px(800.), px(500.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Page),
                )
            })
            .await
            .expect("open test window");
        window
    }

    fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..4 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
    }

    fn shown(window: AnyWindowHandle, cx: &mut TestAppContext) -> usize {
        cx.update_window(window, |_, window, cx| window.notifications(cx).len())
            .expect("window is open")
    }

    #[gpui_kit::test]
    async fn the_same_toast_twice_shows_once_and_undos_stack(cx: &mut TestAppContext) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.push_notification(Toast::success("已复制"), cx);
            window.push_notification(Toast::success("已复制"), cx);
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(shown(window, cx), 1);

        cx.update_window(window, |_, window, cx| {
            for _ in 0..2 {
                window.push_notification(Toast::success("已删除").action("撤销", |_, _, _| {}), cx);
            }
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(shown(window, cx), 3);
    }

    #[gpui_kit::test]
    async fn an_action_runs_once_and_closes_its_toast(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let undone = Rc::new(Cell::new(0));
        let counter = undone.clone();
        cx.update_window(window, |_, window, cx| {
            window.push_notification(
                Toast::success("已删除 3 个文件").action("撤销", move |_, _, _| {
                    counter.set(counter.get() + 1);
                }),
                cx,
            );
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            let undo = window.find("toast-action");
            assert_eq!(undo.label(), Some("撤销"));
            window.click("toast-action", cx);
            // A second click while it slides away does nothing more.
            window.click("toast-action", cx);
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(undone.get(), 1);
        cx.executor().advance_clock(Duration::from_secs(1));
        settle(window, cx);
        assert_eq!(shown(window, cx), 0, "the toast closed after its action");
    }

    #[gpui_kit::test]
    async fn a_plain_toast_hides_itself_and_one_with_an_action_stays(cx: &mut TestAppContext) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.push_notification(Toast::info("已同步"), cx);
            window.push_notification(
                Toast::warning("有 2 项没有更新").action("查看", |_, _, _| {}),
                cx,
            );
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(shown(window, cx), 2);
        for _ in 0..8 {
            cx.executor().advance_clock(Duration::from_secs(1));
            settle(window, cx);
        }
        assert_eq!(shown(window, cx), 1, "only the one with an action is left");
    }

    #[gpui_kit::test]
    async fn show_puts_it_up_and_dismiss_takes_it_down_by_its_key(cx: &mut TestAppContext) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            Toast::info("正在导出").key("export").show(window, cx);
            Toast::success("已保存").show(window, cx);
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(shown(window, cx), 2);

        // The same key takes its place: still two.
        cx.update_window(window, |_, window, cx| {
            Toast::info("正在导出 3 个文件")
                .key("export")
                .show(window, cx);
        })
        .expect("window is open");
        settle(window, cx);
        assert_eq!(shown(window, cx), 2);

        // A key nothing shows under takes nothing away.
        cx.update_window(window, |_, window, cx| Toast::dismiss("import", window, cx))
            .expect("window is open");
        settle(window, cx);
        assert_eq!(shown(window, cx), 2);

        cx.update_window(window, |_, window, cx| Toast::dismiss("export", window, cx))
            .expect("window is open");
        cx.executor().advance_clock(Duration::from_millis(500));
        settle(window, cx);
        assert_eq!(shown(window, cx), 1, "only the one under the key went");
    }

    #[gpui_kit::test]
    async fn a_screen_reader_is_told_the_toast_as_it_comes(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let mut visual = VisualTestContext::from_window(window, cx);
        visual.simulate_accessibility_activation();
        visual.update(|window, cx| {
            window.push_notification(Toast::error("磁盘已满").title("没能保存"), cx);
        });
        for _ in 0..4 {
            visual.update(|window, cx| window.draw(cx).clear(cx));
            visual.run_until_parked();
        }
        let tree = visual
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("accessibility tree");
        // The live region is the node that says it: a status, named by the
        // title and the message together.
        let status = tree
            .split("\"aria\"")
            .find(|node| node.contains("\"role\": \"Status\""))
            .unwrap_or_else(|| panic!("no live region in {tree}"));
        assert!(status.contains("没能保存"), "{status}");
        assert!(status.contains("磁盘已满"), "{status}");
    }
}

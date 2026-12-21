// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Asking before something is done (`alert-dialog.tsx`).
//!
//! The dialog itself (where it stands, the keyboard in it, how it comes and
//! goes) is the kit's alert dialog; its two buttons are the launcher's own,
//! so they are the size and the look of every other button.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::actions::Confirm as DialogConfirm;
use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::Button;

/// Whether `Enter` may confirm: the yes button takes the focus when the
/// question opens, and `Enter` on the dialog itself answers yes. Destructive
/// confirmations open on Cancel instead and never answer yes to `Enter`, so
/// an accidental keypress can never trigger data loss.
fn host_enter_confirms(dangerous: bool) -> bool {
    !dangerous
}

type ConfirmCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// What to ask, and under which names the two answers go.
pub struct Confirm {
    title: SharedString,
    detail: Option<SharedString>,
    ok: SharedString,
    cancel: SharedString,
    dangerous: bool,
    on_cancel: Option<ConfirmCallback>,
}

impl Confirm {
    /// A question that names the thing and what happens to it: "Delete
    /// "Roadmap"?". `ok` is the verb again; `cancel` leaves things as they are.
    pub fn new(title: impl Into<SharedString>, ok: impl Into<SharedString>, cancel: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            detail: None,
            ok: ok.into(),
            cancel: cancel.into(),
            dangerous: false,
            on_cancel: None,
        }
    }

    /// What follows from a yes, said under the question.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// A yes here cannot be taken back: its button is the red one.
    pub fn dangerous(mut self) -> Self {
        self.dangerous = true;
        self
    }

    /// Runs once if the user dismisses or cancels the confirmation without confirming.
    pub fn on_cancel(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(f));
        self
    }

    /// Puts the question up. `on_ok` runs on a yes. A plain question opens
    /// with its yes focused, so `Enter` answers yes; a dangerous one opens on
    /// Cancel, and `Enter` there says no. Tab moves between the two.
    pub fn ask(self, window: &mut Window, cx: &mut App, on_ok: impl Fn(&mut Window, &mut App) + 'static) {
        let on_ok = Rc::new(on_ok);
        let on_cancel = self.on_cancel;
        let fired = Rc::new(Cell::new(false));
        let fired_cancel = fired.clone();
        let run_once: ConfirmCallback = Rc::new(move |window, cx| {
            if !fired.replace(true) {
                on_ok(window, cx);
            }
        });
        let run_cancel_once: ConfirmCallback = Rc::new(move |window, cx| {
            if !fired_cancel.replace(true)
                && let Some(cancel) = &on_cancel
            {
                cancel(window, cx);
            }
        });
        window.open_alert_dialog(cx, move |alert, _, _| {
            let (by_key, by_button, by_yes_enter) =
                (run_once.clone(), run_once.clone(), run_once.clone());
            let (cancel_btn_cb, cancel_key_cb, cancel_close_cb) = (
                run_cancel_once.clone(),
                run_cancel_once.clone(),
                run_cancel_once.clone(),
            );
            let yes = Button::new("confirm-yes")
                .label(self.ok.clone())
                // The kit would start on the first button, Cancel, so that
                // `Enter` said no; a plain question starts on its yes.
                .autofocus(host_enter_confirms(self.dangerous));
            let yes = if self.dangerous {
                yes.danger_filled()
            } else {
                yes.primary()
            };
            let yes = yes
                .on_action(move |_: &DialogConfirm, window, cx| {
                    window.close_dialog(cx);
                    by_yes_enter(window, cx);
                })
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    by_button(window, cx);
                });

            let no = Button::new("confirm-no")
                .outline()
                .label(self.cancel.clone())
                // Intercept Dialog's `Enter -> Confirm` action when Cancel is
                // focused so Tab-to-Cancel + Enter always cancels and never
                // runs `on_ok`.
                .on_action(move |_: &DialogConfirm, window, cx| {
                    window.close_dialog(cx);
                    cancel_key_cb(window, cx);
                })
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    cancel_btn_cb(window, cx);
                });

            let alert = alert
                .title(self.title.clone())
                .on_close(move |_, window, cx| {
                    cancel_close_cb(window, cx);
                })
                .when_some(self.detail.clone(), |alert, detail| alert.description(detail))
                .confirm();
            let alert = if !host_enter_confirms(self.dangerous) {
                // Omit Dialog's `Enter -> on_ok` shortcut on destructive
                // confirmations so an accidental Enter never runs `on_ok` or
                // dismisses while the dialog host has focus.
                alert.on_ok(|_, _, _| false)
            } else {
                alert.on_ok(move |_, window, cx| {
                    by_key(window, cx);
                    true
                })
            };

            alert.footer(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(no)
                    .child(yes),
            )
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn host_enter_only_confirms_non_dangerous_dialogs() {
        assert!(host_enter_confirms(false));
        assert!(
            !host_enter_confirms(true),
            "dangerous Confirm dialogs must omit Dialog's Enter -> on_ok shortcut"
        );
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod flows {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui_kit::base::TestSupportExt as _;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, InteractiveElement, IntoElement,
        ParentElement, Render, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div,
        px, size,
    };
    use neo_look::{Look, Motion};

    use super::Confirm;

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
                            size(px(720.), px(560.)),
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

    /// Asks a question whose yes opens another dialog, and counts the answers.
    fn ask(
        dangerous: bool,
        window: AnyWindowHandle,
        cx: &mut TestAppContext,
    ) -> (Rc<Cell<usize>>, Rc<Cell<usize>>) {
        let (yes, no) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let (said_yes, said_no) = (yes.clone(), no.clone());
        cx.update_window(window, |_, window, cx| {
            let question = Confirm::new("导出“笔记”吗？", "导出", "取消")
                .on_cancel(move |_, _| said_no.set(said_no.get() + 1));
            let question = if dangerous {
                question.dangerous()
            } else {
                question
            };
            question.ask(window, cx, move |window, cx| {
                said_yes.set(said_yes.get() + 1);
                crate::Dialog::open(window, cx, |dialog, _, _| {
                    dialog
                        .title("导出到")
                        .child(div().id("next-dialog").test_support().h(px(20.)))
                });
            });
        })
        .expect("window is open");
        settle(window, cx);
        (yes, no)
    }

    fn focused(id: &'static str, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
        cx.update_window(window, |_, window, _| {
            window.find(id).focused() == Some(true)
        })
        .expect("window is open")
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        settle(window, cx);
    }

    #[gpui_kit::test]
    async fn enter_answers_yes_to_a_plain_question(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let (yes, no) = ask(false, window, cx);
        assert!(focused("confirm-yes", window, cx), "it opens on its yes");
        press("enter", window, cx);
        assert_eq!(
            (yes.get(), no.get()),
            (1, 0),
            "a yes, and no cancel with it"
        );
        cx.update_window(window, |_, window, _| {
            assert!(
                window.try_find("confirm-yes").is_none(),
                "the question closed"
            );
            assert!(
                window.try_find("next-dialog").is_some(),
                "the dialog the yes opened stays open"
            );
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn the_keyboard_can_still_say_no_to_a_plain_question(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let (yes, no) = ask(false, window, cx);
        press("shift-tab", window, cx);
        assert!(focused("confirm-no", window, cx));
        press("enter", window, cx);
        assert_eq!((yes.get(), no.get()), (0, 1));
    }

    #[gpui_kit::test]
    async fn enter_says_no_to_a_dangerous_question(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let (yes, no) = ask(true, window, cx);
        assert!(focused("confirm-no", window, cx), "it opens on Cancel");
        press("enter", window, cx);
        assert_eq!((yes.get(), no.get()), (0, 1));
    }
}

// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A modal dialog: a short form or a choice the user has to answer before
//! going on (rename, sign in, keep or discard changes). It is not a place to
//! show things in: details, logs and lists open in place, in the page.
//! A plain yes or no is [`crate::Confirm`].
//!
//! The kit's dialog still owns where it stands, the dimmed page behind it,
//! the focus kept inside, Escape, a click outside, the close button and how
//! it slides in and out (none at all when motion is reduced). This dresses it:
//! a title that also names it for a screen reader, a line under the title
//! that says what follows, one switch that holds it open while work runs, and
//! [`DialogFooter`], the row of buttons at the bottom. What a dialog holds
//! starts as far under its title in every dialog, a rem, so it needs no
//! room of its own at the top.

use std::rc::Rc;

use gpui_kit::base::actions::Cancel;
use gpui_kit::component::dialog::{Dialog as KitDialog, DialogId};
use gpui_kit::component::{ActiveTheme as _, WindowExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::BODY;

use crate::{Button, ui_text};

/// How much of a narrow window a dialog given [`Dialog::width_fit`] takes
/// at most.
const FIT_SHARE: f32 = 0.88;

/// How far the line under the title ([`Dialog::description`]) stands under
/// it: as close as in [`crate::Confirm`] and [`crate::Question`], so that a
/// dialog of one sentence looks the same whichever of them it is.
const DESCRIPTION_GAP: Rems = Rems(0.25);

/// How far what a dialog holds stands under its title, or under the line
/// under the title: further than that line, so that the title heads the
/// whole form and a label at the top does not read as part of it, and less
/// than [`crate::fields`] stand from each other.
const CONTENT_GAP: Rems = Rems(1.);

/// How far the kit's dialog puts its body under its title (`gap_y_2`).
const KIT_TITLE_GAP: Rems = Rems(0.5);

type OkHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) -> bool>;
type CloseHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
enum Width {
    Fixed(AbsoluteLength),
    /// This wide, or [`FIT_SHARE`] of the window when that is narrower.
    Fit(AbsoluteLength),
}

/// The dialog [`Dialog::open`] opened, kept to close it later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DialogHandle(DialogId);

impl DialogHandle {
    /// Closes this dialog, whether it is on top or others have been opened
    /// over it since. As [`Dialog::close`], it does not run
    /// [`Dialog::on_close`] and it closes a [busy](Dialog::busy) dialog too.
    /// The focus goes back to where it was only when the dialog was on top;
    /// nothing happens when it has closed already.
    pub fn close(self, window: &mut Window, cx: &mut App) {
        window.close_dialog_by_id(self.0, cx);
    }
}

/// A dialog as [`Dialog::open`] hands it to be filled in.
pub struct Dialog {
    title: Option<SharedString>,
    description: Option<SharedString>,
    width: Option<Width>,
    max_width: Option<AbsoluteLength>,
    centered: bool,
    busy: bool,
    overlay_closable: bool,
    keyboard: bool,
    close_button: bool,
    on_ok: Option<OkHandler>,
    on_close: Option<CloseHandler>,
    children: Vec<AnyElement>,
    footer: Option<AnyElement>,
}

impl Dialog {
    fn new() -> Self {
        Self {
            title: None,
            description: None,
            width: None,
            max_width: None,
            centered: false,
            busy: false,
            overlay_closable: true,
            keyboard: true,
            close_button: true,
            on_ok: None,
            on_close: None,
            children: Vec::new(),
            footer: None,
        }
    }

    /// Opens a dialog over the window. `build` fills it in, and runs again
    /// whenever the dialog is drawn: read state there, but make it (an
    /// input's state, an entity) before opening. What comes back closes
    /// this dialog later, even with others opened over it.
    ///
    /// ```ignore
    /// let name = cx.new(|cx| InputState::new(window, cx).default_value(old));
    /// Dialog::open(window, cx, move |dialog, _, _| {
    ///     dialog
    ///         .title(text!("rename.title"))
    ///         .w(px(420.))
    ///         .child(Input::new(&name))
    ///         .footer(DialogFooter::new().cancel("rename-cancel").child(save_button))
    /// });
    /// ```
    pub fn open(
        window: &mut Window,
        cx: &mut App,
        build: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
    ) -> DialogHandle {
        DialogHandle(window.open_dialog(cx, move |kit, window, cx| {
            build(Dialog::new(), window, cx).dress(kit, window, cx)
        }))
    }

    /// Closes the dialog on top, the one opened last: for a button of the
    /// app's own that has done what the dialog was for, such as Save. It
    /// does not run [`Self::on_close`], and it closes a [busy](Self::busy)
    /// dialog too. The focus goes back to where it was before the dialog
    /// opened; nothing happens when no dialog is open.
    pub fn close(window: &mut Window, cx: &mut App) {
        window.close_dialog(cx);
    }

    /// The question or the task, such as `Rename "Survival"`. It names the
    /// dialog for a screen reader too.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A line under the title: what follows from going on, or what to fill
    /// in. Leave it out when the title says it all. A dialog that says one
    /// thing and asks no more says it here, not in a child: the line stands
    /// as close under the title as a [`crate::Confirm`]'s, and what the
    /// dialog holds a rem under it.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// How wide it is, in rems or pixels. Without it, the kit's own width;
    /// never wider than the window either way.
    pub fn w(mut self, width: impl Into<AbsoluteLength>) -> Self {
        self.width = Some(Width::Fixed(width.into()));
        self
    }

    /// As wide as `width`, and narrower in a narrow window, where it keeps
    /// some of the page in sight on both sides.
    pub fn width_fit(mut self, width: impl Into<AbsoluteLength>) -> Self {
        self.width = Some(Width::Fit(width.into()));
        self
    }

    pub fn max_w(mut self, width: impl Into<AbsoluteLength>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// In the middle of the window, up and down, instead of near its top.
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }

    /// While work it started is running, it cannot be closed: not by
    /// Escape, a click outside or its close button, and `Enter` does not
    /// answer it again. Give the footer the same ([`DialogFooter::busy`]) so
    /// that Cancel looks unavailable too.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Whether a click outside closes it (it does, unless this says not).
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Whether Escape closes it (it does, unless this says not).
    pub fn keyboard(mut self, keyboard: bool) -> Self {
        self.keyboard = keyboard;
        self
    }

    /// Whether it has a close button in its corner (it does, unless this
    /// says not).
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = close_button;
        self
    }

    /// What `Enter` does when no control in the dialog takes it: the
    /// handler returns whether the dialog closes. `|_, _, _| false` makes
    /// `Enter` do nothing, for a choice whose answers weigh the same.
    pub fn on_ok(
        mut self,
        on_ok: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_ok = Some(Rc::new(on_ok));
        self
    }

    /// Runs when it closes, to let go of what it held: by Escape, a click
    /// outside, its close button, `Enter`, or the footer's Cancel or Close.
    /// A button of the app's own that closes it with [`Dialog::close`] does
    /// not run it; that button already knows what it did.
    pub fn on_close(
        mut self,
        on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(on_close));
        self
    }

    /// The row of buttons along the bottom, outside what scrolls: usually a
    /// [`DialogFooter`].
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    fn dress(self, kit: KitDialog, window: &Window, cx: &App) -> KitDialog {
        let rem = window.rem_size();
        let width = self.width.map(|width| match width {
            Width::Fixed(width) => width.to_pixels(rem),
            Width::Fit(width) => width
                .to_pixels(rem)
                .min(window.viewport_size().width * FIT_SHARE),
        });
        let max_width = self.max_width.map(|width| width.to_pixels(rem));
        let titled = self.title.is_some();
        let described = self.description.is_some();
        let description = self.description.map(|text| {
            div()
                .id("dialog-description")
                // The kit's body starts further under the title than the
                // line under it stands.
                .when(titled, |line| {
                    line.mt(rems(DESCRIPTION_GAP.0 - KIT_TITLE_GAP.0))
                })
                .when(cfg!(test), |line| {
                    line.debug_selector(|| "dialog-description".into())
                })
                // Drawn as plain text, which a screen reader would not meet.
                .role(Role::Label)
                .aria_value(text.clone())
                .text_size(BODY)
                .text_color(cx.theme().muted_foreground)
                .child(text)
        });
        // What the dialog holds starts as far under the title, or the line
        // under it, in every dialog: a form, a choice, a list.
        let lead = match (described, titled) {
            (true, _) => Some(CONTENT_GAP),
            (false, true) => Some(rems(CONTENT_GAP.0 - KIT_TITLE_GAP.0)),
            (false, false) => None,
        }
        .filter(|_| !self.children.is_empty())
        .map(|height| div().flex_none().h(height));
        let open = !self.busy;
        kit.when_some(self.title, |kit, title| kit.title(title))
            .when_some(width, |kit, width| kit.w(width))
            .when_some(max_width, |kit, width| kit.max_w(width))
            .when(self.centered, |kit| kit.centered())
            .overlay_closable(open && self.overlay_closable)
            .keyboard(open && self.keyboard)
            .close_button(open && self.close_button)
            .map(|kit| match (open, self.on_ok) {
                // `Enter` in a field of the form still reaches the kit as its
                // Confirm while the work runs; it must not answer again, nor
                // close what the work holds open.
                (false, _) => kit.on_ok(|_, _, _| false).on_cancel(|_, _, _| false),
                (true, Some(on_ok)) => kit.on_ok(move |event, window, cx| on_ok(event, window, cx)),
                (true, None) => kit,
            })
            .when_some(self.on_close, |kit, on_close| {
                kit.on_close(move |event, window, cx| on_close(event, window, cx))
            })
            .children(description)
            .children(lead)
            .children(self.children)
            .when_some(self.footer, |kit, footer| kit.footer(footer))
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Leave {
    Cancel,
    Close,
}

/// The buttons along the bottom of a dialog. The way out comes first, then
/// the answers, the one most worth giving last; all of them sit at the end,
/// and [`Self::start`] puts one apart at the start (discarding, deleting).
///
/// ```ignore
/// DialogFooter::new()
///     .cancel("rename-cancel")
///     .busy(saving)
///     .child(Button::new("rename-save").primary().label(save).loading(saving))
/// ```
#[derive(IntoElement, Default)]
pub struct DialogFooter {
    leave: Option<(ElementId, Leave)>,
    start: Vec<AnyElement>,
    end: Vec<AnyElement>,
    busy: bool,
    divided: bool,
    style: StyleRefinement,
}

impl DialogFooter {
    pub fn new() -> Self {
        Self::default()
    }

    /// A Cancel button under `id` that closes the dialog having done nothing.
    pub fn cancel(mut self, id: impl Into<ElementId>) -> Self {
        self.leave = Some((id.into(), Leave::Cancel));
        self
    }

    /// A Close button under `id`, the one way out of a dialog that asks
    /// nothing more.
    pub fn close(mut self, id: impl Into<ElementId>) -> Self {
        self.leave = Some((id.into(), Leave::Close));
        self
    }

    /// A button kept apart at the start, away from the rest.
    pub fn start(mut self, child: impl IntoElement) -> Self {
        self.start.push(child.into_any_element());
        self
    }

    /// While the dialog's work runs, Cancel cannot be pressed.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// A line above, and a smaller Cancel without a border: for a dialog
    /// that is mostly its question, whose answers are small buttons too.
    pub fn divided(mut self) -> Self {
        self.divided = true;
        self
    }
}

impl ParentElement for DialogFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.end.extend(elements);
    }
}

/// Room above it, say, when it ends a dialog's body instead of standing in
/// [`Dialog::footer`].
impl Styled for DialogFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DialogFooter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let divided = self.divided;
        let leave = self.leave.map(|(id, leave)| {
            let label = match leave {
                Leave::Cancel => ui_text!("dialog.cancel"),
                Leave::Close => ui_text!("dialog.close"),
            };
            let button = Button::new(id).label(label).disabled(self.busy);
            let button = if divided {
                button.ghost().small()
            } else {
                button.outline()
            };
            // The dialog's own Cancel, as Escape gives it, so that it closes
            // the way every other way out does: `Dialog::on_close` runs, and
            // a busy dialog stays.
            button.on_click(|_, window, cx| window.dispatch_action(Box::new(Cancel), cx))
        });
        let apart = !self.start.is_empty();
        let mut row = h_flex()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap_2()
            .map(|row| {
                if apart {
                    row.justify_between()
                } else {
                    row.justify_end()
                }
            })
            .when(divided, |row| {
                row.pt_3().border_t_1().border_color(cx.theme().border)
            })
            .when(apart, |row| {
                row.child(h_flex().gap_2().children(self.start))
            })
            .child(
                h_flex()
                    .flex_wrap()
                    .justify_end()
                    .gap_2()
                    .children(leave)
                    .children(self.end),
            );
        row.style().refine(&self.style);
        row
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui_kit::base::TestSupportExt as _;
    use gpui_kit::component::WindowExt as _;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, App, AppContext, Bounds, Context, InteractiveElement, IntoElement,
        ParentElement, Pixels, Render, Styled, TestAppContext, VisualTestContext, Window,
        WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use gpui_kit::base::actions::{Cancel, Confirm};

    use super::{Dialog, DialogFooter, FIT_SHARE};
    use crate::{Button, ui_text};

    /// An empty page that the tests open dialogs over.
    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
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
                            size(px(width), px(600.)),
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

    fn is_open(window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
        cx.update_window(window, |_, window, cx| window.has_active_dialog(cx))
            .expect("window is open")
    }

    /// Opens a rename dialog: Cancel, and Save that counts its presses.
    fn rename(busy: bool, saves: Rc<Cell<usize>>, window: &mut Window, cx: &mut App) {
        Dialog::open(window, cx, move |dialog, _, _| {
            let saves = saves.clone();
            dialog
                .title("重命名“生存”")
                .description("新名字会显示在列表里。")
                .w(px(420.))
                .busy(busy)
                .child(div().h(px(40.)))
                .footer(
                    DialogFooter::new()
                        .cancel("rename-cancel")
                        .busy(busy)
                        .child(Button::new("rename-save").primary().label("保存").on_click(
                            move |_, window, cx| {
                                saves.set(saves.get() + 1);
                                window.close_dialog(cx);
                            },
                        )),
                )
        });
    }

    #[gpui_kit::test]
    async fn cancel_closes_it_and_the_answer_runs(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let window = open(800., cx).await;
        let saves = Rc::new(Cell::new(0));
        let opened = saves.clone();
        cx.update_window(window, |_, window, cx| rename(false, opened, window, cx))
            .expect("window is open");
        settle(window, cx);
        assert!(is_open(window, cx));
        cx.update_window(window, |_, window, cx| {
            let cancel = window.find("rename-cancel");
            assert_eq!(cancel.label(), Some(ui_text!("dialog.cancel").as_ref()));
            // Cancel comes before the answer, both at the end of the row.
            assert!(cancel.bounds().right() <= window.find("rename-save").bounds().left());
            window.click("rename-cancel", cx);
        })
        .expect("window is open");
        settle(window, cx);
        assert!(!is_open(window, cx));
        assert_eq!(saves.get(), 0);

        let opened = saves.clone();
        cx.update_window(window, |_, window, cx| rename(false, opened, window, cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| window.click("rename-save", cx))
            .expect("window is open");
        settle(window, cx);
        assert_eq!(saves.get(), 1);
        assert!(!is_open(window, cx));
    }

    /// Opens a dialog that counts how often it closed and how often `Enter`
    /// answered it, with Cancel (or Close) in its footer.
    fn counted(
        busy: bool,
        close: bool,
        closed: Rc<Cell<usize>>,
        answered: Rc<Cell<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        Dialog::open(window, cx, move |dialog, _, _| {
            let (closed, answered) = (closed.clone(), answered.clone());
            let footer = DialogFooter::new();
            let footer = if close {
                footer.close("counted-leave")
            } else {
                footer.cancel("counted-leave")
            };
            dialog
                .title("导出")
                .busy(busy)
                .on_close(move |_, _, _| closed.set(closed.get() + 1))
                .on_ok(move |_, _, _| {
                    answered.set(answered.get() + 1);
                    true
                })
                .child(div().h(px(20.)))
                .footer(footer)
        });
    }

    #[gpui_kit::test]
    async fn the_footer_way_out_runs_on_close(cx: &mut TestAppContext) {
        let window = open(800., cx).await;
        for close in [false, true] {
            let (closed, answered) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
            let (c, a) = (closed.clone(), answered.clone());
            cx.update_window(window, |_, window, cx| {
                counted(false, close, c, a, window, cx)
            })
            .expect("window is open");
            settle(window, cx);
            cx.update_window(window, |_, window, cx| window.click("counted-leave", cx))
                .expect("window is open");
            settle(window, cx);
            assert!(!is_open(window, cx), "close: {close}");
            assert_eq!(closed.get(), 1, "on_close ran once (close: {close})");
            assert_eq!(answered.get(), 0, "and the dialog was not answered");
        }
    }

    #[gpui_kit::test]
    async fn enter_does_not_answer_a_busy_dialog(cx: &mut TestAppContext) {
        let window = open(800., cx).await;
        for busy in [true, false] {
            let (closed, answered) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
            let (c, a) = (closed.clone(), answered.clone());
            cx.update_window(window, |_, window, cx| {
                counted(busy, false, c, a, window, cx)
            })
            .expect("window is open");
            settle(window, cx);
            // What `Enter` in a field of the form becomes.
            cx.update_window(window, |_, window, cx| {
                window.dispatch_action(Box::new(Confirm { secondary: false }), cx)
            })
            .expect("window is open");
            settle(window, cx);
            if busy {
                assert!(is_open(window, cx), "a busy dialog stays");
                assert_eq!(answered.get(), 0, "and Enter does not answer it");
                // Nor does the footer's Cancel close it.
                cx.update_window(window, |_, window, cx| {
                    window.dispatch_action(Box::new(Cancel), cx)
                })
                .expect("window is open");
                settle(window, cx);
                assert!(is_open(window, cx));
                cx.update_window(window, |_, window, cx| window.close_dialog(cx))
                    .expect("window is open");
                settle(window, cx);
            } else {
                assert!(!is_open(window, cx));
                assert_eq!(answered.get(), 1);
                assert_eq!(closed.get(), 1);
            }
        }
    }

    #[gpui_kit::test]
    async fn escape_closes_it_unless_it_is_busy(cx: &mut TestAppContext) {
        let window = open(800., cx).await;
        cx.update_window(window, |_, window, cx| {
            rename(true, Rc::default(), window, cx)
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            assert_eq!(window.find("rename-cancel").disabled(), Some(true));
            window.press("escape", cx);
        })
        .expect("window is open");
        settle(window, cx);
        assert!(is_open(window, cx), "a busy dialog stays");

        cx.update_window(window, |_, window, cx| window.close_dialog(cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| {
            rename(false, Rc::default(), window, cx)
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| window.press("escape", cx))
            .expect("window is open");
        settle(window, cx);
        assert!(!is_open(window, cx));
    }

    #[gpui_kit::test]
    async fn close_shuts_the_top_dialog_without_its_on_close(cx: &mut TestAppContext) {
        let window = open(800., cx).await;
        let closed = Rc::new(Cell::new(0));
        // A busy one under a plain one, each with a body to find it by.
        for (busy, body) in [(true, "under"), (false, "over")] {
            let closed = closed.clone();
            cx.update_window(window, |_, window, cx| {
                Dialog::open(window, cx, move |dialog, _, _| {
                    let closed = closed.clone();
                    dialog
                        .title("导出")
                        .busy(busy)
                        .on_close(move |_, _, _| closed.set(closed.get() + 1))
                        .child(div().id(body).test_support().h(px(20.)))
                });
            })
            .expect("window is open");
            settle(window, cx);
        }
        let shown = |body: &'static str, cx: &mut TestAppContext| {
            cx.update_window(window, |_, window, _| window.try_find(body).is_some())
                .expect("window is open")
        };
        assert!(shown("under", cx) && shown("over", cx));

        cx.update_window(window, |_, window, cx| Dialog::close(window, cx))
            .expect("window is open");
        settle(window, cx);
        assert!(!shown("over", cx), "the one on top closed");
        assert!(
            shown("under", cx) && is_open(window, cx),
            "and only that one"
        );
        // Nothing the user does closes a busy dialog, but the app can.
        cx.update_window(window, |_, window, cx| Dialog::close(window, cx))
            .expect("window is open");
        settle(window, cx);
        assert!(!is_open(window, cx));
        assert!(!shown("under", cx));
        assert_eq!(closed.get(), 0, "on_close is for the dialog's own ways out");
        // With none open, nothing happens.
        cx.update_window(window, |_, window, cx| Dialog::close(window, cx))
            .expect("window is open");
        settle(window, cx);
        assert!(!is_open(window, cx));
    }

    #[gpui_kit::test]
    async fn a_handle_closes_its_own_dialog_under_another(cx: &mut TestAppContext) {
        let window = open(800., cx).await;
        let closed = Rc::new(Cell::new(0));
        let mut handles = Vec::new();
        for body in ["under", "over"] {
            let closed = closed.clone();
            let handle = cx
                .update_window(window, |_, window, cx| {
                    Dialog::open(window, cx, move |dialog, _, _| {
                        let closed = closed.clone();
                        dialog
                            .title("导出")
                            .on_close(move |_, _, _| closed.set(closed.get() + 1))
                            .child(div().id(body).test_support().h(px(20.)))
                    })
                })
                .expect("window is open");
            handles.push(handle);
            settle(window, cx);
        }
        let shown = |body: &'static str, cx: &mut TestAppContext| {
            cx.update_window(window, |_, window, _| window.try_find(body).is_some())
                .expect("window is open")
        };
        let (under, over) = (handles[0], handles[1]);
        assert_ne!(under, over);

        cx.update_window(window, |_, window, cx| under.close(window, cx))
            .expect("window is open");
        settle(window, cx);
        assert!(!shown("under", cx), "the one under closed");
        assert!(shown("over", cx), "and the one over it stayed");
        // Closing it again does nothing.
        cx.update_window(window, |_, window, cx| under.close(window, cx))
            .expect("window is open");
        settle(window, cx);
        assert!(shown("over", cx));
        cx.update_window(window, |_, window, cx| over.close(window, cx))
            .expect("window is open");
        settle(window, cx);
        assert!(!is_open(window, cx));
        assert_eq!(closed.get(), 0, "on_close is for the dialog's own ways out");
    }

    #[gpui_kit::test]
    async fn a_button_apart_stands_at_the_start(cx: &mut TestAppContext) {
        let window = open(800., cx).await;
        cx.update_window(window, |_, window, cx| {
            Dialog::open(window, cx, |dialog, _, _| {
                dialog
                    .title("要保存更改吗？")
                    .child(div().h(px(20.)))
                    .footer(
                        DialogFooter::new()
                            .divided()
                            .start(Button::new("discard").danger().small().label("放弃"))
                            .cancel("stay")
                            .child(Button::new("save").primary().small().label("保存")),
                    )
            });
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            let (discard, stay, save) = (
                window.find("discard").bounds(),
                window.find("stay").bounds(),
                window.find("save").bounds(),
            );
            assert!(discard.right() < stay.left(), "{discard:?} {stay:?}");
            assert!(stay.right() <= save.left());
            // All on one line.
            assert!(save.top() == stay.top() && stay.top() == discard.top());
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn a_fitted_dialog_is_narrower_in_a_narrow_window(cx: &mut TestAppContext) {
        let window = open(400., cx).await;
        cx.update_window(window, |_, window, cx| {
            Dialog::open(window, cx, |dialog, _, _| {
                dialog
                    .title("选择实例")
                    .width_fit(px(600.))
                    .child(div().id("fitted-body").test_support().w_full().h(px(20.)))
            });
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            let body = window.find("fitted-body").bounds();
            assert!(body.size.width <= px(400. * FIT_SHARE), "{body:?}");
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn a_screen_reader_hears_its_title_and_the_line_under_it(cx: &mut TestAppContext) {
        let window = open(800., cx).await;
        let mut visual = VisualTestContext::from_window(window, cx);
        visual.simulate_accessibility_activation();
        visual.update(|window, cx| rename(false, Rc::default(), window, cx));
        for _ in 0..4 {
            visual.update(|window, cx| window.draw(cx).clear(cx));
            visual.run_until_parked();
        }
        let tree = visual
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("accessibility tree");
        let has = |role: &str, said: &str| {
            tree.split("\"aria\"")
                .any(|node| node.contains(&format!("\"role\": \"{role}\"")) && node.contains(said))
        };
        assert!(has("Dialog", "重命名“生存”"), "{tree}");
        assert!(has("Label", "新名字会显示在列表里。"), "{tree}");
    }

    /// Where the panel, the line under the title, what the dialog holds and
    /// its row of buttons were drawn, for a dialog with a title and, as
    /// asked, a line under it and a block to hold.
    async fn spacing(
        line: bool,
        holds: bool,
        cx: &mut TestAppContext,
    ) -> [Option<Bounds<Pixels>>; 4] {
        let window = open(800., cx).await;
        cx.update_window(window, |_, window, cx| {
            Dialog::open(window, cx, move |dialog, _, _| {
                let mut dialog = dialog.title("共享“春游”").w(px(420.));
                if line {
                    dialog = dialog.description("对方打开相册时会看到。");
                }
                if holds {
                    dialog = dialog.child(div().debug_selector(|| "held".into()).h(px(40.)));
                }
                dialog.footer(div().debug_selector(|| "buttons".into()).h(px(32.)))
            });
        })
        .expect("window is open");
        settle(window, cx);
        let mut visual = VisualTestContext::from_window(window, cx);
        ["dialog-0", "dialog-description", "held", "buttons"].map(|name| visual.debug_bounds(name))
    }

    /// Two distances that a pixel's rounding apart are the same.
    #[track_caller]
    fn near(got: Pixels, want: f32, what: &str) {
        assert!(
            (got - px(want)).abs() <= px(1.),
            "{what}: {got:?}, not about {want}px"
        );
    }

    #[gpui_kit::test]
    async fn what_a_dialog_holds_starts_as_far_under_its_title_in_every_dialog(
        cx: &mut TestAppContext,
    ) {
        let [bare_panel, _, bare_held, _] = spacing(false, true, cx).await;
        let [panel, line, held, _] = spacing(true, true, cx).await;
        let (bare_panel, bare_held) = (bare_panel.expect("panel"), bare_held.expect("block"));
        let (panel, line, held) = (
            panel.expect("panel"),
            line.expect("line under the title"),
            held.expect("block"),
        );
        // The title stands as high in both: the line under it 4px below
        // it, as in a Confirm, and a block with no line a rem below it.
        near(
            (bare_held.top() - bare_panel.top()) - (line.top() - panel.top()),
            12.,
            "a block under the title alone stands a rem under it, the line 4px",
        );
        near(
            held.top() - line.bottom(),
            16.,
            "a block under the line stands a rem under it",
        );
    }

    #[gpui_kit::test]
    async fn a_dialog_of_one_line_puts_nothing_more_under_it(cx: &mut TestAppContext) {
        let [_, line, held, buttons] = spacing(true, false, cx).await;
        let (line, buttons) = (
            line.expect("line under the title"),
            buttons.expect("buttons"),
        );
        assert!(held.is_none());
        near(
            buttons.top() - line.bottom(),
            16.,
            "the buttons stand where the kit puts them, with no room left for a block",
        );
    }
}

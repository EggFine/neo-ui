// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A question with more answers than yes and no, each a button of its own,
//! such as Save, Don't Save and Cancel before a window with changes closes.
//! A plain yes or no is [`crate::Confirm`].
//!
//! The dialog itself (where it stands, the keyboard in it, how it comes and
//! goes) is the kit's alert dialog, as [`crate::Confirm`]'s is; the answers
//! are neo-ui's own buttons, at the end of a [`crate::DialogFooter`], in the
//! order they are given.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::{ActiveTheme as _, WindowExt as _, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::{Button, DialogFooter};

/// How narrow an answer's button may get, so that short answers line up.
const ANSWER_MIN_WIDTH: Rems = Rems(5.5);

/// How an answer's button looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Weight {
    /// The answer suggested.
    Primary,
    /// An answer that loses something.
    Danger,
    Plain,
}

type Answered = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// What to ask, the lines under it and the answers, as
/// [`Question::ask`] puts it up.
///
/// ```ignore
/// Question::new("Save the changes to Notes?")
///     .detail("Your changes are lost if you don't save them.")
///     .primary("Save")
///     .danger("Don't Save")
///     .answer("Cancel")
///     .escape(2)
///     .ask(window, cx, move |answer, window, cx| ...);
/// ```
pub struct Question {
    title: SharedString,
    detail: Vec<SharedString>,
    answers: Vec<(SharedString, Weight)>,
    escape: Option<usize>,
    width: Option<AbsoluteLength>,
}

impl Question {
    /// The question, naming the thing it is about.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            detail: Vec::new(),
            answers: Vec::new(),
            escape: None,
            width: None,
        }
    }

    /// A line under the question: what the answer decides. Each call adds a
    /// line under the last. One line is also the dialog's description to a
    /// screen reader, read after the question; of several, each is read as
    /// a label of its own, as the kit describes a dialog only by one text.
    pub fn detail(mut self, line: impl Into<SharedString>) -> Self {
        self.detail.push(line.into());
        self
    }

    /// An answer, in an outlined button.
    pub fn answer(mut self, label: impl Into<SharedString>) -> Self {
        self.answers.push((label.into(), Weight::Plain));
        self
    }

    /// The answer suggested, in the accent's filled button.
    pub fn primary(mut self, label: impl Into<SharedString>) -> Self {
        self.answers.push((label.into(), Weight::Primary));
        self
    }

    /// An answer that loses something, in red.
    pub fn danger(mut self, label: impl Into<SharedString>) -> Self {
        self.answers.push((label.into(), Weight::Danger));
        self
    }

    /// The answer Escape gives, by its place among the answers, from 0.
    /// Without it Escape does nothing, for a question every answer of which
    /// has a consequence.
    pub fn escape(mut self, answer: usize) -> Self {
        self.escape = Some(answer);
        self
    }

    /// How wide it is, in rems or pixels; the kit's alert width without it.
    pub fn w(mut self, width: impl Into<AbsoluteLength>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Puts the question up. `answered` runs once, with the place of the
    /// answer given, after the dialog has closed.
    pub fn ask(
        self,
        window: &mut Window,
        cx: &mut App,
        answered: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) {
        let given = Rc::new(Cell::new(false));
        let answered: Answered = Rc::new(answered);
        // Gives the answer once, whichever way it came.
        let answer = move |index: usize| {
            let given = given.clone();
            let answered = answered.clone();
            move |window: &mut Window, cx: &mut App| {
                if !given.replace(true) {
                    answered(index, window, cx);
                }
            }
        };
        let escape = self
            .escape
            .filter(|index| *index < self.answers.len())
            .map(|index| Rc::new(answer(index)));
        let buttons: Vec<_> = (0..self.answers.len())
            .map(|index| Rc::new(answer(index)))
            .collect();
        // The answer `Enter` gives when the question opens: the suggested one,
        // else the first plain one, never one that loses something. The kit
        // would start on the first answer, whatever its weight.
        let opens_on = self
            .answers
            .iter()
            .position(|(_, weight)| *weight == Weight::Primary)
            .or_else(|| {
                self.answers
                    .iter()
                    .position(|(_, weight)| *weight == Weight::Plain)
            });
        window.open_alert_dialog(cx, move |alert, window, cx| {
            let answers = self.answers.iter().zip(&buttons).enumerate().map(
                |(index, ((label, weight), give))| {
                    let button = Button::new(ElementId::NamedInteger(
                        "question-answer".into(),
                        index as u64,
                    ))
                    .label(label.clone())
                    .autofocus(opens_on == Some(index))
                    .min_w(ANSWER_MIN_WIDTH);
                    let button = match weight {
                        Weight::Primary => button.primary(),
                        Weight::Danger => button.danger(),
                        Weight::Plain => button.outline(),
                    };
                    let give = give.clone();
                    button.on_click(move |_, window, cx| {
                        window.close_dialog(cx);
                        give(window, cx);
                    })
                },
            );
            let rem = window.rem_size();
            let alert = alert.title(self.title.clone());
            let alert = match self.detail.as_slice() {
                // As plain text, which the kit also gives the dialog as its
                // description; one line looks as it did in a column.
                [line] => alert.description(line.clone()),
                lines => {
                    let muted = cx.theme().muted_foreground;
                    alert.description(v_flex().gap_1().text_color(muted).children(
                        lines.iter().enumerate().map(|(index, line)| {
                            div()
                                .id(ElementId::NamedInteger(
                                    "question-detail".into(),
                                    index as u64,
                                ))
                                // Drawn as plain text, which a screen reader
                                // would not meet.
                                .role(Role::Label)
                                .aria_value(line.clone())
                                .child(line.clone())
                        }),
                    ))
                }
            };
            let alert = alert
                .when_some(self.width, |alert, width| alert.width(width.to_pixels(rem)))
                .footer(DialogFooter::new().children(answers));
            match &escape {
                Some(give) => {
                    let give = give.clone();
                    alert.on_cancel(move |_, window, cx| {
                        // After the kit has closed this one, as the buttons
                        // do: an answer that opens a dialog keeps it open.
                        let give = give.clone();
                        window.defer(cx, move |window, cx| give(window, cx));
                        true
                    })
                }
                None => alert.keyboard(false),
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::base::TestSupportExt as _;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, InteractiveElement, IntoElement,
        ParentElement, Render, Styled, TestAppContext, VisualTestContext, Window, WindowBounds,
        WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Question;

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

    /// Asks whether to save, with Cancel as Escape's answer or with none,
    /// and keeps the answers given.
    fn ask(
        window: AnyWindowHandle,
        escape: bool,
        cx: &mut TestAppContext,
    ) -> Rc<RefCell<Vec<usize>>> {
        let given = Rc::new(RefCell::new(Vec::new()));
        let kept = given.clone();
        cx.update_window(window, |_, window, cx| {
            let question = Question::new("保存对“笔记”的更改吗？")
                .detail("不保存，更改就会丢失。")
                .primary("保存")
                .danger("不保存")
                .answer("取消")
                .w(px(440.));
            let question = if escape { question.escape(2) } else { question };
            question.ask(window, cx, move |answer, _, _| {
                kept.borrow_mut().push(answer);
            });
        })
        .expect("window is open");
        settle(window, cx);
        given
    }

    fn answer_id(index: u64) -> gpui_kit::ElementId {
        gpui_kit::ElementId::NamedInteger("question-answer".into(), index)
    }

    #[gpui_kit::test]
    async fn the_answers_stand_in_order_and_each_gives_its_place(cx: &mut TestAppContext) {
        let window = open(cx).await;
        for (index, label) in ["保存", "不保存", "取消"].into_iter().enumerate() {
            let given = ask(window, true, cx);
            cx.update_window(window, |_, window, cx| {
                let lefts: Vec<_> = (0..3)
                    .map(|place| window.find(answer_id(place)).bounds().left())
                    .collect();
                assert!(lefts.windows(2).all(|pair| pair[0] < pair[1]), "in order");
                assert_eq!(window.find(answer_id(index as u64)).label(), Some(label));
                window.click(answer_id(index as u64), cx);
            })
            .expect("window is open");
            settle(window, cx);
            cx.update_window(window, |_, window, _| {
                assert!(window.try_find(answer_id(0)).is_none(), "the dialog closed");
            })
            .expect("window is open");
            assert_eq!(*given.borrow(), [index], "{label} gave its place, once");
        }
    }

    #[gpui_kit::test]
    async fn it_opens_on_the_suggested_answer_and_never_on_one_that_loses_something(
        cx: &mut TestAppContext,
    ) {
        let window = open(cx).await;
        let focused = |place: u64, cx: &mut TestAppContext| {
            cx.update_window(window, |_, window, _| {
                window.find(answer_id(place)).focused() == Some(true)
            })
            .expect("window is open")
        };
        // The suggested answer, though it stands second.
        cx.update_window(window, |_, window, cx| {
            Question::new("保存吗？")
                .answer("取消")
                .primary("保存")
                .ask(window, cx, |_, _, _| {});
        })
        .expect("window is open");
        settle(window, cx);
        assert!(focused(1, cx), "opens on 保存");
        cx.update_window(window, |_, window, cx| {
            use gpui_kit::component::WindowExt as _;
            window.close_dialog(cx);
        })
        .expect("window is open");
        settle(window, cx);

        // No suggestion: the first plain answer, not the one that deletes.
        let given = Rc::new(RefCell::new(Vec::new()));
        let kept = given.clone();
        cx.update_window(window, |_, window, cx| {
            Question::new("删除“笔记”吗？")
                .danger("删除")
                .answer("取消")
                .ask(window, cx, move |answer, _, _| {
                    kept.borrow_mut().push(answer)
                });
        })
        .expect("window is open");
        settle(window, cx);
        assert!(focused(1, cx), "opens on 取消");
        cx.update_window(window, |_, window, cx| window.press("enter", cx))
            .expect("window is open");
        settle(window, cx);
        assert_eq!(*given.borrow(), [1], "Enter said 取消");
    }

    #[gpui_kit::test]
    async fn escape_gives_its_answer(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let given = ask(window, true, cx);
        cx.update_window(window, |_, window, cx| window.press("escape", cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            assert!(window.try_find(answer_id(0)).is_none(), "the dialog closed");
        })
        .expect("window is open");
        assert_eq!(*given.borrow(), [2]);
    }

    #[gpui_kit::test]
    async fn an_answer_by_escape_may_open_another_dialog(cx: &mut TestAppContext) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            Question::new("保存对“笔记”的更改吗？")
                .primary("保存")
                .answer("取消")
                .escape(1)
                .ask(window, cx, |_, window, cx| {
                    crate::Dialog::open(window, cx, |dialog, _, _| {
                        dialog
                            .title("另存为")
                            .child(div().id("next-dialog").test_support().h(px(20.)))
                    });
                });
        })
        .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, cx| window.press("escape", cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            assert!(
                window.try_find(answer_id(0)).is_none(),
                "the question closed"
            );
            assert!(
                window.try_find("next-dialog").is_some(),
                "the dialog its answer opened stays open"
            );
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn without_an_escape_answer_escape_does_nothing(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let given = ask(window, false, cx);
        cx.update_window(window, |_, window, cx| window.press("escape", cx))
            .expect("window is open");
        settle(window, cx);
        cx.update_window(window, |_, window, _| {
            assert!(window.try_find(answer_id(0)).is_some(), "still asking");
        })
        .expect("window is open");
        assert!(given.borrow().is_empty());
    }

    #[gpui_kit::test]
    async fn the_line_under_the_question_describes_the_dialog(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let mut visual = VisualTestContext::from_window(window, cx);
        visual.simulate_accessibility_activation();
        visual.update(|window, cx| {
            Question::new("保存对“笔记”的更改吗？")
                .detail("不保存，更改就会丢失。")
                .primary("保存")
                .answer("取消")
                .ask(window, cx, |_, _, _| {});
        });
        for _ in 0..4 {
            visual.update(|window, cx| window.draw(cx).clear(cx));
            visual.run_until_parked();
        }
        let tree = visual
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("accessibility tree");
        let dialog = tree
            .split("\"aria\"")
            .find(|node| node.contains("\"role\": \"AlertDialog\""))
            .expect("the dialog is in the tree");
        assert!(
            dialog.contains("\"description\": \"不保存，更改就会丢失。\""),
            "{tree}"
        );
    }

    #[gpui_kit::test]
    async fn a_screen_reader_hears_the_question_and_the_lines_under_it(cx: &mut TestAppContext) {
        let window = open(cx).await;
        let mut visual = VisualTestContext::from_window(window, cx);
        visual.simulate_accessibility_activation();
        visual.update(|window, cx| {
            Question::new("保存对“笔记”的更改吗？")
                .detail("不保存，更改就会丢失。")
                .detail("已经保存的部分不受影响。")
                .primary("保存")
                .answer("取消")
                .ask(window, cx, |_, _, _| {});
        });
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
        assert!(has("Label", "不保存，更改就会丢失。"), "{tree}");
        assert!(has("Label", "已经保存的部分不受影响。"), "{tree}");
        assert!(has("Button", "保存"), "{tree}");
    }
}

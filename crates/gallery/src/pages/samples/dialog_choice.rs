h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("leave-open")
            .label("关闭文档…")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Dialog::open(window, cx, move |dialog, _, _| {
                    let answer = |id: &'static str, said: &'static str| {
                        let view = view.clone();
                        Button::new(id).small().label(said).on_click(
                            move |_, window, cx| {
                                Dialog::close(window, cx);
                                let _ = view.update(cx, |this, cx| {
                                    this.answer = said.into();
                                    cx.notify();
                                });
                            },
                        )
                    };
                    dialog
                        .title("要保存对“年度总结”的更改吗？")
                        .description("不保存的话，这次的更改会丢失。")
                        .w(rems(28.))
                        // The answers weigh the same: Enter picks none.
                        .on_ok(|_, _, _| false)
                        .footer(
                            DialogFooter::new()
                                .divided()
                                .start(answer("leave-discard", "不保存").danger())
                                .cancel("leave-cancel")
                                .child(answer("leave-save", "保存").primary()),
                        )
                });
            })),
    )
    .when(!self.answer.is_empty(), |row| {
        row.child(format!("选了：{}", self.answer))
    })

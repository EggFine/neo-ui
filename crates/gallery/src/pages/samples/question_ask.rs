h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("close-document")
            .outline()
            .label("关闭文档…")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Question::new("要保存对“季度报告”的更改吗？")
                    .detail("不保存，这次的更改就会丢失。")
                    .primary("保存")
                    .danger("不保存")
                    .answer("取消")
                    .escape(2)
                    .ask(window, cx, move |answer, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.close_answer = Some(["保存", "不保存", "取消"][answer]);
                            cx.notify();
                        });
                    });
            })),
    )
    .when_some(self.close_answer, |row, answer| row.child(format!("回答：{answer}")))

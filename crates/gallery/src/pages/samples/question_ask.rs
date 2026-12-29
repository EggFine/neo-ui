h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("close-document")
            .outline()
            .label(say!("sample_text.question_ask.open"))
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Question::new(say!("sample_text.question_ask.title"))
                    .detail(say!("sample_text.question_ask.detail"))
                    .primary(say!("sample_text.question_ask.save"))
                    .danger(say!("sample_text.question_ask.dont_save"))
                    .answer(say!("sample_text.question_ask.cancel"))
                    .escape(2)
                    .ask(window, cx, move |answer, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.close_answer = Some([say!("sample_text.question_ask.save"), say!("sample_text.question_ask.dont_save"), say!("sample_text.question_ask.cancel")][answer]);
                            cx.notify();
                        });
                    });
            })),
    )
    .when_some(self.close_answer, |row, answer| row.child(say!("sample_text.question_ask.answered", answer = answer)))

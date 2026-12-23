h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("leave-open")
            .label(say!("sample_text.dialog_choice.open"))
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
                        .title(say!("sample_text.dialog_choice.title"))
                        .description(say!("sample_text.dialog_choice.detail"))
                        .w(rems(28.))
                        // The answers weigh the same: Enter picks none.
                        .on_ok(|_, _, _| false)
                        .footer(
                            DialogFooter::new()
                                .divided()
                                .start(answer("leave-discard", say!("sample_text.dialog_choice.dont_save")).danger())
                                .cancel("leave-cancel")
                                .child(answer("leave-save", say!("sample_text.dialog_choice.save")).primary()),
                        )
                });
            })),
    )
    .when(!self.answer.is_empty(), |row| {
        row.child(say!("sample_text.dialog_choice.chosen", answer = self.answer))
    })

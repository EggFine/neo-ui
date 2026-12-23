h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("share-open")
            .label(say!("sample_text.dialog_fields.open"))
            .on_click(cx.listener(|this, _, window, cx| {
                let (to, note) = (this.share_to.clone(), this.share_note.clone());
                let view = cx.weak_entity();
                Dialog::open(window, cx, move |dialog, _, _| {
                    let (to_value, view) = (to.clone(), view.clone());
                    let send = Button::new("share-send")
                        .primary()
                        .label(say!("sample_text.dialog_fields.share"))
                        .on_click(move |_, window, cx| {
                            let who = to_value.read(cx).value().trim().to_string();
                            if who.is_empty() {
                                return;
                            }
                            let _ = view.update(cx, |this, cx| {
                                this.shared_with = who.into();
                                cx.notify();
                            });
                            Dialog::close(window, cx);
                        });
                    dialog
                        .title(say!("sample_text.dialog_fields.title"))
                        .w(rems(28.))
                        // A label at the top stands as far under the title
                        // as a field without one would.
                        .child(
                            fields()
                                .child(field().label(say!("sample_text.dialog_fields.to")).control(Input::new(&to)))
                                .child(
                                    field()
                                        .label(say!("sample_text.dialog_fields.message"))
                                        .control(Input::new(&note))
                                        .description(say!("sample_text.dialog_fields.message_note")),
                                ),
                        )
                        .footer(DialogFooter::new().cancel("share-cancel").child(send))
                });
                this.share_to.update(cx, |state, cx| state.focus(window, cx));
            })),
    )
    .when(!self.shared_with.is_empty(), |row| {
        row.child(say!("sample_text.dialog_fields.shared", who = self.shared_with))
    })

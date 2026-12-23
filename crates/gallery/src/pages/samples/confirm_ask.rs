h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("delete")
            .danger()
            .icon(IconName::Trash)
            .label(say!("sample_text.confirm_ask.open"))
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Confirm::new(say!("sample_text.confirm_ask.title"), say!("sample_text.confirm_ask.delete"), say!("sample_text.confirm_ask.cancel"))
                    .detail(say!("sample_text.confirm_ask.detail"))
                    .dangerous()
                    .ask(window, cx, move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.deleted = true;
                            cx.notify();
                        });
                    });
            })),
    )
    .when(self.deleted, |row| row.child(say!("sample_text.confirm_ask.deleted")))
